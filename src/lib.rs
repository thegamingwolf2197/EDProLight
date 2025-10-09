pub mod config;
mod events;
mod game;
mod x52pro;

use config::Config;
use events::Event;
use game::{file, Attribute, Control, Controls, Ship};
use hotwatch::Hotwatch;
use log::{debug, info, warn};
use serde_json::Value;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};
use x52pro::{Device, StatusLevelToModeMapper};

const ANIMATION_TICK_MILLISECONDS: u64 = x52pro::ALERT_FLASH_MILLISECONDS as u64;
const SPLASH_SECONDS: u64 = 10;

pub fn run(config: Config) {
    let mut x52pro = Device::new();

    // Splash screen
    x52pro.set_mfd_lines("EDProLight", "Hello, CMDR", "o7");
    let splash_deadline = Instant::now() + Duration::from_secs(SPLASH_SECONDS);
    let mut splash_cleared_once = false;

    // Controls + status path
    let bindings_file_path = config.bindings_file_path();
    let controls = Controls::from_file(&bindings_file_path);
    let status_file_path = game::file::status_file_path();

    debug!("Bindings: {:?}", bindings_file_path);
    debug!("Status path: {:?}", status_file_path);

    // Runtime state for the single live MFD page
    let mut ship = Ship::new();
    let mut shields_up = false;
    let mut cargo_now: u32 = 0;
    let mut cargo_cap: u32 = 0;
    let mut credits: u64 = 0;

    // Channels / file watchers
    let (tx, rx) = mpsc::channel::<Event>();
    let mut hotwatch =
        Hotwatch::new_with_custom_delay(Duration::from_millis(120)).expect("watcher init failed");

    // Track which journal file we’re actively watching
    let mut watched_journal: Option<PathBuf> = None;

    // Seed with current status, if present
    if let Some(initial_status) = file::Status::from_file(&status_file_path) {
        let _ = tx.send(Event::StatusUpdate(initial_status));
    }

    // Watch the journals dir for rotations (emit NewJournalFile)
    game::file::journal::watch_dir(game::file::journal_dir_path(), &mut hotwatch, &tx);

    // Watch the live status.json (emit StatusUpdate)
    {
        let txs = tx.clone();
        let status_path = status_file_path.clone();
        hotwatch
            .watch(status_path, move |event: hotwatch::Event| {
                if let hotwatch::Event::Write(path) = event {
                    if let Some(status) = file::Status::from_file(&path) {
                        let _ = txs.send(Event::StatusUpdate(status));
                    }
                }
            })
            .expect("Failed to watch status file");
    }

    // On startup: hook the current journal file if present
    if let Some(jp) = game::file::latest_journal_file_path() {
        watch_journal_file(&mut watched_journal, jp, &mut hotwatch, &tx);
    } else {
        debug!("No latest journal file found at startup");
    }

    // Ctrl+C
    {
        let txc = tx.clone();
        ctrlc::set_handler(move || {
            let _ = txc.send(Event::Exit);
        })
        .expect("ctrlc");
    }

    // Animation ticker
    {
        let txa = tx.clone();
        thread::spawn(move || loop {
            thread::sleep(Duration::from_millis(ANIMATION_TICK_MILLISECONDS));
            let _ = txa.send(Event::AnimationTick);
        });
    }

    info!(target: "app", "Press Ctrl+C to exit");

    for event in rx {
        match event {
            Event::Exit => break,

            Event::AnimationTick => {
                x52pro.update_animated_lights();

                // Ensure splash clears even if nothing else happens
                if !splash_cleared_once && Instant::now() >= splash_deadline {
                    push_mfd(&x52pro, true, cargo_now, cargo_cap, credits, shields_up);
                    splash_cleared_once = true;
                }
            }

            Event::NewJournalFile(path) => {
                // Rotate to new journal file
                watch_journal_file(&mut watched_journal, path, &mut hotwatch, &tx);
            }

            Event::JournalWrite => {
                // Recompute cargo/credits from the current journal file and push immediately
                if let Some(journal_path) = watched_journal.as_ref() {
                    if let Some(j) = scan_latest_journal(journal_path) {
                        if let Some(v) = j.cargo_now { cargo_now = v; }
                        if let Some(v) = j.cargo_cap { cargo_cap = v; }
                        if let Some(v) = j.credits   { credits   = v; }
                    }
                }
                let splash_over = Instant::now() >= splash_deadline;
                push_mfd(&x52pro, splash_over, cargo_now, cargo_cap, credits, shields_up);
                if splash_over {
                    splash_cleared_once = true;
                }
            }

            Event::StatusUpdate(status) => {
                // Shields + LEDs from status.json (fast)
                shields_up = (status.flags & (1 << 3)) != 0;

                if ship.update_status(status) {
                    set_x52pro_inputs_from_ship_statuses(
                        &mut x52pro,
                        &controls,
                        ship.statuses(),
                        &config.status_level_to_mode_mapper(ship.global_status()),
                    );
                }

                // Also push the page (keeps it fresh if splash has ended)
                let splash_over = Instant::now() >= splash_deadline;
                push_mfd(&x52pro, splash_over, cargo_now, cargo_cap, credits, shields_up);
                if splash_over {
                    splash_cleared_once = true;
                }
            }
        }
    }

    info!("Exiting");
}

