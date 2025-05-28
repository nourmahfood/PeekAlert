[![Review Assignment Due Date](https://classroom.github.com/assets/deadline-readme-button-22041afd0340ce965d47ae6ef1cefeee28c7c493a6346c4f15d667ab976d596c.svg)](https://classroom.github.com/a/eG_xYHDU)



# PeekAlert 

**PeekAlert** is an embedded Rust project designed for the Raspberry Pi Pico W, aimed at detecting and tracking screen-peeking attempts in real-time. Using WiFi communication, a local PHP-based web dashboard, and a custom Python client, the system logs and displays "peeking" events with low latency.

## Software Requirements

Before running the project, ensure the following software is installed:

-  [Rust Nightly Toolchain](https://rust-lang.org) with `thumbv8m-none-eabi` target
-  [Python 3](https://www.python.org/downloads/)
-  [XAMPP](https://www.apachefriends.org/index.html) for Apache server and MySQL
-  A serial terminal (e.g. `minicom`, `screen`, or `putty`) or log monitoring method
- Windows or Linux PC with WiFi adapter (for connecting to Pico AP)
-  Git, Cargo, and other Rust dev tools

## How to Test the Project

### 1. Setup Web Interface & Database

- Copy the entire `web/` folder (which contains your PHP files and API) into the `htdocs/` directory in your **XAMPP** installation (typically `C:\xampp\htdocs\` on Windows).

- Open **XAMPP Control Panel**, and start **Apache** and **MySQL** services.

- Open [http://localhost/phpmyadmin](http://localhost/phpmyadmin) in your browser.

- Use the **Import** tab to load the `create_table.sql` file from `/database` and create the necessary table for logging peeking attempts.

### 2. Run the Rust Firmware

- Flash the compiled Rust binary to your **Raspberry Pi Pico W** (using `elf2uf2`, `probe-rs`, or manual UF2 drag-and-drop).
- Once the firmware runs, the Pico W creates an Access Point (AP) with:
  - **SSID (Name):** `Peeko`
  - **Password:** `donotpeek`

### 3. Connect Your PC to the Pico W AP

- On your computer, connect to the `Peeko` WiFi network using the above credentials.

- Then **manually configure your IP settings**:
  - **IP Address:** `192.168.4.2`
  - **Subnet Mask:** `255.255.255.0` (often autofilled)
  - **Default Gateway:** `192.168.4.1`

### 4. Start the Python Client

- Open **Command Prompt** or Terminal.
- Navigate to the folder containing `windows_client.py`.
- Run:

```bash
python windows_client.py
```

Happy peeking detection!

For any issues or improvements, feel free to fork the repo or open an issue.
