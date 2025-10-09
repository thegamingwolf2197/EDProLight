# EDProLight

**Elite Dangerous X52 Pro Light & MFD Control**

EDProLight is a revived and expanded fork of the original [EDXLC](https://github.com/andrewdsmith/edxlc) project.  
It provides **real-time button lighting and MFD output** for the Saitek/Logitech **X52 Professional** joystick while playing *Elite Dangerous*.

---

## ✨ Features (v2.0.1)

- **X52 Pro Lights**  
  Button LEDs reflect the live state of your ship:
  - Landing gear, cargo scoop, lights, FSD, silent running, night vision, etc.
  - Configurable colors for *inactive, active, blocked, alert*.
- **MFD Output**  
  - Splash screen on launch (`EDProLight / Hello, CMDR / o7`).  
  - Live page with:
    - Cargo: current / capacity  
    - Credits: instant balance updates (market, missions, repairs, bounties, exploration, carrier transfers, etc.)  
    - Shields: UP / DOWN
- **DirectOutput Service Integration**  
  Talks directly to Logitech’s SaiDOutput service for reliable light & MFD control.
- **Windows UI**  
  - Small control panel to start/stop the SaiDOutput service.  
  - Compact log window (only relevant events).  
  - Links for [Discord](https://discord.gg/w54C4hzqc7) and [Donate](https://www.paypal.me/norseguardian).  
  - **No more focus stealing** – the UI no longer minimizes or pops over other apps.

---

## 🚀 Installation

1. Install Logitech/Saitek **DirectOutput** (SaiDOutput) service with your X52 Pro drivers.
2. [Download the latest release](https://github.com/thegamingwolf2197/EDProLight/releases).
3. Unzip and run `EDProLight.exe`.

The app will create a default config file (`edxlc.toml`).  
Edit this to change bindings, colors, or modes.  
Delete it to reset to defaults.

---

## ⚙️ Configuration

Example (`edxlc.toml`):

```toml
[default]
inactive = ["off", "green"]
active   = ["on", "amber"]
blocked  = ["off", "red"]
alert    = ["flash", "amber-flash"]

[hardpoints-deployed]
inactive = ["off", "red"]
active   = ["on", "amber"]
blocked  = ["off", "off"]
alert    = ["flash", "amber-flash"]

[night-vision]
inactive = ["off", "off"]
active   = ["on", "green"]
blocked  = ["off", "off"]
alert    = ["flash", "green-flash"]

[files]
bindings = 'C:\\Users\\<You>\\AppData\\Local\\Frontier Developments\\Elite Dangerous\\Options\\Bindings\\Custom.4.2.binds'
⚠️ Use single quotes around Windows paths.

📌 Notes
MFD text auto-clips at 16 characters per line (hardware limit).

Fleet Carrier weekly upkeep and architect fees affect the carrier reserve, not CMDR wallet. Only CarrierBankTransfer events change the Credits balance.

Exit with Ctrl+C in console or close the window.

📄 License
GPLv3 (same as original EDXLC).

Dark Raven Entertainment — maintained fork of EDXLC