/// Helper: (re)watch the active journal file and emit a first refresh.
fn watch_journal_file(
    watched_journal: &mut Option<PathBuf>,
    path: PathBuf,
    hotwatch: &mut Hotwatch,
    tx: &mpsc::Sender<Event>,
) {
    // Unwatch previous file (ignore error if unwatch not supported/registered)
    if let Some(old) = watched_journal.take() {
        let _ = hotwatch.unwatch(old);
    }

    // Watch the new active journal file
    let txj = tx.clone();
    let pclone = path.clone();
    if let Err(e) = hotwatch.watch(pclone, move |event: hotwatch::Event| {
        if let hotwatch::Event::Write(_p) = event {
            let _ = txj.send(Event::JournalWrite);
        }
    }) {
        warn!("Failed to watch journal file {:?}: {}", &path, e);
    } else {
        info!(target: "journal", "Watching journal: {}", path.display());
        *watched_journal = Some(path);
        // Trigger an immediate refresh so the MFD shows live data right away
        let _ = tx.send(Event::JournalWrite);
    }
}

/// Show the live page if splash is finished.
fn push_mfd(
    dev: &Device,
    splash_over: bool,
    cargo_now: u32,
    cargo_cap: u32,
    credits: u64,
    shields_up: bool,
) {
    if !splash_over {
        return;
    }
    let l0 = format!("Cargo: {}/{}", cargo_now, cargo_cap);
    let l1 = format!("Credits: {}", short_credits(credits));
    let l2 = format!("Shields: {}", if shields_up { "UP" } else { "DOWN" });
    dev.set_mfd_lines(&l0, &l1, &l2);
}

/// Convert 12345678 -> "12.3M"
fn short_credits(n: u64) -> String {
    const K: f64 = 1_000.0;
    const M: f64 = 1_000_000.0;
    const B: f64 = 1_000_000_000.0;
    const T: f64 = 1_000_000_000_000.0;

    let f = n as f64;
    if f >= T {
        format!("{:.1}T", f / T)
    } else if f >= B {
        format!("{:.1}B", f / B)
    } else if f >= M {
        format!("{:.1}M", f / M)
    } else if f >= K {
        format!("{:.1}K", f / K)
    } else {
        format!("{}", n)
    }
}

/// Data we pull from the live journal file by scanning JSON lines dynamically.
struct JournalSnapshot {
    cargo_now: Option<u32>,
    cargo_cap: Option<u32>,
    credits: Option<u64>,
}

