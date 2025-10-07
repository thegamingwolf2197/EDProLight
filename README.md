Elite Dangerous X52 Pro Light Control – EDProLight

EDProLight is a revived and updated version of the original EDXLC project.
It is a companion app for Elite Dangerous that controls the button lights on your Saitek X52 Pro joystick so they reflect the current state of your ship in-game.

At present, EDProLight provides the same functionality as the original EDXLC, but this fork will be maintained and expanded over time with new features and improvements.

👉 Download the latest release ZIP, unzip, and run EDProLight.exe.
The app runs in a console window. Exit with Ctrl+C or by closing the window.

Configuration

On first run the app creates a configuration file called edprolight.toml.
Edit this file to change how the app behaves. Restart the app after making changes.
To reset to defaults, simply delete the file.

Detected Ship States
Landing gear deployed
Cargo scoop open
External lights activated
Frame shift drive (FSD) charging
Silent running activated
Hardpoints deployed
Night vision activated

Where a game control is bound to a joystick button, the corresponding X52 Pro button light will show:
Inactive → Green (off)
Active → Amber (on)
Blocked → Red (off)
Alert → Flashing amber

Example: FSD charging while mass-locked = Blocked.
Example: Heat sinks while overheating = Alert.

When hardpoints are deployed or night vision is active, EDProLight switches to an alternative light configuration.

Default Light Configurations (edprolight.toml)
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


These extra sections (hardpoints-deployed, night-vision) are optional. If not present, defaults are used.

Supported Modes

For boolean lights:
off
on
flash

For RGB lights:
off
red
amber
green
red-flash
amber-flash
green-flash

plus combined flashing variants (red-amber-flash, amber-green-flash, etc.)

Bindings

By default EDProLight looks for the Odyssey Custom.4.2.binds file.
To use a different bindings file (e.g. Horizons Custom.3.0.binds), update your config:

[files]
bindings = 'C:\Users\<You>\AppData\Local\Frontier Developments\Elite Dangerous\Options\Bindings\Custom.3.0.binds'


⚠️ Important: use single quotes around the path.
