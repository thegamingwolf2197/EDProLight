# Changes

## [2.0.1] - (Patch)
### Fixed
- **Credits:** MFD now updates instantly for *all credit-affecting events*, including:
  - Market (buy/sell)
  - Repairs, refuel, ammo, drones, SRVs
  - Mission rewards, bounties, bonds, community goal rewards, vouchers, exploration data
  - Shipyard and outfitting (buy/sell ships/modules)
  - Odyssey gear buy/sell/upgrade
  - Fines, rebuys, crew payments, taxi fees
  - Carrier bank transfers
- **UI behaviour:** The application window no longer forces itself on top of other programs or minimizes them when launched. It now runs quietly in the background until you bring it forward.
- MFD page switching after splash now happens reliably and immediately.
- Log panel is trimmed to show only relevant journal/service events (full debug still goes to console).

### Changed
- Internals refactored to a **two-phase journal scan**:  
  Find the latest credits snapshot, then apply all deltas after that line for accurate balances.
- Improved heuristics for ambiguous events using generic `Price` / `Amount` fields.

### Notes
- Fleet Carrier **weekly upkeep and architect costs** remain separate from CMDR wallet; only explicit **CarrierBankTransfer** events affect the CMDR balance.
- MFD text continues to auto-clip at 16 characters per line.


## [2.0.0] — 2025-10-09  

### 🚀 Major Release  
This is a major milestone release that brings **MFD support, code refactors, and stability fixes** together into a new baseline for EDProLight.  

### ✨ New Features  
- **Multi-Function Display (MFD) Support (X52 Pro):**  
  - Full text output support for the X52 Pro’s built-in display.  
  - Supports all three lines, clipped to 16 characters each.  
  - New helper methods:  
    - `set_mfd_line(line, text)` – update a single line.  
    - `set_mfd_lines(l1, l2, l3)` – update all three lines at once.  
  - **Launch splash message** on startup:  
    ```
    EDProLight
    Hello, CMDR
    o7
    ```  

- **Auto-detection of game journals (experimental):**  
  - Attempts to locate Elite Dangerous *Journal* and *Status* files in common directories on Windows.  
  - Falls back to `edxlc.toml` overrides if not found.  

- **Sample Config Included:**  
  - Bundled `edxlc.sample.toml` ships with releases.  
  - First run will auto-generate `edxlc.toml` if missing.  

### 🔧 Improvements  
- Refactored `direct_output.rs` with safer UTF-16 handling and clearer page management.  
- Fixed potential dangling string bug when adding DirectOutput pages.  
- Updated branding from **EDXLC → EDProLight** across MFD and DirectOutput registration.  
- Cleaner startup logging:  
  - Now shows config file path in use.  
  - Prints active mode summary earlier in initialization.  
- Function signatures tightened to use references (`&Status`) where needed for consistency and correctness.  
- Improved error messages when journal/status files aren’t found (with hints on how to enable Elite Dangerous journals).  

### 🛠️ Developer Notes  
- Consolidated `events` module imports to avoid duplication (`error[E0255]`).  
- Bracing errors in `x52pro/device.rs` corrected, preventing build failures.  
- Release artifact layout improved for distribution:  
  - `EDProLight.exe`  
  - `edxlc.sample.toml`  
  - `LICENSE`, `README.md`, `changes.md`  

### ⚠️ Notes  
- MFD support is currently **X52 Pro only**. Other Saitek/Logitech devices may behave differently.  
- Text longer than **16 characters per line** will be automatically clipped.  
- Journal auto-detection is best effort — manual paths in `edxlc.toml` may still be required.  

### Known Issues  
- LED animations may briefly stutter if multiple journal events fire rapidly (cosmetic only).  
- Auto-detect feature does not yet handle non-standard library paths on non-Windows platforms.  


## [1.14.1] 

### ✨ New Features  
- **MFD Text Output (X52 Pro):**  
  - Added support for writing text to the X52 Pro’s built-in Multi-Function Display.  
  - Supports all three lines of the display, automatically clipped to 16 characters per line.  
  - New helper methods:  
    - `set_mfd_line(line, text)` – set a single line.  
    - `set_mfd_lines(l1, l2, l3)` – set all three lines at once.  

- **Launch Splash Message:**  
  - On startup, the MFD now displays:  
    ```
    EDProLight
    Hello, CMDR
    o7
    ```

### 🔧 Improvements  
- Fixed potential dangling string bug when adding a DirectOutput page.  
- Refactored `direct_output.rs` for cleaner and safer UTF-16 handling.  
- Updated branding from **EDXLC → EDProLight** for MFD and DirectOutput page registration.  

