use edxlc::config::Config;
use eframe::egui; // egui via eframe
use image::GenericImageView;
use log::{debug, info, Level, LevelFilter, Log, Metadata, Record};
use once_cell::sync::Lazy;
use std::{
    collections::VecDeque,
    env,
    process::Command,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

const CONFIG_FILENAME: &str = "edxlc.toml";
const VERSION: &str = env!("CARGO_PKG_VERSION");

// ---------------- Logger that also feeds the GUI ----------------

static GUI_LOG: Lazy<Arc<Mutex<VecDeque<String>>>> =
    Lazy::new(|| Arc::new(Mutex::new(VecDeque::with_capacity(300))));

// Only show these targets (plus any ERROR) in the GUI
const UI_ALLOWED_TARGETS: &[&str] = &["journal", "directoutput", "app"];

fn should_show_in_ui(record: &Record) -> bool {
    if record.level() == Level::Error {
        return true;
    }
    UI_ALLOWED_TARGETS.iter().any(|t| *t == record.target())
}

struct GuiLogger;

impl Log for GuiLogger {
    fn enabled(&self, _: &Metadata) -> bool { true }
    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) { return; }

        // Console: print everything (easy debugging)
        println!("[{:>5}] {}: {}", record.level(), record.target(), record.args());

        // GUI: only the curated subset
        if should_show_in_ui(record) {
            let line = format!(
                "[{:>5}] {}: {}",
                record.level(), record.target(), record.args()
            );
            if let Ok(mut buf) = GUI_LOG.lock() {
                if buf.len() > 260 { for _ in 0..60 { buf.pop_front(); } } // trim in chunks
                buf.push_back(line);
            }
        }
    }
    fn flush(&self) {}
}

fn init_logger() {
    let _ = log::set_boxed_logger(Box::new(GuiLogger));
    log::set_max_level(LevelFilter::Debug);
    info!(target: "app", "EDProLight {} starting…", VERSION);
}

// -------------- SaiDOutput service helpers (via sc.exe) --------------

#[derive(Clone, Copy, PartialEq)]
enum ServiceState { Running, Stopped, Unknown }

fn query_service_state() -> ServiceState {
    let out = Command::new("sc").args(["query", "SaiDOutput"]).output().ok();
    if let Some(out) = out {
        let s = String::from_utf8_lossy(&out.stdout).to_lowercase();
        if s.contains("running") { return ServiceState::Running; }
        if s.contains("stopped") { return ServiceState::Stopped; }
    }
    ServiceState::Unknown
}

fn start_service() {
    let _ = Command::new("sc").args(["start", "SaiDOutput"]).status();
    info!(target: "directoutput", "Service: Start requested");
}
fn stop_service() {
    let _ = Command::new("sc").args(["stop", "SaiDOutput"]).status();
    info!(target: "directoutput", "Service: Stop requested");
}

// ------------------------------- GUI -------------------------------

struct App {
    last_query: Instant,
    service_state: ServiceState,
    autoscroll: bool,
}

