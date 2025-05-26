#![no_std]
#![no_main]

use core::cell::RefCell;
use core::fmt::Write;

use defmt::{info, warn};
use {defmt_rtt as _, panic_probe as _};

use ds323x::{DateTimeAccess, Datelike, Ds323x, Timelike};
use embassy_embedded_hal::shared_bus::blocking::spi::SpiDevice;
use embassy_executor::Spawner;
use embassy_rp::adc::{Adc, Channel, Config as AdcConfig};
use embassy_rp::bind_interrupts;
use embassy_rp::flash::{Async, ERASE_SIZE};
use embassy_rp::gpio::{Input, Level, Output, Pull};
use embassy_rp::i2c::{Config as I2cConfig, I2c};
use embassy_rp::peripherals::FLASH;
use embassy_rp::spi::{Config as SpiConfig, Phase, Polarity, Spi};
use embassy_sync::blocking_mutex::{Mutex, raw::NoopRawMutex};
use embassy_time::{Duration, Timer};

use display_interface_spi::SPIInterface;
use embedded_graphics::{
    mono_font::{MonoTextStyle, ascii::FONT_6X10},
    pixelcolor::Rgb565,
    prelude::*,
    text::Text,
};
use heapless::{String, Vec};
use mipidsi::models::ST7735s;
use mipidsi::options::{Orientation, Rotation};

// WiFi modules
mod wifi_utils;
mod tcp_server;
mod web_server;

bind_interrupts!(struct Irqs {
    ADC_IRQ_FIFO => embassy_rp::adc::InterruptHandler;
});

const LOG_LENGTH: usize = 64;
const MAX_LOGS: usize = ERASE_SIZE / LOG_LENGTH;
const FLASH_LOG_START: u32 = 0x100000;
const SET_RTC_TIME: bool = false; // Set to true to update RTC once



// Shared state for WiFi access to logs
pub static mut CURRENT_LOG_INDEX: usize = 0;
pub static mut FLASH_INITIALIZED: bool = false;

fn format_rtc_timestamp<I2C, IC>(rtc: &mut Ds323x<I2C, IC>) -> String<20>
where
    Ds323x<I2C, IC>: DateTimeAccess,
{
    let mut ts: String<20> = String::new();

    if let Ok(now) = rtc.datetime() {
        let _ = write!(
            ts,
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            now.year(),
            now.month(),
            now.day(),
            now.hour(),
            now.minute(),
            now.second()
        );
    } else {
        let _ = write!(ts, "????-??-?? ??:??:??");
    }

    ts
}

fn format_rtc_hm<I2C, IC>(rtc: &mut Ds323x<I2C, IC>) -> String<6>
where
    Ds323x<I2C, IC>: DateTimeAccess,
{
    let mut ts: String<6> = String::new();

    if let Ok(now) = rtc.datetime() {
        let _ = write!(ts, "{:02}:{:02}", now.hour(), now.minute());
    } else {
        let _ = write!(ts, "??:??");
    }

    ts
}


fn write_log_to_flash(
    flash: &mut embassy_rp::flash::Flash<'_, FLASH, Async, { 2 * 1024 * 1024 }>,
    index: usize,
    timestamp: &str,
    msg: &str,
) {
    if index >= MAX_LOGS {
        warn!("Max logs reached, rotating..");
        return;
    }

    let mut log_buf = [0x00u8; LOG_LENGTH];
    let mut formatted = String::<LOG_LENGTH>::new();
    let _ = write!(formatted, "{} {}", timestamp, msg);
    let bytes = formatted.as_bytes();
    let len = core::cmp::min(bytes.len(), LOG_LENGTH - 1);

    log_buf[..len].copy_from_slice(&bytes[..len]);
    log_buf[len] = 0;

    let offset = FLASH_LOG_START + (index * LOG_LENGTH) as u32;
    defmt::unwrap!(flash.blocking_write(offset, &log_buf));

    info!("Log saved: {}", formatted);
}

pub fn load_logs_into_vec(
    flash: &mut embassy_rp::flash::Flash<'_, FLASH, Async, { 2 * 1024 * 1024 }>,
) -> Vec<String<LOG_LENGTH>, MAX_LOGS> {
    let mut logs = Vec::new();
    let mut buf = [0u8; LOG_LENGTH];

    for i in 0..MAX_LOGS {
        let offset = FLASH_LOG_START + (i * LOG_LENGTH) as u32;
        if flash.blocking_read(offset, &mut buf).is_err() {
            break;
        }
        if buf.iter().all(|b| *b == 0xFF) {
            break;
        }
        if let Ok(log_utf8) = core::str::from_utf8(&buf) {
            let trimmed = log_utf8
                .trim_end_matches(|c: char| c == '\0' || c == '\u{FF}' || c.is_control());

            if !trimmed.is_empty() {
                let mut entry = String::<LOG_LENGTH>::new();
                if entry.push_str(trimmed).is_ok() {
                    logs.push(entry).ok();
                }
            }
        }
    }

    logs
}

