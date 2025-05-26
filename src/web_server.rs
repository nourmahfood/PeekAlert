use embassy_net::{Stack, tcp::TcpSocket};
use defmt::*;
use embedded_io_async::Write; 
use core::fmt::Write as FmtWrite;
use heapless::String;

#[embassy_executor::task]
pub async fn web_server_task(stack: &'static Stack<'static>) {
    info!("Web server task started on port 80");
    
    loop {
        // Create a new socket for each connection with fresh buffers
        let mut rx_buffer = [0; 1024];
        let mut tx_buffer = [0; 8192]; // Larger buffer for HTML content
        let mut socket = TcpSocket::new(*stack, &mut rx_buffer, &mut tx_buffer);
        
        // Listen for connections on port 80
        if let Err(e) = socket.accept(80).await {
            warn!("Failed to accept web connection: {:?}", e);
            continue;
        }
        
        info!("Web connection accepted!");
        
        // Handle the connection
        handle_web_connection(&mut socket).await;
        
        // Close the connection
        socket.close();
        
        // Small delay before accepting next connection
        embassy_time::Timer::after_millis(100).await;
    }
}

async fn handle_web_connection(socket: &mut TcpSocket<'_>) {
    let mut rx_buffer = [0; 512];
    
    // Read request
    match socket.read(&mut rx_buffer).await {
        Ok(n) => {
            info!("Read {} bytes from web client", n);
            
            // Parse the request to determine what to serve
            if let Ok(request) = core::str::from_utf8(&rx_buffer[..n]) {
                if request.contains("GET /logs") {
                    send_logs_page(socket).await;
                } else if request.contains("GET /api/logs") {
                    send_logs_json(socket).await;
                } else {
                    send_main_page(socket).await;
                }
            } else {
                send_main_page(socket).await;
            }
        }
        Err(e) => {
            warn!("Failed to read from web socket: {:?}", e);
            return;
        }
    }
}

async fn send_main_page(socket: &mut TcpSocket<'_>) {
    let response = generate_main_page();
    
    if let Err(e) = socket.write_all(response.as_bytes()).await {
        warn!("Failed to write main page: {:?}", e);
    }
}

async fn send_logs_page(socket: &mut TcpSocket<'_>) {
    let response = generate_logs_page();
    
    if let Err(e) = socket.write_all(response.await.as_bytes()).await {
        warn!("Failed to write logs page: {:?}", e);
    }
}