impl App {
    fn new() -> Self {
        Self {
            last_query: Instant::now() - Duration::from_secs(10),
            service_state: ServiceState::Unknown,
            autoscroll: true,
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &eframe::egui::Context, _frame: &mut eframe::Frame) {
        use eframe::egui::{
            Align, Button, Color32, FontId, Layout, RichText, ScrollArea, TextStyle, TopBottomPanel,
        };

        // Dark theme + clear fonts
        if !ctx.style().visuals.dark_mode {
            ctx.set_visuals(egui::Visuals::dark());
        }
        ctx.set_pixels_per_point(1.10);
        let mut style = (*ctx.style()).clone();
        style.text_styles.insert(TextStyle::Heading, FontId::proportional(22.0));
        style.text_styles.insert(TextStyle::Body, FontId::proportional(15.0)); // modest size
        ctx.set_style(style);

        // Periodically refresh service status
        if self.last_query.elapsed() >= Duration::from_millis(700) {
            self.service_state = query_service_state();
            self.last_query = Instant::now();
        }

        // Header (with real links)
        TopBottomPanel::top("top").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.heading(RichText::new(format!("EDProLight {}", VERSION)).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(Button::new("Donate").min_size(egui::vec2(90.0, 28.0))).clicked() {
                        let _ = open::that("https://www.paypal.me/norseguardian");
                    }
                    ui.add_space(8.0);
                    if ui.add(Button::new("Discord").min_size(egui::vec2(90.0, 28.0))).clicked() {
                        let _ = open::that("https://discord.gg/w54C4hzqc7");
                    }
                });
            });
            ui.add_space(6.0);
            ui.separator();
        });

        // Main (service state + compact log + open config)
        egui::CentralPanel::default().show(ctx, |ui| {
            // Service row
            ui.horizontal(|ui| {
                ui.label("DirectOutput Service:");
                let (label, color) = match self.service_state {
                    ServiceState::Running => ("Running", Color32::from_rgb(40, 200, 40)),
                    ServiceState::Stopped => ("Stopped", Color32::from_rgb(220, 60, 60)),
                    ServiceState::Unknown => ("Unknown", Color32::from_rgb(180, 180, 180)),
                };
                ui.colored_label(color, format!("● {}", label));
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);

            // Big Stop button (kept from your old UI)
            if ui
                .add(
                    Button::new(RichText::new("Stop").strong())
                        .min_size(egui::vec2(200.0, 42.0)),
                )
                .clicked()
            {
                stop_service();
                self.service_state = ServiceState::Unknown;
            }

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);

            // Log controls
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.checkbox(&mut self.autoscroll, "Auto-scroll log");
                });
            });

            ui.add_space(6.0);
            ScrollArea::vertical()
                .stick_to_bottom(self.autoscroll)
                .auto_shrink([false; 2])
                .show(ui, |ui| {
                    if let Ok(buf) = GUI_LOG.lock() {
                        for line in buf.iter() {
                            if line.contains("[INFO]") {
                                ui.colored_label(Color32::from_rgb(120, 200, 255), line);
                            } else if line.contains("[ERROR]") {
                                ui.colored_label(Color32::from_rgb(255, 120, 120), line);
                            } else if line.contains("[WARN]") {
                                ui.colored_label(Color32::from_rgb(255, 200, 120), line);
                            } else {
                                ui.label(line);
                            }
                        }
                    } else {
                        ui.label("Log unavailable (mutex poisoned?)");
                    }
                });

            ui.add_space(10.0);

            if ui
                .add(Button::new("📁  Open Config Folder").min_size(egui::vec2(200.0, 32.0)))
                .clicked()
            {
                let _ = open::that(std::env::current_dir().unwrap_or_default());
            }
        });

        ctx.request_repaint_after(Duration::from_millis(33)); // ~30 FPS
    }
}

// ------------------------------ main ------------------------------

fn main() {
    init_logger();

    // Ensure config file exists / load config
    edxlc::config::write_default_file_if_missing(CONFIG_FILENAME);
    let config = Config::from_file(config_filename());
    debug!("{:?}", config);

    // Start device/journal runtime on a background thread
    let _handle = thread::spawn(move || {
        edxlc::run(config);
    });

    // Try to load a PNG icon (optional)
    let icon = load_icon(include_bytes!("../EDProLight.png")).ok();

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([900.0, 560.0])
        .with_title(format!("EDProLight {}", VERSION));
    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }

    let native_options = eframe::NativeOptions {
        vsync: true,
        hardware_acceleration: eframe::HardwareAcceleration::Preferred,
        renderer: eframe::Renderer::Wgpu, // default_fonts enabled in Cargo.toml
        viewport,
        ..Default::default()
    };

    let _ = eframe::run_native(
        &format!("EDProLight {}", VERSION),
        native_options,
        Box::new(|_cc| Box::new(App::new())),
    );
}

fn config_filename() -> String {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        let config_filename = String::from(CONFIG_FILENAME);
        debug!("Using default configuration filename: {}", config_filename);
        config_filename
    } else {
        let config_filename = &args[1];
        debug!("Using command line configuration filename: {}", config_filename);
        config_filename.clone()
    }
}

// Convert a PNG (bytes) into egui::IconData
fn load_icon(png_bytes: &[u8]) -> Result<egui::IconData, String> {
    let img = image::load_from_memory(png_bytes).map_err(|e| e.to_string())?;
    let (w, h) = img.dimensions();
    let rgba = img.into_rgba8().into_raw();
    Ok(egui::IconData { rgba, width: w, height: h })
}
