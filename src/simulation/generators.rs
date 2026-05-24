use rand::prelude::*;
use rand_chacha::ChaCha8Rng;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::simulation::battlefield::Battlefield;

pub struct IntelGenerator {
    pub rng: ChaCha8Rng,
}

impl IntelGenerator {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: ChaCha8Rng::seed_from_u64(seed.wrapping_add(1)),
        }
    }

    pub fn generate_sigint(&mut self, bf: &Battlefield, area: Option<(f64, f64)>) -> Vec<Value> {
        let mut reports = Vec::new();

        for unit in bf.units.values() {
            if unit.destroyed || !unit.emitting {
                continue;
            }
            if let Some(a) = area {
                if (unit.location.0 - a.0).abs() > 0.4 {
                    continue;
                }
            }
            if self.rng.gen::<f64>() < 0.75 {
                let confidence: f64 = self.rng.gen_range(0.5..0.95);
                let noise_lat: f64 = self.rng.sample(rand::distributions::Standard);
                let noise_lon: f64 = self.rng.sample(rand::distributions::Standard);
                let detected_type = if confidence > 0.7 {
                    unit.unit_type.to_string()
                } else {
                    "UNKNOWN".to_string()
                };
                let signal_types = ["radar_emission", "comms_intercept", "data_link"];
                let signal = signal_types[self.rng.gen_range(0..3)];

                reports.push(json!({
                    "id": format!("SIGINT-{}", &Uuid::new_v4().to_string()[..8]),
                    "intel_type": "SIGINT",
                    "source_unit": unit.id,
                    "detected_type": detected_type,
                    "location": [
                        ((unit.location.0 + noise_lat * 0.01) * 10000.0).round() / 10000.0,
                        ((unit.location.1 + noise_lon * 0.01) * 10000.0).round() / 10000.0,
                    ],
                    "confidence": (confidence * 100.0).round() / 100.0,
                    "signal_type": signal,
                    "description": format!("Detected {} emissions at approximate location", unit.unit_type),
                    "timestamp": bf.sim_time,
                }));
            }
        }

        // Occasional false positive
        if self.rng.gen::<f64>() < 0.15 {
            let types = ["RADAR", "SAM_SITE", "UNKNOWN"];
            reports.push(json!({
                "id": format!("SIGINT-{}", &Uuid::new_v4().to_string()[..8]),
                "intel_type": "SIGINT",
                "source_unit": "GHOST",
                "detected_type": types[self.rng.gen_range(0..3)],
                "location": [
                    ((bf.center.0 + self.rng.gen_range(-0.3..0.3)) * 10000.0).round() / 10000.0,
                    ((bf.center.1 + self.rng.gen_range(-0.3..0.3)) * 10000.0).round() / 10000.0,
                ],
                "confidence": ((self.rng.gen_range(0.2..0.5) as f64 * 100.0).round() / 100.0) as f64,
                "signal_type": "radar_emission",
                "description": "Weak intermittent signal - possible electronic decoy",
                "timestamp": bf.sim_time,
            }));
        }

        reports
    }

    pub fn generate_imint(&mut self, bf: &Battlefield, area: Option<(f64, f64)>) -> Vec<Value> {
        let mut reports = Vec::new();
        let cloud_cover = self.rng.gen_range(0.0..0.5);

        for unit in bf.units.values() {
            if unit.destroyed {
                if self.rng.gen::<f64>() < 0.8 {
                    let noise_lat: f64 = self.rng.sample(rand::distributions::Standard);
                    let noise_lon: f64 = self.rng.sample(rand::distributions::Standard);
                    reports.push(json!({
                        "id": format!("IMINT-{}", &Uuid::new_v4().to_string()[..8]),
                        "intel_type": "IMINT",
                        "source_unit": unit.id,
                        "detected_type": unit.unit_type.to_string(),
                        "location": [
                            ((unit.location.0 + noise_lat * 0.005) * 10000.0).round() / 10000.0,
                            ((unit.location.1 + noise_lon * 0.005) * 10000.0).round() / 10000.0,
                        ],
                        "confidence": ((self.rng.gen_range(0.7..0.95) as f64 * 100.0).round() / 100.0) as f64,
                        "status": "DESTROYED",
                        "damage_observed": format!("{}% visible damage", 100 - unit.strength),
                        "description": format!("Post-strike imagery shows {} with significant damage", unit.unit_type),
                        "timestamp": bf.sim_time,
                    }));
                }
                continue;
            }

            if let Some(a) = area {
                if (unit.location.0 - a.0).abs() > 0.4 {
                    continue;
                }
            }

            if self.rng.gen::<f64>() < (0.7 - cloud_cover * 0.3) {
                let confidence: f64 = self.rng.gen_range(0.4..0.9) * (1.0 - cloud_cover * 0.3);
                let noise_lat: f64 = self.rng.sample(rand::distributions::Standard);
                let noise_lon: f64 = self.rng.sample(rand::distributions::Standard);
                let detected_type = if confidence > 0.6 {
                    unit.unit_type.to_string()
                } else {
                    "UNKNOWN".to_string()
                };
                let status = if unit.strength > 50 { "ACTIVE" } else { "DAMAGED" };
                let damage_obs = if unit.strength < 100 {
                    format!("{}% visible damage", 100 - unit.strength)
                } else {
                    "No damage".to_string()
                };

                reports.push(json!({
                    "id": format!("IMINT-{}", &Uuid::new_v4().to_string()[..8]),
                    "intel_type": "IMINT",
                    "source_unit": unit.id,
                    "detected_type": detected_type,
                    "location": [
                        ((unit.location.0 + noise_lat * 0.005) * 10000.0).round() / 10000.0,
                        ((unit.location.1 + noise_lon * 0.005) * 10000.0).round() / 10000.0,
                    ],
                    "confidence": (confidence * 100.0).round() / 100.0,
                    "status": status,
                    "damage_observed": damage_obs,
                    "description": format!("Imagery analysis: {} identified, strength estimated at {}%", unit.unit_type, unit.strength),
                    "timestamp": bf.sim_time,
                }));
            }
        }

        reports
    }

    pub fn generate_humint(&mut self, bf: &Battlefield, _region: Option<&str>) -> Vec<Value> {
        let mut reports = Vec::new();
        let active: Vec<&crate::simulation::battlefield::BattlefieldUnit> =
            bf.units.values().filter(|u| !u.destroyed).collect();

        if active.is_empty() {
            return reports;
        }

        let num_reports = self.rng.gen_range(0..=active.len().min(3));
        let mut indices: Vec<usize> = (0..active.len()).collect();
        indices.shuffle(&mut self.rng);

        for &idx in indices.iter().take(num_reports) {
            let unit = active[idx];
            let confidence: f64 = self.rng.gen_range(0.3..0.7);
            let noise_lat: f64 = self.rng.sample(rand::distributions::Standard);
            let noise_lon: f64 = self.rng.sample(rand::distributions::Standard);
            let detected_type = if confidence > 0.5 {
                unit.unit_type.to_string()
            } else {
                "UNKNOWN".to_string()
            };
            let reliability = ["A", "B", "C", "D"];

            reports.push(json!({
                "id": format!("HUMINT-{}", &Uuid::new_v4().to_string()[..8]),
                "intel_type": "HUMINT",
                "source_unit": unit.id,
                "detected_type": detected_type,
                "location": [
                    ((unit.location.0 + noise_lat * 0.02) * 10000.0).round() / 10000.0,
                    ((unit.location.1 + noise_lon * 0.02) * 10000.0).round() / 10000.0,
                ],
                "confidence": (confidence * 100.0).round() / 100.0,
                "source_reliability": reliability[self.rng.gen_range(0..4)],
                "description": format!("Local source reports military activity ({}) in area", unit.unit_type),
                "timestamp": bf.sim_time,
            }));
        }

        reports
    }

    pub fn generate_osint(&mut self, bf: &Battlefield, _keywords: Option<&[String]>) -> Vec<Value> {
        let mut reports = Vec::new();
        let active: Vec<&crate::simulation::battlefield::BattlefieldUnit> =
            bf.units.values().filter(|u| !u.destroyed).collect();

        if self.rng.gen::<f64>() < 0.5 && !active.is_empty() {
            let unit = active[self.rng.gen_range(0..active.len())];
            let noise_lat: f64 = self.rng.sample(rand::distributions::Standard);
            let noise_lon: f64 = self.rng.sample(rand::distributions::Standard);
            let sources = ["social_media", "news_report", "satellite_commercial"];

            reports.push(json!({
                "id": format!("OSINT-{}", &Uuid::new_v4().to_string()[..8]),
                "intel_type": "OSINT",
                "source_unit": unit.id,
                "detected_type": "UNKNOWN",
                "location": [
                    ((unit.location.0 + noise_lat * 0.05) * 10000.0).round() / 10000.0,
                    ((unit.location.1 + noise_lon * 0.05) * 10000.0).round() / 10000.0,
                ],
                "confidence": ((self.rng.gen_range(0.1..0.4) as f64 * 100.0).round() / 100.0) as f64,
                "source_type": sources[self.rng.gen_range(0..3)],
                "description": format!("Unconfirmed reports of military movement near ({:.2}, {:.2})", unit.location.0, unit.location.1),
                "timestamp": bf.sim_time,
            }));
        }

        reports
    }

    pub fn generate_post_strike_intel(&mut self, bf: &Battlefield, target_id: &str) -> Value {
        let unit = match bf.units.get(target_id) {
            Some(u) => u,
            None => return json!({"error": format!("Unknown target {}", target_id)}),
        };

        let confidence: f64 = self.rng.gen_range(0.6..0.95);
        let sources = ["IMINT", "SIGINT"];
        let source = sources[self.rng.gen_range(0..2)];
        let imagery_notes = if confidence > 0.7 {
            format!("Post-strike analysis: {}% damage observed", 100 - unit.strength)
        } else {
            "Cloud cover limiting BDA, confidence reduced".to_string()
        };

        json!({
            "target_id": target_id,
            "target_type": unit.unit_type.to_string(),
            "location": [unit.location.0, unit.location.1],
            "strength_remaining": unit.strength,
            "destroyed": unit.destroyed,
            "damage_percentage": ((100 - unit.strength) as f64 / 100.0 * 100.0).round() / 100.0,
            "functional_kill": unit.strength < 30,
            "physical_kill": unit.destroyed,
            "confidence": (confidence * 100.0).round() / 100.0,
            "assessment_source": source,
            "imagery_notes": imagery_notes,
        })
    }
}