/// Scan the latest journal for:
///   • newest cargo_now / cargo_cap
///   • the latest CMDR credits snapshot (from LoadGame.Credits)
///   • sum of deltas AFTER that snapshot for many credit-touching events
///
/// NOTE: We intentionally base CMDR credits on LoadGame.Credits (personal wallet).
/// Carrier weekly upkeep & architect payments affect the Carrier reserve, not CMDR credits.
/// Those are visible via transfers (CarrierBankTransfer), which we do include.
fn scan_latest_journal(path: &Path) -> Option<JournalSnapshot> {
    let file = File::open(path).ok()?;
    let reader = BufReader::new(file);
    let lines: Vec<String> = reader.lines().filter_map(Result::ok).collect();

    if lines.is_empty() {
        return Some(JournalSnapshot { cargo_now: None, cargo_cap: None, credits: None });
    }

    let mut cargo_now: Option<u32> = None;
    let mut cargo_cap: Option<u32> = None;

    // Pass 1: newest cargo & cap; find latest CMDR snapshot (LoadGame.Credits)
    let mut snapshot_idx: Option<usize> = None;
    let mut snapshot_val: Option<i64> = None;

    for (i, line) in lines.iter().enumerate() {
        let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
        let Some(evt) = v.get("event").and_then(|e| e.as_str()) else { continue };

        match evt {
            "Cargo" => {
                if let Some(inv) = v.get("Inventory").and_then(|i| i.as_array()) {
                    let mut sum = 0u32;
                    for it in inv {
                        if let Some(c) = it.get("Count").and_then(|c| c.as_i64()) {
                            if c > 0 { sum = sum.saturating_add(c as u32); }
                        }
                    }
                    cargo_now = Some(sum);
                }
            }
            "Loadout" => {
                if let Some(cap) = v.get("CargoCapacity").and_then(|c| c.as_i64()) {
                    if cap >= 0 { cargo_cap = Some(cap as u32); }
                }
            }

            // Latest personal credits snapshot
            "LoadGame" => {
                if let Some(cr) = v.get("Credits").and_then(|c| c.as_i64()) {
                    snapshot_idx = Some(i);
                    snapshot_val = Some(cr.max(0));
                }
            }

            _ => {}
        }
    }

    // No personal snapshot found → can’t compute reliable credits; return cargo only
    let Some(snap_i) = snapshot_idx else {
        return Some(JournalSnapshot { cargo_now, cargo_cap, credits: None });
    };
    let snap_val = snapshot_val.unwrap_or(0);

    // Pass 2: deltas AFTER the snapshot
    let mut delta_after_snapshot: i64 = 0;

    for line in &lines[(snap_i + 1)..] {
        let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
        let Some(evt) = v.get("event").and_then(|e| e.as_str()) else { continue };

        // Try precise known mappings first
        if let Some(delta) = precise_delta(evt, &v) {
            delta_after_snapshot += delta;
            continue;
        }

        // Heuristics for many Odyssey/service events:
        if let Some(delta) = heuristic_delta(evt, &v) {
            delta_after_snapshot += delta;
        }
    }

    let credits = Some(snap_val.saturating_add(delta_after_snapshot).max(0) as u64);
    Some(JournalSnapshot { cargo_now, cargo_cap, credits })
}

/// Exact, event-specific credit math.
fn precise_delta(evt: &str, v: &Value) -> Option<i64> {
    match evt {
        // Market
        "MarketBuy"  => v.get("TotalCost").and_then(|c| c.as_i64()).map(|n| -n.max(0)),
        "MarketSell" => v.get("TotalSale").and_then(|c| c.as_i64()).map(|n|  n.max(0)),

        // Repairs/Refuel/Restock
        "RefuelAll" | "RefuelPartial" | "Repair" | "RepairAll" | "BuyAmmo" | "RestockVehicle" =>
            v.get("Cost").and_then(|c| c.as_i64()).map(|n| -n.max(0)),
        "BuyDrones" =>
            v.get("TotalCost").and_then(|c| c.as_i64()).map(|n| -n.max(0)),

        // Missions / Combat / CG / Vouchers / Exploration
        "MissionCompleted"            => v.get("Reward").and_then(|c| c.as_i64()).map(|n|  n.max(0)),
        "Bounty"                      => v.get("Reward").and_then(|c| c.as_i64()).map(|n|  n.max(0)),
        "FactionKillBond" | "CapShipBond" =>
            v.get("Reward").and_then(|c| c.as_i64()).map(|n|  n.max(0)),
        "CommunityGoalReward"         => v.get("Reward").and_then(|c| c.as_i64()).map(|n|  n.max(0)),
        "RedeemVoucher"               => v.get("Amount").and_then(|c| c.as_i64()).map(|n|  n.max(0)),
        "SellExplorationData" | "MultiSellExplorationData" =>
            v.get("TotalEarnings").and_then(|c| c.as_i64()).map(|n|  n.max(0)),

        // Ship / Module buy & sell
        "ShipyardBuy"  => v.get("ShipPrice").and_then(|c| c.as_i64()).map(|n| -n.max(0)),
        "ShipyardSell" => v.get("ShipPrice").and_then(|c| c.as_i64()).map(|n|  n.max(0)),
        "ModuleBuy"    => v.get("BuyPrice").and_then(|c| c.as_i64()).map(|n| -n.max(0)),
        "ModuleSell"   => v.get("SellPrice").and_then(|c| c.as_i64()).map(|n|  n.max(0)),

        // Odyssey gear
        "BuySuit" | "BuyWeapon" | "UpgradeWeapon" =>
            v.get("Price").and_then(|c| c.as_i64()).map(|n| -n.max(0)),
        "SellSuit" | "SellWeapon" =>
            v.get("Price").and_then(|c| c.as_i64()).map(|n|  n.max(0)),

        // Fines / penalties / crew / taxi / rebuy
        "PayFine" | "PayBounty" | "CrewMemberPaid" =>
            v.get("Amount").and_then(|c| c.as_i64()).map(|n| -n.max(0)),
        "Resurrect" =>
            v.get("Cost").and_then(|c| c.as_i64()).map(|n| -n.max(0)),
        "PayTaxi" =>
            v.get("Price").or_else(|| v.get("Cost")).and_then(|c| c.as_i64()).map(|n| -n.max(0)),

        // Carrier transfers (personal wallet)
        "CarrierBankTransfer" => {
            let mut d = 0i64;
            if let Some(dep) = v.get("Deposit").and_then(|c| c.as_i64()) { d -= dep.max(0); }
            if let Some(wd)  = v.get("Withdraw").and_then(|c| c.as_i64()) { d += wd.max(0); }
            Some(d)
        }

        _ => None,
    }
}

