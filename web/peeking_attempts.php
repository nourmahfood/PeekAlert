<?php
require_once('db_config.php');

// Fetch all logs ordered by timestamp descending
$stmt = $pdo->query("SELECT id, timestamp, description FROM intrusion_logs ORDER BY timestamp DESC");
$logs = $stmt->fetchAll(PDO::FETCH_ASSOC);

function format_description($desc) {
    if (strpos($desc, 'BUSTED') !== false) {
        $custom_desc = "ALERT Peeking Detected";
        return '<span style="color: red; font-weight: bold;">🚨 ' . htmlspecialchars($custom_desc) . '</span>';
    } elseif (strpos($desc, 'No Peek') !== false) {
        $custom_desc = "No More Peeking Detected";
        return '<span style="color: green; font-weight: bold;">' . htmlspecialchars($custom_desc) . '</span>';
    }
    return htmlspecialchars($desc);
}
?>

<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8" />
    <title>PeekAlert</title>
    <link rel="icon" href="alert-bell-notice.svg" type="image/svg+xml">
    <link rel="stylesheet" href="css/style.css" />
</head>
<body>
    <div class="container">
        <h1>Peeking Attempts</h1>

        <table>
            <thead>
                <tr>
                    <th>ID</th>
                    <th>Timestamp</th>
                    <th>Description</th>
                </tr>
            </thead>
            <tbody>
                <?php if (count($logs) === 0): ?>
                    <tr><td colspan="3">No logs found.</td></tr>
                <?php else: ?>
                    <?php foreach ($logs as $log): ?>
                    <tr>
                        <td><?= htmlspecialchars($log['id']) ?></td>
                        <td><?= htmlspecialchars($log['timestamp']) ?></td>
                        <td><?= format_description($log['description']) ?></td>
                    </tr>
                    <?php endforeach; ?>
                <?php endif; ?>
            </tbody>
        </table>
    </div>
</body>
</html>