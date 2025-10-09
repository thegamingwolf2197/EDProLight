use serde::Deserialize;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Clone, Default)]
pub struct FuelInfo {
    // Status.json: "Fuel": {"Main": <f64>, "Reservoir": <f64>}
    #[serde(rename = "Main", default)]
    pub fuel_main: Option<f64>,
    #[serde(rename = "Reservoir", default)]
    pub fuel_reservoir: Option<f64>,
}

#[derive(Debug, Deserialize, Clone, Default)]
pub struct Status {
    // We keep these for compatibility; lib.rs uses flags for shields bit.
    #[serde(default)]
    pub flags: u32,
    #[serde(default)]
    pub legal_state: Option<String>,

    // Vitals used for MFD
    #[serde(rename = "HullIntegrity", default)]
    pub hull_integrity: Option<f64>, // 0.0..1.0

    #[serde(rename = "Fuel", default)]
    pub fuel: Option<FuelInfo>, // FuelInfo with optional fields
}

impl Status {
    pub fn from_file(path: &PathBuf) -> Option<Self> {
        let s = fs::read_to_string(path).ok()?;
        serde_json::from_str::<Status>(&s).ok()
    }
}