### ⚠️ Notes  
- MFD support is currently **X52 Pro only**. Other Saitek/Logitech devices may behave differently.  
- Text longer than **16 characters per line** will be automatically clipped.  


## Version 1.14.0 (EDProLight – 2025)
- Project renamed to **EDProLight** (fork of EDXLC, now maintained by Dark Raven Entertainment).
- Added **graphical user interface (GUI)** using egui/eframe – replaces console window.
- Integrated **status log into UI** (showing Control, Journal, Lights, and DirectOutput states).
- Added **DirectOutput service controls** (Start/Stop from the UI).
- Journal logging simplified to show:
  - Landed / Takeoff
  - Frame Shift initiated / complete
  - Location updates
- Improved configuration handling – still uses `edxlc.toml` filename for compatibility.
- Updated `README.md` and `LICENSE` to reflect new project ownership and features.

## Version 1.13

- Add option to configuration file to specify location of bindings file

## Version 1.12

- Automatically detect location of driver files

## Version 1.11

- Do not show FSD as active when in supercruise

## Version 1.10

- Supports active state for night vision control
- Supports alternative (optional) configuration when night vision on
- Supports all combinations of two colours for flashing light modes in
  configuration
- Change default active light mode to `amber-flash` to make this state more
  noticeable
- Supports specifying the configuration file as a command line argument
- Make alternative hardpoints deployed configuration optional in the
  configuration file; falls back to default configuration from the file if
  missing

## Version 1.9

- Supports controls bound to the POV2 hat and throttle
- Shows alert on throttle control when speeding
- Sets all lights to the inactive state even if the are not mapped to recognised
  controls; this is noticable for example when hardpoints are deployed using the
  default configuration
- Keep boolean lights on when inactive by default as this gives a better
  experience with both the Fire button and the throttle
- Prevent hardpoints deployed being the global state when in supercruise; this
  could be triggered previously by using the FSS

## Version 1.8

- Supports alternative configuration when hardpoints are deployed
- **Important**: Old configuration files are now invalid; see README for
  details on the new format; you can delete or rename your old file and let
  the app create a new, valid file
- Shows blocked state for FSD and boost when landing gear deployed
- Correctly shows alert state for FSD when the FSD is charging and the ship is
  both in supercruise and overheating (already worked properly in normal flight)

## Version 1.7

- Supports `off` mode for red/amber/green lights in configuration
- Supports the Fire button and its boolean light
- Supports both boolean and red/amber/green light modes in configuration -
  **Important**: Old configuration files are now invalid; see README for
  details on the new format; you can delete or rename your old file and let
  the app create a new, valid file
- Shows active state for hardpoints when deployed and inactive state when not
  deployed
- Shows active state for FSD when in supercruise
- Shows blocked state for FSD when hardpoints are deployed (unless in
  supercruise)

## Version 1.6

- Reads control bindings from Odyssey `Custom.4.0.binds` file
- Reads configuration from `edxlc.toml` file in the current working directory
- Writes default `edxlc.toml` configuration file if missing
- Shows alert state for landing gear if not deployed while docking

## Version 1.5

- Shows active state (yellow) on silent running buttons
- Shows alert state (red/yellow flashing) on FSD and silent running buttons if
  that control is active but ship is also overheating
- Shows correct states immediately, i.e. do not wait for first significant state
  change before updating.
- Shows correct states consitently on buttons where one LED represents multiple
  bound controls, e.g. on T1 and T2

## Version 1.4

- App icon!
- Shows alert state (red/yellow flashing) on heat sink button when overheating
- Silences most output but this can be re-enabled by setting the `RUST_LOG`
  environment variable to `edxlc=debug` prior to execution

## Version 1.3

- Shows active state (yellow) on all hyperspace and supercruise related buttons
  when FSD is charging
- Shows blocked state (red) on all hyperspace and supercruise related buttons
  when mass-locked or during FSD cooldown
- Correctly displays an active state (yellow) where one LED represents multiple
  bound controls, e.g. on T1 and T2

## Version 1.2

- Reads button bindings from file `Custom.3.0.binds` so that landing gear,
  cargo scoop, and external light states are displayed on the correct, user
  configured buttons
- Adds Clutch, Fire A, Fire B, Fire D, Fire E, T1, T3 and T5 to the supported
  buttons

## Version 1.1

- Sets T3/T4 button yellow when ship cargo scoop lowered
- Sets T5/T6 button yellow when ship external lights on
- Displays version number on startup
- Exits immediately on Ctrl+C

## Version 1.0

- Sets T1/2 button yellow when ship landing gear deployed
