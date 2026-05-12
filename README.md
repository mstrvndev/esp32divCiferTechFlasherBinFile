<div align="center">
  <h1>🚀 ESP32-DIV CiferTech Firmware Flasher (GUI) 🚀</h1>
  <p><strong>The Ultimate Fix for ESP32-DIV V2 White Screen & Bootloop Issues</strong></p>

  [![Rust](https://img.shields.io/badge/Made%20with-Rust-orange.svg)](https://www.rust-lang.org/)
  [![Platform](https://img.shields.io/badge/Platform-Windows-blue.svg)](https://microsoft.com)
  [![License](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)
</div>

## 📌 What is this?
The **ESP32-DIV CiferTech Flasher** is a native, blazing-fast GUI tool built in **Rust** designed specifically to flash `.bin` firmware files to your **CiferTech ESP32-DIV V2 (ESP32-S3)** device.

If you have experienced the dreaded **"White Screen of Death"** or infinite bootloops after flashing a firmware update, this tool is your permanent solution! 

## 🛠️ The Problem it Solves
When downloading standalone firmware (e.g., `ESP32-DIV-1.5.3.bin`), it is often just the *application binary*. Flashing this binary directly to offset `0x0` overrides your bootloader, completely breaking the device and causing a **white screen** upon reboot.

### ✨ The Solution
This tool **embeds the official CiferTech ESP32-S3 Bootloader and Partition Table directly into the executable**. When you flash a `.bin` file, the GUI automatically reconstructs the memory layout via `esptool`:
- ✅ `0x00000` -> Official CiferTech Bootloader
- ✅ `0x08000` -> Correct Partition Table (`partitions.bin`)
- ✅ `0x10000` -> Your selected `.bin` Firmware Application

No more manual command-line typing. No more corrupted memory. Just pure, 1-click flashing!

## 🌟 Features
- **User-Friendly GUI**: Built using `egui`/`eframe`. Say goodbye to command lines!
- **Auto-Detect COM Ports**: Leave the port field blank, and it will automatically find your ESP32-S3.
- **Embedded Failsafes**: Ships with the correct bootloader and partition table built-in.
- **Real-Time Logs**: Watch the `esptool` flashing process live directly inside the window.
- **Standalone Executable**: Written in Rust, it compiles down to a single lightweight `.exe` file.

## 🚀 How to Use (Pre-compiled)
1. Head over to the **[Releases](#)** page (or build from source).
2. Download `cifertech-flasher.exe`.
3. Open the tool, click **Browse**, and select your CiferTech firmware `.bin` file.
4. Click **⚡ FLASH DEVICE! ⚡**.
5. Done! Your ESP32-DIV V2 will reboot flawlessly.

## 💻 Building from Source
If you want to compile the flasher yourself, you'll need [Rust](https://www.rust-lang.org/tools/install) and Python installed on your machine.

```bash
# Clone the repository
git clone https://github.com/mstrvndev/esp32divCiferTechFlasherBinFile.git

# Navigate into the directory
cd esp32divCiferTechFlasherBinFile

# Build the release executable
cargo build --release
```
The compiled executable will be located in `target/release/cifertech-flasher.exe`.

## 📦 Requirements
- **Python**: Required for `esptool` integration.
- **esptool**: Ensure `esptool` is installed via `pip install esptool`.

## 🔍 SEO Keywords
*ESP32-DIV, CiferTech, ESP32-DIV V2, ESP32-S3, White Screen Fix, ESP32 Bootloop, ESP32 Flasher GUI, Rust ESP32 Flasher, esptool GUI, CiferTech Firmware Update, ESP32-DIV-1.5.3.bin.*

---
<div align="center">
  <p>Built with ❤️ using Rust</p>
</div>