fn update_wifi_log_cache(flash: &mut embassy_rp::flash::Flash<'_, FLASH, Async, { 2 * 1024 * 1024 }>) {
    let logs = load_logs_into_vec(flash);
    
    // Convert to the smaller cache format (limit to 64 entries for WiFi)
    let mut cache_logs: Vec<String<64>, 64> = Vec::new();
    let start_idx = if logs.len() > 64 { logs.len() - 64 } else { 0 };
    
    for log in logs.iter().skip(start_idx) {
        let mut cached_entry = String::<64>::new();
        let trimmed = &log[..core::cmp::min(log.len(), 63)];
        if cached_entry.push_str(trimmed).is_ok() {
            cache_logs.push(cached_entry).ok();
        }
    }
    
    // Update through the mutex
    embassy_futures::block_on(async {
        let mut logs_guard = tcp_server::CACHED_LOGS.lock().await;
        *logs_guard = Some(cache_logs);
        
        let mut updated_guard = tcp_server::LOGS_UPDATED.lock().await;
        *updated_guard = false;
    });
}

fn display_log_entry<S>(screen: &mut S, text: &str)
where
    S: DrawTarget<Color = Rgb565>,
{
    screen.clear(Rgb565::BLACK).ok();
    let style = MonoTextStyle::new(&FONT_6X10, Rgb565::WHITE);

    let trimmed = &text[..core::cmp::min(text.len(), 14)];
    Text::new(trimmed, Point::new(5, 30), style).draw(screen).ok();
}

