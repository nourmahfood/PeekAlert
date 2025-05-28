<?php

header('Content-Type: application/json');
require_once('../db_config.php');

// Enable error logging
ini_set('display_errors', 1);
ini_set('display_startup_errors', 1);
error_reporting(E_ALL);

// Read raw JSON input
$input = file_get_contents('php://input');
$data = json_decode($input, true);

// Validate input structure
if (!$data || !isset($data['logs']) || !is_array($data['logs'])) {
    http_response_code(400);
    echo json_encode(["error" => "Invalid input", "received" => $input]);
    exit;
}

try {
    $pdo->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_EXCEPTION);
    $stmt = $pdo->prepare("INSERT IGNORE INTO intrusion_logs (timestamp, description) VALUES (?, ?)");

    $inserted = 0;

    foreach ($data['logs'] as $log) {
        // Normalize input if sent as string
        if (!is_array($log)) {
            $log = [
                'timestamp' => null,
                'description' => $log
            ];
        }

        $timeStr = $log['timestamp'] ?? null;
        $description = trim($log['description'] ?? '');

        // Validate timestamp format 'Y-m-d H:i:s'
        $timestamp = date('Y-m-d H:i:s'); // Default to now
        if ($timeStr) {
            $dt = DateTime::createFromFormat('Y-m-d H:i:s', $timeStr);
            if ($dt !== false) {
                $timestamp = $dt->format('Y-m-d H:i:s');
            }
        }

        // Insert into DB
        if ($stmt->execute([$timestamp, $description])) {
            if ($stmt->rowCount() > 0) {
                $inserted++;
            }
        }
    }

    echo json_encode([
        "status" => "success",
        "inserted" => $inserted,
        "duplicates" => count($data['logs']) - $inserted,
        "total" => count($data['logs'])
    ]);

} catch (PDOException $e) {
    http_response_code(500);
    echo json_encode([
        "error" => "Database error",
        "message" => $e->getMessage()
    ]);
}
