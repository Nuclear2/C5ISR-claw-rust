use anyhow::Result;
use serde_json::Value;
use std::path::Path;

use crate::simulation::battlefield::Battlefield;
use crate::simulation::generators::IntelGenerator;

pub fn default_scenario() -> Value {
    serde_json::json!({
        "name": "Coastal Defense Suppression",
        "description": "Suppress enemy coastal defense network to enable amphibious landing",
        "area": {"center": [34.5, 128.2], "radius_km": 50},
        "mission_objectives": [
            "Destroy all SAM sites in the AO",
            "Neutralize coastal radar network",
            "Achieve air superiority"
        ],
        "enemy_forces": [
            {"type": "SAM_SITE", "count": 3, "mobility": "STATIC"},
            {"type": "RADAR", "count": 4, "mobility": "STATIC"},
            {"type": "ARMOR", "count": 2, "mobility": "MOBILE"},
            {"type": "C2_NODE", "count": 2, "mobility": "STATIC"},
            {"type": "NAVAL_VESSEL", "count": 2, "mobility": "MOBILE"}
        ],
        "friendly_forces": [
            {"type": "AIRCRAFT", "name": "Strike Package Alpha", "munitions": ["JDAM", "HARM"], "range_km": 300},
            {"type": "AIRCRAFT", "name": "Strike Package Bravo", "munitions": ["JDAM", "GBU-39"], "range_km": 250},
            {"type": "MISSILE", "name": "Tomahawk Battery", "munitions": ["Tomahawk"], "range_km": 1600}
        ],
        "max_cycles": 10
    })
}

pub fn load_scenario(path: Option<&str>) -> Result<Value> {
    match path {
        None => Ok(default_scenario()),
        Some(p) => {
            let path = Path::new(p);
            if !path.exists() {
                anyhow::bail!("Scenario file not found: {}", p);
            }
            let content = std::fs::read_to_string(path)?;
            let scenario: Value = serde_json::from_str(&content)?;
            Ok(scenario)
        }
    }
}

pub fn create_simulation(scenario: &Value, seed: u64) -> (Battlefield, IntelGenerator) {
    let mut bf = Battlefield::new(seed);
    bf.setup_from_scenario(scenario);
    let gen = IntelGenerator::new(seed);
    (bf, gen)
}
