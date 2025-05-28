#!/usr/bin/env python3
"""
PeekAlert - Windows TCP Client
Connects to the Raspberry Pi Pico W to sync logs via WiFi and upload to PHP backend
"""

import socket
import json
import datetime
import os
import tkinter as tk
from tkinter import ttk, scrolledtext, messagebox, filedialog
import threading
import time
import requests  # New import for HTTP POST

class LoggerClient:
    def __init__(self):
        self.device_ip = "192.168.4.1"
        self.tcp_port = 8080
        self.web_port = 80
        self.connected = False
        self.logs = []
        
        # Create GUI
        self.setup_gui()
        
    def setup_gui(self):
        self.root = tk.Tk()
        self.root.title("PeekAlert - Client")
        self.root.geometry("800x600")
        
        main_frame = ttk.Frame(self.root, padding="10")
        main_frame.grid(row=0, column=0, sticky=(tk.W, tk.E, tk.N, tk.S))
        
        conn_frame = ttk.LabelFrame(main_frame, text="Device Connection", padding="10")
        conn_frame.grid(row=0, column=0, columnspan=2, sticky=(tk.W, tk.E), pady=(0, 10))
        
        ttk.Label(conn_frame, text="Device IP:").grid(row=0, column=0, sticky=tk.W)
        self.ip_var = tk.StringVar(value=self.device_ip)
        ip_entry = ttk.Entry(conn_frame, textvariable=self.ip_var, width=15)
        ip_entry.grid(row=0, column=1, padx=(5, 10))
        
        self.connect_btn = ttk.Button(conn_frame, text="Test Connection", command=self.test_connection)
        self.connect_btn.grid(row=0, column=2, padx=5)
        
        self.status_var = tk.StringVar(value="Not connected")
        status_label = ttk.Label(conn_frame, textvariable=self.status_var)
        status_label.grid(row=0, column=3, padx=(10, 0))
        
        btn_frame = ttk.Frame(main_frame)
        btn_frame.grid(row=1, column=0, columnspan=2, sticky=(tk.W, tk.E), pady=(0, 10))
        
        ttk.Button(btn_frame, text="Get Log Count", command=self.get_log_count).grid(row=0, column=0, padx=(0, 5))
        ttk.Button(btn_frame, text="Sync All Logs", command=self.sync_logs).grid(row=0, column=1, padx=5)
        ttk.Button(btn_frame, text="Open Web Interface", command=self.open_web_interface).grid(row=0, column=2, padx=5)
        ttk.Button(btn_frame, text="Clear Display", command=self.clear_display).grid(row=0, column=4, padx=(5, 0))
        
        auto_frame = ttk.LabelFrame(main_frame, text="Auto-Sync", padding="5")
        auto_frame.grid(row=2, column=0, columnspan=2, sticky=(tk.W, tk.E), pady=(0, 10))
        
        self.auto_sync_var = tk.BooleanVar()
        auto_check = ttk.Checkbutton(auto_frame, text="Auto-sync every", variable=self.auto_sync_var, command=self.toggle_auto_sync)
        auto_check.grid(row=0, column=0)
        
        self.interval_var = tk.StringVar(value="30")
        interval_entry = ttk.Entry(auto_frame, textvariable=self.interval_var, width=5)
        interval_entry.grid(row=0, column=1, padx=(5, 0))
        
        ttk.Label(auto_frame, text="seconds").grid(row=0, column=2, padx=(5, 0))
        
        log_frame = ttk.LabelFrame(main_frame, text="Device Logs", padding="10")
        log_frame.grid(row=3, column=0, columnspan=2, sticky=(tk.W, tk.E, tk.N, tk.S), pady=(0, 10))
        
        self.log_text = scrolledtext.ScrolledText(log_frame, width=80, height=20, wrap=tk.WORD)
        self.log_text.grid(row=0, column=0, sticky=(tk.W, tk.E, tk.N, tk.S))
        
        info_frame = ttk.LabelFrame(main_frame, text="Statistics", padding="5")
        info_frame.grid(row=4, column=0, columnspan=2, sticky=(tk.W, tk.E))
        
        self.stats_var = tk.StringVar(value="No logs loaded")
        stats_label = ttk.Label(info_frame, textvariable=self.stats_var)
        stats_label.grid(row=0, column=0)
        
        self.root.columnconfigure(0, weight=1)
        self.root.rowconfigure(0, weight=1)
        main_frame.columnconfigure(1, weight=1)
        main_frame.rowconfigure(3, weight=1)
        log_frame.columnconfigure(0, weight=1)
        log_frame.rowconfigure(0, weight=1)
        
        self.auto_sync_active = False
        self.auto_sync_thread = None
        
    def test_connection(self):
        self.device_ip = self.ip_var.get()
        def test_thread():
            try:
                self.status_var.set("Testing...")
                self.root.update()
                sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
                sock.settimeout(5)
                sock.connect((self.device_ip, self.tcp_port))
                sock.send(b"GET_COUNT\n")
                response = sock.recv(1024).decode('utf-8')
                sock.close()
                if "COUNT:" in response:
                    self.connected = True
                    self.status_var.set("✓ Connected")
                    self.log_text.insert(tk.END, f"[{self.get_timestamp()}] Connected to device at {self.device_ip}\n")
                    self.log_text.insert(tk.END, f"[{self.get_timestamp()}] Device response: {response.strip()}\n")
                else:
                    self.connected = False
                    self.status_var.set("✗ Invalid response")
            except Exception as e:
                self.connected = False
                self.status_var.set(f"✗ Connection failed")
                self.log_text.insert(tk.END, f"[{self.get_timestamp()}] Connection failed: {str(e)}\n")
        threading.Thread(target=test_thread, daemon=True).start()
        
    def get_log_count(self):
        if not self.connected:
            messagebox.showwarning("Not Connected", "Please test connection first")
            return
        def count_thread():
            try:
                sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
                sock.settimeout(10)
                sock.connect((self.device_ip, self.tcp_port))
                sock.send(b"GET_COUNT\n")
                response = sock.recv(1024).decode('utf-8')
                sock.close()
                if "COUNT:" in response:
                    count = response.split(":")[1].strip()
                    self.log_text.insert(tk.END, f"[{self.get_timestamp()}] Device has {count} log entries\n")
                    self.log_text.see(tk.END)
                else:
                    self.log_text.insert(tk.END, f"[{self.get_timestamp()}] Unexpected response: {response}\n")
            except Exception as e:
                self.log_text.insert(tk.END, f"[{self.get_timestamp()}] Error getting count: {str(e)}\n")
        threading.Thread(target=count_thread, daemon=True).start()
        
    def sync_logs(self):
        if not self.connected:
            messagebox.showwarning("Not Connected", "Please test connection first")
            return
        def sync_thread():
            try:
                self.log_text.insert(tk.END, f"[{self.get_timestamp()}] Starting log synchronization...\n")
                self.log_text.see(tk.END)
                self.root.update()
                sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
                sock.settimeout(30)
                sock.connect((self.device_ip, self.tcp_port))
                sock.send(b"GET_LOGS\n")
                logs_data = b""
                while True:
                    try:
                        chunk = sock.recv(4096)
                        if not chunk:
                            break
                        logs_data += chunk
                        if b"LOGS_END" in logs_data:
                            break
                    except socket.timeout:
                        break
                sock.close()
                response = logs_data.decode('utf-8', errors='ignore')
                lines = response.split('\n')
                self.logs.clear()
                log_count = 0
                busted_count = 0
                normal_count = 0
                for line in lines:
                    line = line.strip()
                    if line.startswith("LOGS_START:"):
                        log_count = int(line.split(":")[1])
                        self.log_text.insert(tk.END, f"[{self.get_timestamp()}] Receiving {log_count} logs...\n")
                    elif ":" in line and not line.startswith("LOGS_"):
                        try:
                            parts = line.split(":", 1)
                            if len(parts) == 2:
                                log_entry = parts[1]
                                self.logs.append(log_entry)
                                if "BUSTED" in log_entry:
                                    busted_count += 1
                                else:
                                    normal_count += 1
                        except:
                            pass
                    elif line == "LOGS_END":
                        break
                self.log_text.insert(tk.END, f"\n{'='*60}\n")
                self.log_text.insert(tk.END, f"DEVICE LOGS (Total: {len(self.logs)})\n")
                self.log_text.insert(tk.END, f"{'='*60}\n")
                for i, log in enumerate(self.logs, 1):
                    if "BUSTED" in log:
                        self.log_text.insert(tk.END, f" {i:3d}: {log}\n")
                    else:
                        self.log_text.insert(tk.END, f" {i:3d}: {log}\n")
                self.log_text.insert(tk.END, f"{'='*60}\n")
                self.stats_var.set(f"Logs: {len(self.logs)} | Alerts: {busted_count} | Normal: {normal_count}")
                self.log_text.see(tk.END)
                # Upload logs automatically after sync
                self.upload_logs_to_server()
            except Exception as e:
                self.log_text.insert(tk.END, f"[{self.get_timestamp()}] Sync error: {str(e)}\n")
        threading.Thread(target=sync_thread, daemon=True).start()
        
    def upload_logs_to_server(self):
        """Uploads unique logs with full timestamps to the backend."""
        if not self.logs:
            self.log_text.insert(tk.END, f"[{self.get_timestamp()}] No logs to upload.\n")
            return

        try:
            seen = set()
            unique_logs = []
    
            for log in self.logs:
                log = log.strip()
                # Check if the log starts with a full datetime
                if len(log) >= 20 and log[4] == '-' and log[7] == '-' and log[10] == ' ' and log[13] == ':' and log[16] == ':':
                    timestamp = log[:19]
                    description = log[20:].strip()
                    key = (timestamp, description)
                else:
                    # Malformed or no timestamp
                    timestamp = None
                    description = log
                    key = (timestamp, description)

                if key not in seen:
                    seen.add(key)
                    unique_logs.append({
                        "timestamp": timestamp,
                        "description": description
                    })

            if not unique_logs:
                self.log_text.insert(tk.END, f"[{self.get_timestamp()}] No unique logs to upload.\n")
                return

            url = "http://localhost/wifi_project/api/upload_log.php"
            headers = {'Content-Type': 'application/json'}
            payload = {"logs": unique_logs}

            self.log_text.insert(
                tk.END,
                f"[{self.get_timestamp()}] Uploading {len(unique_logs)} unique logs to server...\n"
            )

            response = requests.post(url, json=payload, headers=headers, timeout=10)

            if response.status_code == 200:
                self.log_text.insert(
                    tk.END,
                    f"[{self.get_timestamp()}] Server response: {response.text.strip()}\n"
                )
            else:
                self.log_text.insert(
                    tk.END,
                    f"[{self.get_timestamp()}] Upload failed: HTTP {response.status_code}\n"
                )

        except Exception as e:
            self.log_text.insert(
                tk.END,
                f"[{self.get_timestamp()}] Upload error: {str(e)}\n"
            )

    def open_web_interface(self):
        import webbrowser
        try:
            url = f"http://{self.device_ip}:{self.web_port}"
            webbrowser.open(url)
            self.log_text.insert(tk.END, f"[{self.get_timestamp()}] Opened web interface: {url}\n")
        except Exception as e:
            messagebox.showerror("Error", f"Failed to open web browser: {str(e)}")
            
    def clear_display(self):
        self.log_text.delete(1.0, tk.END)
        self.stats_var.set("Display cleared")
        
    def toggle_auto_sync(self):
        if self.auto_sync_var.get():
            if not self.connected:
                messagebox.showwarning("Not Connected", "Please test connection first")
                self.auto_sync_var.set(False)
                return
            try:
                interval = int(self.interval_var.get())
                if interval < 5:
                    messagebox.showwarning("Invalid Interval", "Minimum interval is 5 seconds")
                    self.auto_sync_var.set(False)
                    return
                self.auto_sync_active = True
                self.auto_sync_thread = threading.Thread(target=self.auto_sync_worker, daemon=True)
                self.auto_sync_thread.start()
                self.log_text.insert(tk.END, f"[{self.get_timestamp()}] Auto-sync started (every {interval}s)\n")
            except ValueError:
                messagebox.showerror("Invalid Interval", "Please enter a valid number of seconds")
                self.auto_sync_var.set(False)
        else:
            self.auto_sync_active = False
            self.log_text.insert(tk.END, f"[{self.get_timestamp()}] Auto-sync stopped\n")
            
    def auto_sync_worker(self):
        while self.auto_sync_active:
            try:
                interval = int(self.interval_var.get())
                time.sleep(interval)
                if self.auto_sync_active:
                    self.sync_logs()
            except Exception as e:
                self.log_text.insert(tk.END, f"[{self.get_timestamp()}] Auto-sync error: {str(e)}\n")
                break
                
    def get_timestamp(self):
        return datetime.datetime.now().strftime("%H:%M:%S")
        
    def run(self):
        self.root.protocol("WM_DELETE_WINDOW", self.on_closing)
        self.root.mainloop()
        
    def on_closing(self):
        self.auto_sync_active = False
        self.root.destroy()

def main():
    print("PeekAlert - Windows Client")
    print("Connecting to the Raspberry Pi Pico W via WiFi...")
    print("Default device IP: 192.168.4.1")
    print("Make sure you're connected to the 'Peeko' WiFi network")
    print("-" * 50)
    
    app = LoggerClient()
    app.run()

if __name__ == "__main__":
    main()