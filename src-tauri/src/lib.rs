// RGB HID Controller for Tauri
// Provides USB HID device enumeration and color control

use hidapi::HidApi;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::State;

// Global state to hold the connected HID device
struct HidState {
    device: Mutex<Option<hidapi::HidDevice>>,
    connected_info: Mutex<Option<DeviceInfo>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub vendor_id: u16,
    pub product_id: u16,
    pub manufacturer: String,
    pub product: String,
    pub serial_number: String,
    pub usage_page: u16,
    pub usage: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionStatus {
    pub connected: bool,
    pub device: Option<DeviceInfo>,
}

/// List all available HID devices
#[tauri::command]
fn list_hid_devices() -> Result<Vec<DeviceInfo>, String> {
    let api = HidApi::new().map_err(|e| format!("Failed to initialize HID API: {}", e))?;

    let devices: Vec<DeviceInfo> = api
        .device_list()
        .map(|device| DeviceInfo {
            vendor_id: device.vendor_id(),
            product_id: device.product_id(),
            manufacturer: device.manufacturer_string().unwrap_or_default().to_string(),
            product: device.product_string().unwrap_or_default().to_string(),
            serial_number: device.serial_number().unwrap_or_default().to_string(),
            usage_page: device.usage_page(),
            usage: device.usage(),
        })
        .collect();

    Ok(devices)
}

/// Connect to a specific HID device by vendor_id and product_id
#[tauri::command]
fn connect_device(
    state: State<HidState>,
    vendor_id: u16,
    product_id: u16,
) -> Result<ConnectionStatus, String> {
    let api = HidApi::new().map_err(|e| format!("Failed to initialize HID API: {}", e))?;

    // Find the device info first
    let device_info = api
        .device_list()
        .find(|d| d.vendor_id() == vendor_id && d.product_id() == product_id)
        .map(|d| DeviceInfo {
            vendor_id: d.vendor_id(),
            product_id: d.product_id(),
            manufacturer: d.manufacturer_string().unwrap_or_default().to_string(),
            product: d.product_string().unwrap_or_default().to_string(),
            serial_number: d.serial_number().unwrap_or_default().to_string(),
            usage_page: d.usage_page(),
            usage: d.usage(),
        });

    // Open the device
    let device = api
        .open(vendor_id, product_id)
        .map_err(|e| format!("Failed to open device: {}", e))?;

    // Store the device handle
    let mut device_lock = state
        .device
        .lock()
        .map_err(|e| format!("Failed to lock device state: {}", e))?;
    *device_lock = Some(device);

    // Store the device info
    let mut info_lock = state
        .connected_info
        .lock()
        .map_err(|e| format!("Failed to lock info state: {}", e))?;
    *info_lock = device_info.clone();

    Ok(ConnectionStatus {
        connected: true,
        device: device_info,
    })
}

/// Disconnect from the current HID device
#[tauri::command]
fn disconnect_device(state: State<HidState>) -> Result<ConnectionStatus, String> {
    let mut device_lock = state
        .device
        .lock()
        .map_err(|e| format!("Failed to lock device state: {}", e))?;
    *device_lock = None;

    let mut info_lock = state
        .connected_info
        .lock()
        .map_err(|e| format!("Failed to lock info state: {}", e))?;
    *info_lock = None;

    Ok(ConnectionStatus {
        connected: false,
        device: None,
    })
}

/// Get current connection status
#[tauri::command]
fn get_connection_status(state: State<HidState>) -> Result<ConnectionStatus, String> {
    let device_lock = state
        .device
        .lock()
        .map_err(|e| format!("Failed to lock device state: {}", e))?;

    let info_lock = state
        .connected_info
        .lock()
        .map_err(|e| format!("Failed to lock info state: {}", e))?;

    Ok(ConnectionStatus {
        connected: device_lock.is_some(),
        device: info_lock.clone(),
    })
}

/// Set RGB color on the connected device
/// Tries multiple common HID RGB protocols
#[tauri::command]
fn set_color(state: State<HidState>, r: u8, g: u8, b: u8) -> Result<String, String> {
    let device_lock = state
        .device
        .lock()
        .map_err(|e| format!("Failed to lock device state: {}", e))?;

    let device = device_lock
        .as_ref()
        .ok_or_else(|| "No device connected".to_string())?;

    // Try different common HID RGB protocols
    // Protocol 1: Simple [report_id, r, g, b] - most common
    let report_data: [u8; 64] = {
        let mut data = [0u8; 64];
        data[0] = 0x00; // Report ID (often 0 for simple devices)
        data[1] = r;
        data[2] = g;
        data[3] = b;
        data
    };

    // Try sending as a regular write first
    match device.write(&report_data) {
        Ok(bytes_written) => {
            return Ok(format!(
                "Color set to RGB({}, {}, {}) - {} bytes written",
                r, g, b, bytes_written
            ));
        }
        Err(e) => {
            // If regular write fails, try feature report
            println!("Regular write failed: {}, trying feature report...", e);
        }
    }

    // Try as a feature report
    match device.send_feature_report(&report_data) {
        Ok(_) => {
            return Ok(format!(
                "Color set to RGB({}, {}, {}) via feature report",
                r, g, b
            ));
        }
        Err(e) => {
            return Err(format!("Failed to set color: {}", e));
        }
    }
}

/// Set RGB color with custom report format (for debugging/testing different protocols)
#[tauri::command]
fn set_color_raw(state: State<HidState>, data: Vec<u8>) -> Result<String, String> {
    let device_lock = state
        .device
        .lock()
        .map_err(|e| format!("Failed to lock device state: {}", e))?;

    let device = device_lock
        .as_ref()
        .ok_or_else(|| "No device connected".to_string())?;

    match device.write(&data) {
        Ok(bytes_written) => Ok(format!("Sent {} bytes: {:?}", bytes_written, data)),
        Err(e) => Err(format!("Failed to send data: {}", e)),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(HidState {
            device: Mutex::new(None),
            connected_info: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            list_hid_devices,
            connect_device,
            disconnect_device,
            get_connection_status,
            set_color,
            set_color_raw,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