/// Broad heuristics for many other money events:
/// - If it looks like a *buy/pay* with Price/Cost → subtract
/// - If it looks like a *sell/redeem/reward/payout* with Amount/Reward/Earnings/Price → add
fn heuristic_delta(evt: &str, v: &Value) -> Option<i64> {
    let name = evt.to_ascii_lowercase();

    // Generic cost fields → expense
    for key in ["TotalCost", "Cost", "BuyPrice"] {
        if let Some(n) = v.get(key).and_then(|c| c.as_i64()) {
            return Some(-n.max(0));
        }
    }

    // Generic income fields for typical payouts
    for key in ["TotalSale", "SellPrice", "Reward", "TotalReward", "Amount", "TotalEarnings", "Payout", "PayOut", "Profit"] {
        if let Some(n) = v.get(key).and_then(|c| c.as_i64()) {
            // Heuristic guard: "Amount" is ambiguous → treat as income only for common income-y events
            if key == "Amount" && !(name.contains("redeem") || name.contains("reward") || name.contains("sell")) {
                continue;
            }
            return Some(n.max(0));
        }
    }

    // Ambiguous "Price": decide by verb in event name
    if let Some(n) = v.get("Price").and_then(|c| c.as_i64()) {
        if name.contains("buy") || name.contains("pay") || name.contains("taxi") {
            return Some(-n.max(0));
        }
        if name.contains("sell") || name.contains("redeem") || name.contains("reward") {
            return Some(n.max(0));
        }
    }

    // Ambiguous "ShipPrice": rely on verb in event name
    if let Some(n) = v.get("ShipPrice").and_then(|c| c.as_i64()) {
        if name.contains("buy") { return Some(-n.max(0)); }
        if name.contains("sell") { return Some( n.max(0)); }
    }

    None
}

fn set_x52pro_inputs_from_ship_statuses(
    x52pro: &mut Device,
    controls: &Controls,
    statuses: Vec<game::Status>,
    status_level_to_mode_mapper: &StatusLevelToModeMapper,
) {
    fn controls_for_status(status: &game::Status) -> Vec<Control> {
        match status.attribute {
            Attribute::Boost => vec![Control::Boost],
            Attribute::CargoScoop => vec![Control::CargoScoop],
            Attribute::ExternalLights => vec![Control::ExternalLights],
            Attribute::FrameShiftDrive => vec![
                Control::Hyperspace,
                Control::HyperSuperCombination,
                Control::Supercruise,
            ],
            Attribute::Hardpoints => vec![Control::Hardpoints],
            Attribute::HeatSink => vec![Control::HeatSink],
            Attribute::LandingGear => vec![Control::LandingGear],
            Attribute::NightVision => vec![Control::NightVision],
            Attribute::SilentRunning => vec![Control::SilentRunning],
            Attribute::Throttle => vec![Control::Throttle],
        }
    }

    let mut input_status_levels = Vec::new();

    for status in statuses {
        for control in controls_for_status(&status) {
            for input in controls.inputs_for_control(control) {
                debug!("Input={:?}, StatusLevel={:?}", input, status.level);
                input_status_levels.push((input, status.level.clone()));
            }
        }
    }

    x52pro.set_input_status_levels(input_status_levels, status_level_to_mode_mapper);
}
