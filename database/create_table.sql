CREATE DATABASE IF NOT EXISTS wifi_logs_db;
USE wifi_logs_db;

CREATE TABLE IF NOT EXISTS intrusion_logs (
    id INT AUTO_INCREMENT PRIMARY KEY,
    timestamp DATETIME NOT NULL,
    description TEXT NOT NULL,
    UNIQUE KEY unique_log (timestamp, description)
);
