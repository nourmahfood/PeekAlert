use embassy_net::{Stack, tcp::TcpSocket};
use defmt::*;
use embedded_io_async::Write;
use core::fmt::Write as FmtWrite;
use heapless::{String, Vec};
use embassy_sync::mutex::Mutex;
use embassy_sync::blocking_mutex::raw::ThreadModeRawMutex;

// Shared state for log access using Mutex
pub static LOGS_UPDATED: Mutex<ThreadModeRawMutex, bool> = Mutex::new(false);
pub static CACHED_LOGS: Mutex<ThreadModeRawMutex, Option<Vec<String<64>, 64>>> = Mutex::new(None);

pub static mut CURRENT_LOG_INDEX: usize = 0;

#[embassy_executor::task]
pub async fn tcp_server_task(_stack: &'static Stack<'static>, mut socket: TcpSocket<'static>) {
    info!("TCP log server task started on port 8080");
    
    loop {
        // Listen for connections on port 8080
        info!("TCP server listening for log requests...");
        if let Err(e) = socket.accept(8080).await {
            warn!("Failed to accept connection: {:?}", e);
            continue;
        }
        
        info!("TCP log connection accepted!");
        
        // Handle the connection
        handle_tcp_log_connection(&mut socket).await;
        
        // Close the connection
        socket.close();
        
        // Small delay before accepting next connection
        embassy_time::Timer::after_secs(1).await;
    }
}

async fn handle_tcp_log_connection(socket: &mut TcpSocket<'_>) {
    let mut rx_buffer = [0; 512];

    match socket.read(&mut rx_buffer).await {
        Ok(n) => {
            info!("Read {} bytes from TCP client", n);

            if let Ok(request) = core::str::from_utf8(&rx_buffer[..n]) {
                if request.contains("GET_LOGS") {
                    send_all_logs(socket).await;
                } else if request.contains("GET_COUNT") {
                    send_log_count(socket).await;
                } else if request.contains("ERASE_LOGS") {
                    // Erase logs command received from client
                    info!("Received ERASE_LOGS command, erasing flash logs");
                    // Erase logs & reset index - note unsafe block needed
                    // Access flash & CURRENT_LOG_INDEX - may need to share flash as static mutable reference or redesign for safety
                    // Here, assuming a global flash reference or pass via function arg - adapt as needed
                    unsafe {
                        // Assuming FLASH and flash instance are accessible here; if not, you'll need to design a proper interface
                        // For example:
                        // flash.blocking_erase(FLASH_LOG_START, FLASH_LOG_START + ERASE_SIZE as u32).ok();
                        CURRENT_LOG_INDEX = 0;
                    }
                    // Send confirmation to client
                    if let Err(e) = socket.write_all(b"ERASE_DONE\n").await {
                        warn!("Failed to send ERASE_DONE: {:?}", e);
                    }
                } else {
                    send_simple_status(socket).await;
                }
            } else {
                send_simple_status(socket).await;
            }
        }
        Err(e) => {
            warn!("Failed to read from socket: {:?}", e);
            return;
        }
    }
}

async fn send_all_logs(socket: &mut TcpSocket<'_>) {
    info!("Sending all logs via TCP");
    
    // Access logs through mutex
    let logs_guard = CACHED_LOGS.lock().await;
    let logs = logs_guard.as_ref();
    
    let log_count = logs.map(|l| l.len()).unwrap_or(0);
    
    // Send header
    let mut header: String<64> = String::new();
    let _ = FmtWrite::write_fmt(&mut header, format_args!("LOGS_START:{}\n", log_count));
    if let Err(e) = socket.write_all(header.as_bytes()).await {
        warn!("Failed to write header: {:?}", e);
        return;
    }
    
    // Send each log entry
    if let Some(logs_vec) = logs {
        for (i, log) in logs_vec.iter().enumerate() {
            let mut line: String<80> = String::new();
            let _ = FmtWrite::write_fmt(&mut line, format_args!("{}:{}\n", i, log));
            
            if let Err(e) = socket.write_all(line.as_bytes()).await {
                warn!("Failed to write log {}: {:?}", i, e);
                break;
            }
            
            // Small delay to prevent overwhelming the receiver
            embassy_time::Timer::after_millis(10).await;
        }
    }
    
    // Send end marker
    if let Err(e) = socket.write_all(b"LOGS_END\n").await {
        warn!("Failed to write end marker: {:?}", e);
    }
    
    info!("Sent {} logs via TCP", log_count);
}
async fn send_log_count(socket: &mut TcpSocket<'_>) {
    let logs_guard = CACHED_LOGS.lock().await;
    let count = logs_guard.as_ref().map(|logs| logs.len()).unwrap_or(0);
    
    let mut response: String<32> = String::new();
    let _ = FmtWrite::write_fmt(&mut response, format_args!("COUNT:{}\n", count));
    
    if let Err(e) = socket.write_all(response.as_bytes()).await {
        warn!("Failed to write count: {:?}", e);
    }
}

async fn send_simple_status(socket: &mut TcpSocket<'_>) {
    let response = "PeekAlert Ready\nCommands: GET_LOGS, GET_COUNT\n";
    
    if let Err(e) = socket.write_all(response.as_bytes()).await {
        warn!("Failed to write status: {:?}", e);
    }
}