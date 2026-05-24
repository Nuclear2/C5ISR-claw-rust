use rand::prelude::*;
use rand_chacha::ChaCha8Rng;
use serde_json::{json, Value};
use std::collections::HashMap;

use crate::models::{Munition, WeaponPlatform, WeaponStatus, WeaponType};
use crate::models::target::TargetType;

#[derive(Debug, Clone)]
pub struct BattlefieldUnit {
    pub id: String,
    pub unit_type: TargetType,
    pub location: (f64, f64),
    pub strength: i32,
    pub mobility: String,
    pub is_decoy: bool,
    pub emitting: bool,
    pub destroyed: bool,
}

impl BattlefieldUnit {
    pub fn apply_damage(&mut self, damage_pct: f64) {
        self.strength = (self.strength - (damage_pct * 100.0) as i32).max(0);
        if self.strength <= 0 {
            self.destroyed = true;
        }
    }

    pub fn relocate(&mut self, rng: &mut ChaCha8Rng, center: (f64, f64), radius: f64) {
        if self.mobility == "MOBILE" && !self.destroyed {
            self.location = (
                center.0 + rng.gen_range(-radius..radius),
                center.1 + rng.gen_range(-radius..radius),
            );
        }
    }
}

#[derive(Debug, Clone)]
pub struct NoStrikeZone {
    pub name: String,
    pub location: (f64, f64),
    pub radius_km: f64,
}

pub struct Battlefield {
    pub rng: ChaCha8Rng,
    pub units: HashMap<String, BattlefieldUnit>,
    pub weapons: HashMap<String, WeaponPlatform>,
    pub no_strike_zones: Vec<NoStrikeZone>,
    pub center: (f64, f64),
    pub radius_km: f64,
    pub sim_time: i32,
}

impl Battlefield {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: ChaCha8Rng::seed_from_u64(seed),
            units: HashMap::new(),
            weapons: HashMap::new(),
            no_strike_zones: Vec::new(),
            center: (34.5, 128.2),
            radius_km: 50.0,
            sim_time: 0,
        }
    }

    pub fn setup_from_scenario(&mut self, scenario: &Value) {
        if let Some(area) = scenario.get("area") {
            if let Some(center) = area.get("center").and_then(|c| c.as_array()) {
                if center.len() == 2 {
                    self.center = (
                        center[0].as_f64().unwrap_or(34.5),
                        center[1].as_f64().unwrap_or(128.2),
                    );
                }
            }
            if let Some(r) = area.get("radius_km").and_then(|r| r.as_f64()) {
                self.radius_km = r;
            }
        }

        // Spawn enemy units
        let mut unit_counter = 0u32;
        if let Some(forces) = scenario.get("enemy_forces").and_then(|f| f.as_array()) {
            for force_def in forces {
                let count = force_def.get("count").and_then(|c| c.as_u64()).unwrap_or(1) as u32;
                let type_str = force_def.get("type").and_then(|t| t.as_str()).unwrap_or("RADAR");
                let mobility = force_def.get("mobility").and_then(|m| m.as_str()).unwrap_or("STATIC");
                let unit_type = parse_target_type(type_str);

                for _ in 0..count {
                    unit_counter += 1;
                    let uid = format!("TGT-{:03}", unit_counter);
                    let loc = (
                        self.center.0 + self.rng.gen_range(-0.3..0.3),
                        self.center.1 + self.rng.gen_range(-0.3..0.3),
                    );
                    let is_decoy = self.rng.gen::<f64>() < 0.1;
                    self.units.insert(
                        uid.clone(),
                        BattlefieldUnit {
                            id: uid,
                            unit_type: unit_type.clone(),
                            location: loc,
                            strength: 100,
                            mobility: mobility.to_string(),
                            is_decoy,
                            emitting: true,
                            destroyed: false,
                        },
                    );
                }
            }
        }

        // Setup friendly weapon platforms
        if let Some(forces) = scenario.get("friendly_forces").and_then(|f| f.as_array()) {
            for (i, wp_def) in forces.iter().enumerate() {
                let wid = format!("WPN-{:03}", i + 1);
                let name = wp_def.get("name").and_then(|n| n.as_str()).unwrap_or("Platform").to_string();
                let wp_type_str = wp_def.get("type").and_then(|t| t.as_str()).unwrap_or("AIRCRAFT");
                let wp_type = parse_weapon_type(wp_type_str);
                let range_km = wp_def.get("range_km").and_then(|r| r.as_f64()).unwrap_or(200.0);
                let sortie = wp_def.get("sortie_time_minutes").and_then(|s| s.as_i64()).unwrap_or(30) as i32;

                let munitions_arr = wp_def.get("munitions").and_then(|m| m.as_array());
                let munitions: Vec<Munition> = munitions_arr
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|m| m.as_str())
                            .map(|m_type| Munition {
                                munition_type: m_type.to_string(),
                                quantity: self.rng.gen_range(4..=12),
                                cep_meters: self.rng.gen_range(5.0..30.0),
                                suitable_against: get_suitable_targets(m_type),
                            })
                            .collect()
                    })
                    .unwrap_or_default();

                self.weapons.insert(
                    wid.clone(),
                    WeaponPlatform {
                        id: wid,
                        name,
                        weapon_type: wp_type,
                        munitions,
                        location: (self.center.0 - 0.5, self.center.1 - 0.5),
                        status: WeaponStatus::Ready,
                        range_km,
                        sortie_time_minutes: sortie,
                    },
                );
            }
        }

        // No-strike zones
        self.no_strike_zones = vec![
            NoStrikeZone {
                name: "Hospital Alpha".to_string(),
                location: (self.center.0 + 0.05, self.center.1 - 0.02),
                radius_km: 2.0,
            },
            NoStrikeZone {
                name: "Civilian District".to_string(),
                location: (self.center.0 - 0.1, self.center.1 + 0.1),
                radius_km: 3.0,
            },
        ];
    }

    pub fn advance_time(&mut self, seconds: i32) {
        self.sim_time += seconds;
        let center = self.center;
        let unit_ids: Vec<String> = self.units.keys().cloned().collect();
        for uid in unit_ids {
            if let Some(unit) = self.units.get_mut(&uid) {
                if !unit.destroyed && unit.mobility == "MOBILE" {
                    if self.rng.gen::<f64>() < 0.3 {
                        unit.relocate(&mut self.rng.clone(), center, 0.2);
                    }
                    if self.rng.gen::<f64>() < 0.2 {
                        unit.emitting = !unit.emitting;
                    }
                }
            }
        }
    }

    pub fn execute_strike(
        &mut self,
        target_id: &str,
        weapon_id: &str,
        munition_type: &str,
    ) -> Value {
        let unit = match self.units.get(target_id) {
            Some(u) => u.clone(),
            None => return json!({"success": false, "reason": "Invalid target ID"}),
        };
        let weapon = match self.weapons.get_mut(weapon_id) {
            Some(w) => w,
            None => return json!({"success": false, "reason": "Invalid weapon ID"}),
        };

        if unit.destroyed {
            return json!({"success": true, "damage_pct": 0.0, "already_destroyed": true});
        }

        // Find munition
        let munition_idx = weapon
            .munitions
            .iter()
            .position(|m| m.munition_type == munition_type && m.quantity > 0);
        let munition_idx = match munition_idx {
            Some(i) => i,
            None => return json!({"success": false, "reason": format!("No {} available", munition_type)}),
        };

        // Calculate Pk
        let cep = weapon.munitions[munition_idx].cep_meters;
        let mut base_pk = (1.0 - cep / 100.0).max(0.3);
        if unit.mobility == "MOBILE" {
            base_pk *= 0.7;
        }
        if unit.is_decoy {
            base_pk = 0.0;
        }

        let hit = self.rng.gen::<f64>() < base_pk;
        let damage = if hit {
            self.rng.gen_range(0.4..1.0)
        } else {
            self.rng.gen_range(0.0..0.2)
        };

        // Apply damage to unit
        if let Some(u) = self.units.get_mut(target_id) {
            u.apply_damage(damage);
        }

        // Consume munition
        weapon.munitions[munition_idx].quantity -= 1;
        if weapon.munitions.iter().all(|m| m.quantity <= 0) {
            weapon.status = WeaponStatus::Winchester;
        }

        let unit_after = self.units.get(target_id).unwrap();
        json!({
            "success": true,
            "hit": hit,
            "damage_pct": damage,
            "target_strength_remaining": unit_after.strength,
            "target_destroyed": unit_after.destroyed,
            "munition_remaining": weapon.munitions[munition_idx].quantity,
        })
    }

    pub fn get_active_targets(&self) -> Vec<&BattlefieldUnit> {
        self.units.values().filter(|u| !u.destroyed).collect()
    }

    pub fn get_available_weapons(&self) -> Vec<&WeaponPlatform> {
        self.weapons
            .values()
            .filter(|w| matches!(w.status, WeaponStatus::Ready | WeaponStatus::Tasked))
            .collect()
    }
}

