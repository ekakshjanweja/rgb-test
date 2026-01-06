import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

function App() {
  const [devices, setDevices] = useState([]);
  const [status, setStatus] = useState({ connected: false, device: null });
  const [color, setColor] = useState("#ff0000");
  const [message, setMessage] = useState("");
  const [loading, setLoading] = useState(false);

  // Check connection status on mount
  useEffect(() => {
    checkConnectionStatus();
  }, []);

  async function checkConnectionStatus() {
    try {
      const result = await invoke("get_connection_status");
      setStatus(result);
    } catch (error) {
      console.error("Failed to get connection status:", error);
    }
  }

  async function listDevices() {
    setLoading(true);
    setMessage("");
    try {
      const result = await invoke("list_hid_devices");
      setDevices(result);
      setMessage(`Found ${result.length} HID devices`);
    } catch (error) {
      setMessage(`Error: ${error}`);
    }
    setLoading(false);
  }

  async function connectDevice(vendorId, productId) {
    setLoading(true);
    setMessage("");
    try {
      const result = await invoke("connect_device", {
        vendorId: vendorId,
        productId: productId,
      });
      setStatus(result);
      setMessage(`Connected to device!`);
    } catch (error) {
      setMessage(`Connection failed: ${error}`);
    }
    setLoading(false);
  }

  async function disconnectDevice() {
    setLoading(true);
    try {
      const result = await invoke("disconnect_device");
      setStatus(result);
      setMessage("Disconnected");
    } catch (error) {
      setMessage(`Disconnect failed: ${error}`);
    }
    setLoading(false);
  }

  async function sendColor(hexColor) {
    if (!status.connected) {
      setMessage("Please connect to a device first");
      return;
    }

    // Convert hex to RGB
    const r = parseInt(hexColor.slice(1, 3), 16);
    const g = parseInt(hexColor.slice(3, 5), 16);
    const b = parseInt(hexColor.slice(5, 7), 16);

    try {
      const result = await invoke("set_color", { r, g, b });
      setMessage(result);
    } catch (error) {
      setMessage(`Failed to set color: ${error}`);
    }
  }

  function handleColorChange(e) {
    const newColor = e.target.value;
    setColor(newColor);
    sendColor(newColor);
  }

  // Format VID/PID as hex
  function formatId(id) {
    return "0x" + id.toString(16).padStart(4, "0").toUpperCase();
  }

  return (
    <main className="container">
      <h1>RGB HID Controller</h1>

      {/* Connection Status */}
      <div className="status-bar">
        <span className={`status-indicator ${status.connected ? "connected" : "disconnected"}`}>
          {status.connected ? "Connected" : "Disconnected"}
        </span>
        {status.device && (
          <span className="device-name">
            {status.device.product || "Unknown Device"} ({formatId(status.device.vendor_id)}:{formatId(status.device.product_id)})
          </span>
        )}
      </div>

      {/* Message Display */}
      {message && <div className="message">{message}</div>}

      {/* Color Picker - Main Control */}
      <div className="color-section">
        <h2>Color Control</h2>
        <div className="color-picker-wrapper">
          <input
            type="color"
            value={color}
            onChange={handleColorChange}
            className="color-picker"
            disabled={!status.connected}
          />
          <span className="color-value">{color.toUpperCase()}</span>
        </div>
        <div 
          className="color-preview" 
          style={{ backgroundColor: color }}
        />
      </div>

      {/* Device Controls */}
      <div className="controls-section">
        {status.connected ? (
          <button onClick={disconnectDevice} disabled={loading} className="btn disconnect">
            Disconnect
          </button>
        ) : (
          <button onClick={listDevices} disabled={loading} className="btn scan">
            {loading ? "Scanning..." : "Scan for Devices"}
          </button>
        )}
      </div>

      {/* Device List */}
      {!status.connected && devices.length > 0 && (
        <div className="devices-section">
          <h2>Available Devices ({devices.length})</h2>
          <div className="device-list">
            {devices.map((device, index) => (
              <div key={index} className="device-item">
                <div className="device-info">
                  <span className="device-product">
                    {device.product || "Unknown Device"}
                  </span>
                  <span className="device-manufacturer">
                    {device.manufacturer || "Unknown Manufacturer"}
                  </span>
                  <span className="device-ids">
                    VID: {formatId(device.vendor_id)} | PID: {formatId(device.product_id)}
                  </span>
                  <span className="device-usage">
                    Usage Page: {formatId(device.usage_page)} | Usage: {formatId(device.usage)}
                  </span>
                </div>
                <button
                  onClick={() => connectDevice(device.vendor_id, device.product_id)}
                  disabled={loading}
                  className="btn connect"
                >
                  Connect
                </button>
              </div>
            ))}
          </div>
        </div>
      )}
    </main>
  );
}

export default App;