async fn show_logs_on_lcd_page(
    flash: &mut embassy_rp::flash::Flash<'_, FLASH, Async, { 2 * 1024 * 1024 }>,
    screen: &mut impl DrawTarget<Color = Rgb565>,
    page: usize,
) -> usize {
    const LOGS_PER_PAGE: usize = 8;
    let logs = load_logs_into_vec(flash);
    if logs.is_empty() {
        display_log_entry(screen, "No logs found");
        Timer::after(Duration::from_secs(2)).await;
        return 0;
    }

    let mut index = page * LOGS_PER_PAGE;
    if index >= logs.len() {
        index = 0;
    }

    screen.clear(Rgb565::BLACK).ok();
    let style = MonoTextStyle::new(&FONT_6X10, Rgb565::WHITE);

    for line in 0..LOGS_PER_PAGE {
        let log_idx = index + line;
        if log_idx >= logs.len() {
            break;
        }
        let log = &logs[log_idx];
        let trimmed = &log[..core::cmp::min(log.len(), 18)];
        let y = 30 + line as i32 * 15;
        Text::new(trimmed, Point::new(5, y), style).draw(screen).ok();
    }

    index / LOGS_PER_PAGE + 1
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_rp::init(Default::default());
    info!("Starting PeekAlert with WiFi...");

    // Save pins for sensors before WiFi init
    let pin_26 = p.PIN_26;
    let pin_16 = p.PIN_16;
    let pin_14 = p.PIN_14;
    let pin_15 = p.PIN_15; // Erase button
    
    // Initialize WiFi network stack first
    info!("Initializing WiFi network stack...");
    let (stack, socket) = wifi_utils::init_network_stack(
        &spawner,
        p.PIN_23, // CYW43 power
        p.PIN_24, // CYW43 data
        p.PIN_25, // CYW43 CS
        p.PIN_29, // CYW43 clock
        p.PIO0,
        p.DMA_CH2,
    ).await;
    info!("WiFi network stack initialized successfully");

    // Initialize flash and other peripherals
    let mut flash = embassy_rp::flash::Flash::<_, Async, { 2 * 1024 * 1024 }>::new(p.FLASH, p.DMA_CH0);
    let mut adc = Adc::new(p.ADC, Irqs, AdcConfig::default());
    let mut adc_pin = Channel::new_pin(pin_26, Pull::None);

    let mut buzzer = Output::new(pin_16, Level::Low);
    let mut buzzer_on = false;
    let log_button = Input::new(pin_14, Pull::Up);
    let erase_button = Input::new(pin_15, Pull::Up);

    // === LCD Setup ===
    let screen_rst = Output::new(p.PIN_8, Level::Low);
    let screen_cs = Output::new(p.PIN_5, Level::High);
    let screen_dc = Output::new(p.PIN_9, Level::Low);
    let mut screen_config = SpiConfig::default();
    screen_config.frequency = 32_000_000;
    screen_config.phase = Phase::CaptureOnSecondTransition;
    screen_config.polarity = Polarity::IdleHigh;

    let screen_spi = Spi::new_blocking(p.SPI0, p.PIN_6, p.PIN_7, p.PIN_4, screen_config);
    let spi_bus: Mutex<NoopRawMutex, _> = Mutex::new(RefCell::new(screen_spi));
    let display_spi = SpiDevice::new(&spi_bus, screen_cs);
    let di = SPIInterface::new(display_spi, screen_dc);

    let mut screen = mipidsi::Builder::new(ST7735s, di)
        .reset_pin(screen_rst)
        .orientation(Orientation::new().rotate(Rotation::Deg180))
        .init(&mut embassy_time::Delay)
        .unwrap();

    display_log_entry(&mut screen, "Hi Weirdoo!");
    Timer::after(Duration::from_secs(2)).await;

    // === RTC Setup ===
    let i2c = I2c::new_blocking(p.I2C1, p.PIN_11, p.PIN_10, I2cConfig::default());
    let mut rtc = Ds323x::new_ds3231(i2c);

    if SET_RTC_TIME {
        let datetime = ds323x::NaiveDate::from_ymd_opt(2025, 5, 13)
            .unwrap()
            .and_hms_opt(23, 41, 0)
            .unwrap();
        rtc.set_datetime(&datetime).unwrap();
    }

    // Initialize flash storage
    defmt::unwrap!(flash.blocking_erase(FLASH_LOG_START, FLASH_LOG_START + ERASE_SIZE as u32));
    
    unsafe {
        FLASH_INITIALIZED = true;
    }

    // Initialize WiFi log cache
    update_wifi_log_cache(&mut flash);

    // Start WiFi servers
    spawner.spawn(tcp_server::tcp_server_task(stack, socket)).unwrap();
    spawner.spawn(web_server::web_server_task(stack)).unwrap();

    info!("WiFi AP 'PeekAlert' started");
    info!("Web interface: http://192.168.4.1");
    info!("TCP server: 192.168.4.1:8080");

    // Calibrate light sensor
    let calibration_light = adc.read(&mut adc_pin).await.unwrap();
    let threshold = calibration_light / 2;
    info!(
        "Calibrated light level: {}, threshold: {}",
        calibration_light, threshold
    );

    let mut current_log_page = 0;
    let mut last_log_button_state = true;
    let mut last_erase_button_state = true;

    loop {
        // Handle log display button
        let log_button_now = log_button.is_high();
        if last_log_button_state == false && log_button_now == true {
            current_log_page = show_logs_on_lcd_page(&mut flash, &mut screen, current_log_page).await;
        }
        last_log_button_state = log_button_now;

        // Handle Erase button
        let erase_button_now = erase_button.is_high();
        if last_erase_button_state == true && erase_button_now == false {
            info!("Erase button pressed - erasing flash logs");
            display_log_entry(&mut screen, "Erasing...");
            Timer::after(Duration::from_millis(500)).await;

            if flash.blocking_erase(FLASH_LOG_START, FLASH_LOG_START + ERASE_SIZE as u32).is_ok() {
                unsafe {
                CURRENT_LOG_INDEX = 0; 
            }

            update_wifi_log_cache(&mut flash); // Optional: keep if web UI still uses cache

            display_log_entry(&mut screen, "Erased");
            info!("Flash logs erased and log index reset");
        } else {
            warn!("Failed to erase flash logs");
            display_log_entry(&mut screen, "Erase Failed!");
        }

        Timer::after(Duration::from_secs(1)).await;
    }
    last_erase_button_state = erase_button_now;


        // Light detection logic
        let light = adc.read(&mut adc_pin).await.unwrap();
        let full_timestamp = format_rtc_timestamp(&mut rtc);
        let short_timestamp = format_rtc_hm(&mut rtc);

        if light < threshold {
            if !buzzer_on {
                buzzer.set_high();
                buzzer_on = true;
                unsafe {
                    if CURRENT_LOG_INDEX >= MAX_LOGS {
                        flash
                        .blocking_erase(FLASH_LOG_START, FLASH_LOG_START + ERASE_SIZE as u32)
                        .ok();
                        CURRENT_LOG_INDEX = 0;
                    }
                    write_log_to_flash(&mut flash, CURRENT_LOG_INDEX, &full_timestamp, "BUSTED!");
                    CURRENT_LOG_INDEX += 1;
                }
                // Display on LCD with short format:
                let mut msg = String::<20>::new();
                let _ = write!(msg, "{} BUSTED!", short_timestamp);
                display_log_entry(&mut screen, &msg);
                update_wifi_log_cache(&mut flash);
            }
            } else {
                if buzzer_on {
                    buzzer.set_low();
                    buzzer_on = false;
                    unsafe {
                        if CURRENT_LOG_INDEX >= MAX_LOGS {
                            flash
                                .blocking_erase(FLASH_LOG_START, FLASH_LOG_START + ERASE_SIZE as u32)
                                .ok();
                            CURRENT_LOG_INDEX = 0;
                        }
                        write_log_to_flash(&mut flash, CURRENT_LOG_INDEX, &full_timestamp, "No Peek");
                        CURRENT_LOG_INDEX += 1;
                    }
                    // Display on LCD with short format:
                    let mut msg = String::<20>::new();
                    let _ = write!(msg, "{} No Peek", short_timestamp);
                    display_log_entry(&mut screen, &msg);
                    update_wifi_log_cache(&mut flash);
                }
            }


        Timer::after(Duration::from_millis(200)).await;
    }
}