async fn send_logs_json(socket: &mut TcpSocket<'_>) {
    let response = generate_logs_json();
    
    if let Err(e) = socket.write_all(response.await.as_bytes()).await {
        warn!("Failed to write logs JSON: {:?}", e);
    }
}
fn generate_main_page() -> String<4096> {
    let mut response = String::new();
    
    // HTTP headers
    let _ = FmtWrite::write_str(&mut response, "HTTP/1.1 200 OK\r\n");
    let _ = FmtWrite::write_str(&mut response, "Content-Type: text/html\r\n");
    let _ = FmtWrite::write_str(&mut response, "Connection: close\r\n");
    let _ = FmtWrite::write_str(&mut response, "\r\n");
    
    // HTML content
    let _ = FmtWrite::write_str(&mut response, "<!DOCTYPE html>\n");
    let _ = FmtWrite::write_str(&mut response, "<html>\n");
    let _ = FmtWrite::write_str(&mut response, "<head>\n");
    let _ = FmtWrite::write_str(&mut response, "    <title>PeekAlert</title>\n");
    let _ = FmtWrite::write_str(&mut response, "    <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    let _ = FmtWrite::write_str(&mut response, "    <style>\n");
    let _ = FmtWrite::write_str(&mut response, "        body { font-family: Arial, sans-serif; margin: 20px; background: #f0f0f0; }\n");
    let _ = FmtWrite::write_str(&mut response, "        .container { max-width: 800px; margin: 0 auto; background: white; padding: 20px; border-radius: 8px; }\n");
    let _ = FmtWrite::write_str(&mut response, "        .header { text-align: center; color: #333; margin-bottom: 30px; }\n");
    let _ = FmtWrite::write_str(&mut response, "        .card { background: #f9f9f9; padding: 15px; margin: 10px 0; border-radius: 5px; border-left: 4px solid #007acc; }\n");
    let _ = FmtWrite::write_str(&mut response, "        .button { display: inline-block; padding: 10px 20px; background: #007acc; color: white; text-decoration: none; border-radius: 5px; margin: 5px; }\n");
    let _ = FmtWrite::write_str(&mut response, "        .button:hover { background: #005a9e; }\n");
    let _ = FmtWrite::write_str(&mut response, "        .status { text-align: center; margin: 20px 0; font-size: 18px; }\n");
    let _ = FmtWrite::write_str(&mut response, "    </style>\n");
    let _ = FmtWrite::write_str(&mut response, "</head>\n");
    let _ = FmtWrite::write_str(&mut response, "<body>\n");
    let _ = FmtWrite::write_str(&mut response, "    <div class=\"container\">\n");
    let _ = FmtWrite::write_str(&mut response, "        <h1 class=\"header\">PeekAlert</h1>\n");
    let _ = FmtWrite::write_str(&mut response, "        <div class=\"status\">Device Status: <strong style=\"color: green;\">Online</strong></div>\n");
    
    let _ = FmtWrite::write_str(&mut response, "        <div class=\"card\">\n");
    let _ = FmtWrite::write_str(&mut response, "            <h3>System Information</h3>\n");
    let _ = FmtWrite::write_str(&mut response, "            <p><strong>Device:</strong> Raspberry Pi Pico W</p>\n");
    let _ = FmtWrite::write_str(&mut response, "            <p><strong>Function:</strong> Light Detection & Logging</p>\n");
    let _ = FmtWrite::write_str(&mut response, "            <p><strong>WiFi AP:</strong> Peeko</p>\n");
    let _ = FmtWrite::write_str(&mut response, "            <p><strong>IP Address:</strong> 192.168.4.1</p>\n");
    let _ = FmtWrite::write_str(&mut response, "        </div>\n");
    
    let _ = FmtWrite::write_str(&mut response, "        <div class=\"card\">\n");
    let _ = FmtWrite::write_str(&mut response, "            <h3>Log Management</h3>\n");
    let _ = FmtWrite::write_str(&mut response, "            <p>Access and view your light detection logs:</p>\n");
    let _ = FmtWrite::write_str(&mut response, "            <a href=\"/logs\" class=\"button\">View All Logs</a>\n");
    let _ = FmtWrite::write_str(&mut response, "            <a href=\"/api/logs\" class=\"button\">Download JSON</a>\n");
    let _ = FmtWrite::write_str(&mut response, "        </div>\n");
    
    let _ = FmtWrite::write_str(&mut response, "        <div class=\"card\">\n");
    let _ = FmtWrite::write_str(&mut response, "            <h3>Device Controls</h3>\n");
    let _ = FmtWrite::write_str(&mut response, "            <p>Use the physical buttons on your device:</p>\n");

let _ = FmtWrite::write_str(&mut response, "            <p><strong>Button 1:</strong> View logs on LCD display</p>\n");
    let _ = FmtWrite::write_str(&mut response, "            <p><strong>Button 2:</strong> Sync logs to WiFi (manual refresh)</p>\n");
    let _ = FmtWrite::write_str(&mut response, "        </div>\n");
    
    let _ = FmtWrite::write_str(&mut response, "        <div class=\"card\">\n");
    let _ = FmtWrite::write_str(&mut response, "            <h3>TCP Access</h3>\n");
    let _ = FmtWrite::write_str(&mut response, "            <p>For programmatic access:</p>\n");
    let _ = FmtWrite::write_str(&mut response, "            <p><strong>TCP Server:</strong> 192.168.4.1:8080</p>\n");
    let _ = FmtWrite::write_str(&mut response, "            <p><strong>Commands:</strong> GET_LOGS, GET_COUNT</p>\n");
    let _ = FmtWrite::write_str(&mut response, "        </div>\n");
    
    let _ = FmtWrite::write_str(&mut response, "    </div>\n");
    let _ = FmtWrite::write_str(&mut response, "</body>\n");
    let _ = FmtWrite::write_str(&mut response, "</html>\n");
    
    response
}

async fn generate_logs_page() -> String<4096> {
    let mut response = String::new();
    
    //Get current log count using mutex lock
    let log_count = {
        let cached_logs = crate::tcp_server::CACHED_LOGS.lock();
        cached_logs.await.as_ref().map(|logs| logs.len()).unwrap_or(0)
    };
    
    // HTTP headers
    let _ = FmtWrite::write_str(&mut response, "HTTP/1.1 200 OK\r\n");
    let _ = FmtWrite::write_str(&mut response, "Content-Type: text/html\r\n");
    let _ = FmtWrite::write_str(&mut response, "Connection: close\r\n");
    let _ = FmtWrite::write_str(&mut response, "\r\n");
    
    // HTML content
    let _ = FmtWrite::write_str(&mut response, "<!DOCTYPE html>\n");
    let _ = FmtWrite::write_str(&mut response, "<html>\n");
    let _ = FmtWrite::write_str(&mut response, "<head>\n");
    let _ = FmtWrite::write_str(&mut response, "    <title>Detection Logs</title>\n");
    let _ = FmtWrite::write_str(&mut response, "    <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    let _ = FmtWrite::write_str(&mut response, "    <meta http-equiv=\"refresh\" content=\"10\">\n");
    let _ = FmtWrite::write_str(&mut response, "    <style>\n");
    let _ = FmtWrite::write_str(&mut response, "        body { font-family: Arial, sans-serif; margin: 20px; background: #f0f0f0; }\n");
    let _ = FmtWrite::write_str(&mut response, "        .container { max-width: 1000px; margin: 0 auto; background: white; padding: 20px; border-radius: 8px; }\n");
    let _ = FmtWrite::write_str(&mut response, "        .header { text-align: center; color: #333; margin-bottom: 20px; }\n");
    let _ = FmtWrite::write_str(&mut response, "        .log-entry { background: #f9f9f9; padding: 10px; margin: 5px 0; border-radius: 5px; font-family: monospace; }\n");
    let _ = FmtWrite::write_str(&mut response, "        .busted { border-left: 4px solid #dc3545; }\n");
    let _ = FmtWrite::write_str(&mut response, "        .normal { border-left: 4px solid #28a745; }\n");
    let _ = FmtWrite::write_str(&mut response, "        .back-btn { display: inline-block; padding: 8px 16px; background: #007acc; color: white; text-decoration: none; border-radius: 5px; margin-bottom: 20px; }\n");
    let _ = FmtWrite::write_str(&mut response, "        .stats { text-align: center; margin: 20px 0; padding: 15px; background: #e9ecef; border-radius: 5px; }\n");
    let _ = FmtWrite::write_str(&mut response, "    </style>\n");
    let _ = FmtWrite::write_str(&mut response, "</head>\n");
    let _ = FmtWrite::write_str(&mut response, "<body>\n");
    let _ = FmtWrite::write_str(&mut response, "    <div class=\"container\">\n");
    let _ = FmtWrite::write_str(&mut response, "        <a href=\"/\" class=\"back-btn\">← Back to Home</a>\n");
    let _ = FmtWrite::write_str(&mut response, "        <h1 class=\"header\">Detection Logs</h1>\n");
    
    let _ = FmtWrite::write_str(&mut response, "        <div class=\"stats\">\n");
    let _ = FmtWrite::write_fmt(&mut response, format_args!("            <strong>Total Log Entries:</strong> {}<br>\n", log_count));
    let _ = FmtWrite::write_str(&mut response, "            <small>Page refreshes every 10 seconds</small>\n");
    let _ = FmtWrite::write_str(&mut response, "        </div>\n");
    
    //Display recent logs using mutex lock
    {
        let cached_logs = crate::tcp_server::CACHED_LOGS.lock();
        if let Some(logs) = cached_logs.await.as_ref() {
            let display_count = core::cmp::min(logs.len(), 10); // Show last 10 entries
            let start_idx = if logs.len() > 10 { logs.len() - 10 } else { 0 };
            
            for (i, log) in logs.iter().enumerate().skip(start_idx) {
                let class = if log.contains("BUSTED") { "busted" } else { "normal" };
                let _ = FmtWrite::write_fmt(&mut response, format_args!("        <div class=\"log-entry {}\">\n", class));
                let _ = FmtWrite::write_fmt(&mut response, format_args!("            <strong>#{}</strong> {}\n", i + 1, log));

let _ = FmtWrite::write_str(&mut response, "        </div>\n");
            }
            
            if logs.len() > 10 {
                let _ = FmtWrite::write_str(&mut response, "        <div class=\"stats\">\n");
                let _ = FmtWrite::write_fmt(&mut response, format_args!("            <small>Showing last {} entries. Use TCP or JSON API for complete logs.</small>\n", display_count));
                let _ = FmtWrite::write_str(&mut response, "        </div>\n");
            }
        } else {
            let _ = FmtWrite::write_str(&mut response, "        <div class=\"stats\">\n");
            let _ = FmtWrite::write_str(&mut response, "            <p>No logs available. Trigger some light detection events!</p>\n");
            let _ = FmtWrite::write_str(&mut response, "        </div>\n");
        }
    }
    
    let _ = FmtWrite::write_str(&mut response, "    </div>\n");
    let _ = FmtWrite::write_str(&mut response, "</body>\n");
    let _ = FmtWrite::write_str(&mut response, "</html>\n");
    
    response
}

async fn generate_logs_json() -> String<2048> {
    let mut response = String::new();
    
    // HTTP headers
    let _ = FmtWrite::write_str(&mut response, "HTTP/1.1 200 OK\r\n");
    let _ = FmtWrite::write_str(&mut response, "Content-Type: application/json\r\n");
    let _ = FmtWrite::write_str(&mut response, "Connection: close\r\n");
    let _ = FmtWrite::write_str(&mut response, "\r\n");
    
    // JSON content
    let _ = FmtWrite::write_str(&mut response, "{\n");
    let _ = FmtWrite::write_str(&mut response, "  \"device\": \"PeekAlert\",\n");
    let _ = FmtWrite::write_str(&mut response, "  \"timestamp\": \"live\",\n");
    let _ = FmtWrite::write_str(&mut response, "  \"logs\": [\n");
    
    // FIXED: Access logs using mutex lock
    {
        let cached_logs = crate::tcp_server::CACHED_LOGS.lock();
        if let Some(logs) = cached_logs.await.as_ref() {
            for (i, log) in logs.iter().enumerate() {
                let _ = FmtWrite::write_fmt(&mut response, format_args!("    {{\"id\": {}, \"entry\": \"{}\"}}", i + 1, log));
                if i < logs.len() - 1 {
                    let _ = FmtWrite::write_str(&mut response, ",");
                }
                let _ = FmtWrite::write_str(&mut response, "\n");
            }
        }
    }
    
    let _ = FmtWrite::write_str(&mut response, "  ]\n");
    let _ = FmtWrite::write_str(&mut response, "}\n");
    
    response
}