#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

use eframe::egui;
use std::env;
use std::fs;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

const BOOTLOADER: &[u8] = include_bytes!("bootloader.bin");
const PARTITIONS: &[u8] = include_bytes!("partitions.bin");

enum FlashMessage {
    Log(String),
    Finished(bool), // success or not
}

struct FlasherApp {
    firmware_path: Option<String>,
    com_port: String,
    logs: String,
    is_flashing: bool,
    rx: Option<Receiver<FlashMessage>>,
}

impl Default for FlasherApp {
    fn default() -> Self {
        Self {
            firmware_path: None,
            com_port: String::new(),
            logs: String::from("Welcome to the CiferTech ESP32-DIV Flasher!\n"),
            is_flashing: false,
            rx: None,
        }
    }
}

impl FlasherApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }

    fn start_flash(&mut self) {
        if self.firmware_path.is_none() {
            self.logs.push_str("\n[!] Please select a firmware file first.\n");
            return;
        }

        self.is_flashing = true;
        self.logs.push_str("\n[*] Starting flash process...\n");

        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);

        let firmware_path = self.firmware_path.as_ref().unwrap().clone();
        let com_port = self.com_port.clone();

        thread::spawn(move || {
            let temp_dir = env::temp_dir();
            let bootloader_path = temp_dir.join("cifertech_bootloader.bin");
            let partitions_path = temp_dir.join("cifertech_partitions.bin");

            if let Err(e) = fs::write(&bootloader_path, BOOTLOADER) {
                let _ = tx.send(FlashMessage::Log(format!("Error writing bootloader: {}\n", e)));
                let _ = tx.send(FlashMessage::Finished(false));
                return;
            }
            if let Err(e) = fs::write(&partitions_path, PARTITIONS) {
                let _ = tx.send(FlashMessage::Log(format!("Error writing partitions: {}\n", e)));
                let _ = tx.send(FlashMessage::Finished(false));
                return;
            }

            let _ = tx.send(FlashMessage::Log("[*] Extracted bootloader and partition table.\n".to_string()));
            let _ = tx.send(FlashMessage::Log("[*] Invoking esptool...\n".to_string()));

            let mut cmd = Command::new("python");
            cmd.arg("-m")
               .arg("esptool")
               .arg("--chip").arg("esp32s3");
            
            if !com_port.trim().is_empty() {
                cmd.arg("--port").arg(com_port.trim());
            }
            
            cmd.arg("--baud").arg("460800")
               .arg("write_flash")
               .arg("0x0").arg(bootloader_path.to_str().unwrap())
               .arg("0x8000").arg(partitions_path.to_str().unwrap())
               .arg("0x10000").arg(&firmware_path);

            cmd.stdout(Stdio::piped());
            cmd.stderr(Stdio::piped());

            let mut child = match cmd.spawn() {
                Ok(c) => c,
                Err(e) => {
                    let _ = tx.send(FlashMessage::Log(format!("Failed to start esptool: {}\nMake sure Python and esptool are installed.\n", e)));
                    let _ = tx.send(FlashMessage::Finished(false));
                    return;
                }
            };

            if let Some(stdout) = child.stdout.take() {
                let tx_clone = tx.clone();
                thread::spawn(move || {
                    let reader = BufReader::new(stdout);
                    for line in reader.lines() {
                        if let Ok(l) = line {
                            let _ = tx_clone.send(FlashMessage::Log(format!("{}\n", l)));
                        }
                    }
                });
            }

            if let Some(stderr) = child.stderr.take() {
                let tx_clone = tx.clone();
                thread::spawn(move || {
                    let reader = BufReader::new(stderr);
                    for line in reader.lines() {
                        if let Ok(l) = line {
                            let _ = tx_clone.send(FlashMessage::Log(format!("{}\n", l)));
                        }
                    }
                });
            }

            let status = child.wait();
            
            let _ = fs::remove_file(bootloader_path);
            let _ = fs::remove_file(partitions_path);

            match status {
                Ok(s) if s.success() => {
                    let _ = tx.send(FlashMessage::Log("\n[*] SUCCESS! Device has been flashed properly.\n".to_string()));
                    let _ = tx.send(FlashMessage::Finished(true));
                }
                Ok(s) => {
                    let _ = tx.send(FlashMessage::Log(format!("\n[!] Flashing failed with exit code: {:?}\n", s.code())));
                    let _ = tx.send(FlashMessage::Finished(false));
                }
                Err(e) => {
                    let _ = tx.send(FlashMessage::Log(format!("\n[!] Flashing failed: {}\n", e)));
                    let _ = tx.send(FlashMessage::Finished(false));
                }
            }
        });
    }
}

impl eframe::App for FlasherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Read logs from background thread
        if let Some(rx) = &self.rx {
            while let Ok(msg) = rx.try_recv() {
                match msg {
                    FlashMessage::Log(text) => self.logs.push_str(&text),
                    FlashMessage::Finished(_success) => self.is_flashing = false,
                }
            }
        }

        // If flashing, request UI repaint so the logs keep updating live
        if self.is_flashing {
            ctx.request_repaint();
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("CiferTech ESP32-DIV V2 Flasher");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Firmware (.bin):");
                let display_path = match &self.firmware_path {
                    Some(p) => p.clone(),
                    None => "No file selected".to_string(),
                };
                ui.label(display_path);
                
                if ui.add_enabled(!self.is_flashing, egui::Button::new("Browse")).clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Bin File", &["bin"])
                        .pick_file()
                    {
                        self.firmware_path = Some(path.display().to_string());
                    }
                }
            });

            ui.horizontal(|ui| {
                ui.label("COM Port (optional):");
                ui.add_enabled(!self.is_flashing, egui::TextEdit::singleline(&mut self.com_port).hint_text("e.g. COM6"));
                ui.label("(Leave empty to auto-detect)");
            });

            ui.add_space(10.0);

            if ui.add_enabled(!self.is_flashing && self.firmware_path.is_some(), egui::Button::new("⚡ FLASH DEVICE! ⚡").min_size(egui::vec2(200.0, 40.0))).clicked() {
                self.start_flash();
            }

            ui.add_space(10.0);
            ui.separator();
            ui.label("Log Output:");

            egui::ScrollArea::vertical()
                .auto_shrink([false; 2])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.logs)
                            .font(egui::TextStyle::Monospace)
                            .desired_width(f32::INFINITY)
                            .interactive(false),
                    );
                });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([600.0, 450.0])
            .with_min_inner_size([400.0, 300.0]),
        ..Default::default()
    };
    eframe::run_native(
        "CiferTech ESP32-DIV Flasher",
        options,
        Box::new(|cc| Ok(Box::new(FlasherApp::new(cc)))),
    )
}