fn parse_target_type(s: &str) -> TargetType {
    match s {
        "SAM_SITE" => TargetType::SamSite,
        "RADAR" => TargetType::Radar,
        "ARMOR" => TargetType::Armor,
        "INFANTRY" => TargetType::Infantry,
        "C2_NODE" => TargetType::C2Node,
        "SUPPLY_DEPOT" => TargetType::SupplyDepot,
        "AIRFIELD" => TargetType::Airfield,
        "NAVAL_VESSEL" => TargetType::NavalVessel,
        _ => TargetType::Radar,
    }
}

fn parse_weapon_type(s: &str) -> WeaponType {
    match s {
        "AIRCRAFT" => WeaponType::Aircraft,
        "MISSILE" => WeaponType::Missile,
        "ARTILLERY" => WeaponType::Artillery,
        "NAVAL_FIRE" => WeaponType::NavalFire,
        "CYBER" => WeaponType::Cyber,
        _ => WeaponType::Aircraft,
    }
}

fn get_suitable_targets(munition_type: &str) -> Vec<String> {
    match munition_type {
        "JDAM" => vec!["SAM_SITE", "RADAR", "C2_NODE", "SUPPLY_DEPOT", "AIRFIELD"],
        "Tomahawk" => vec!["SAM_SITE", "RADAR", "C2_NODE", "SUPPLY_DEPOT", "AIRFIELD", "NAVAL_VESSEL"],
        "HARM" => vec!["RADAR", "SAM_SITE"],
        "Hellfire" => vec!["ARMOR", "INFANTRY", "NAVAL_VESSEL"],
        "GBU-39" => vec!["ARMOR", "INFANTRY", "SUPPLY_DEPOT"],
        "GMLRS" => vec!["ARMOR", "INFANTRY", "SUPPLY_DEPOT", "C2_NODE"],
        _ => vec!["SAM_SITE", "RADAR"],
    }
    .into_iter()
    .map(String::from)
    .collect()
}
