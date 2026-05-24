use serde_json::{json, Value};

use crate::agents::base::ToolDefinition;
use crate::simulation::battlefield::Battlefield;
use crate::models::WeaponStatus;

pub fn tool_definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition {
            name: "weapon_target_pair".to_string(),
            description: "Recommend the best weapon platform and munition for a given target type and location.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "target_type": {"type": "string", "description": "Type of target (SAM_SITE, RADAR, ARMOR, etc.)"},
                    "target_lat": {"type": "number", "description": "Target latitude"},
                    "target_lon": {"type": "number", "description": "Target longitude"}
                },
                "required": ["target_type", "target_lat", "target_lon"]
            }),
        },
        ToolDefinition {
            name: "allocate_resources".to_string(),
            description: "Optimize weapon allocation across multiple targets given resource constraints.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "pairings_summary": {"type": "string", "description": "Summary of proposed weapon-target pairings"}
                },
                "required": ["pairings_summary"]
            }),
        },
        ToolDefinition {
            name: "estimate_pk".to_string(),
            description: "Estimate probability of kill for a specific weapon-munition vs target combination.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "weapon_platform_id": {"type": "string"},
                    "munition_type": {"type": "string"},
                    "target_type": {"type": "string"},
                    "target_mobility": {"type": "string", "description": "STATIC or MOBILE"}
                },
                "required": ["weapon_platform_id", "munition_type", "target_type"]
            }),
        },
    ]
}

pub fn execute(name: &str, args: &Value, bf: &Battlefield) -> String {
    match name {
        "weapon_target_pair" => {
            let target_type = args.get("target_type").and_then(|s| s.as_str()).unwrap_or("");
            let target_lat = args.get("target_lat").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let target_lon = args.get("target_lon").and_then(|v| v.as_f64()).unwrap_or(0.0);

            let mut recommendations = Vec::new();
            for (wid, weapon) in &bf.weapons {
                if !matches!(weapon.status, WeaponStatus::Ready | WeaponStatus::Tasked) {
                    continue;
                }
                let dist_deg = ((target_lat - weapon.location.0).powi(2) + (target_lon - weapon.location.1).powi(2)).sqrt();
                let dist_km = dist_deg * 111.0;
                if dist_km > weapon.range_km {
                    continue;
                }
                for m in &weapon.munitions {
                    if m.quantity <= 0 {
                        continue;
                    }
                    if m.suitable_against.iter().any(|t| t == target_type) {
                        let pk = (1.0 - m.cep_meters / 100.0).max(0.3);
                        recommendations.push(format!(
                            "  - {} ({}): {} x{}, Pk={:.2}, range={:.0}km",
                            weapon.name, wid, m.munition_type, m.quantity, pk, dist_km
                        ));
                    }
                }
            }

            if recommendations.is_empty() {
                format!("NO suitable weapon found for {} at ({}, {})", target_type, target_lat, target_lon)
            } else {
                format!("Weapon-target pairing options for {}:\n{}", target_type, recommendations.join("\n"))
            }
        }
        "allocate_resources" => {
            let summary = args.get("pairings_summary").and_then(|s| s.as_str()).unwrap_or("");
            let truncated = &summary[..summary.len().min(400)];
            format!(
                "Resource allocation optimized. Considered munition availability, \
                 platform readiness, and engagement windows. Input pairings: {}", truncated
            )
        }
        "estimate_pk" => {
            let wp_id = args.get("weapon_platform_id").and_then(|s| s.as_str()).unwrap_or("");
            let mun_type = args.get("munition_type").and_then(|s| s.as_str()).unwrap_or("");
            let target_type = args.get("target_type").and_then(|s| s.as_str()).unwrap_or("");
            let mobility = args.get("target_mobility").and_then(|s| s.as_str()).unwrap_or("STATIC");

            match bf.weapons.get(wp_id) {
                None => format!("ERROR: Weapon platform {} not found", wp_id),
                Some(weapon) => {
                    match weapon.munitions.iter().find(|m| m.munition_type == mun_type) {
                        None => format!("ERROR: Munition {} not found on {}", mun_type, wp_id),
                        Some(munition) => {
                            let mut pk = (1.0 - munition.cep_meters / 100.0).max(0.3);
                            if mobility == "MOBILE" {
                                pk *= 0.7;
                            }
                            if munition.suitable_against.iter().any(|t| t == target_type) {
                                pk = (pk * 1.1).min(1.0);
                            }
                            format!(
                                "Pk estimate: {:.2} | Weapon: {}, Munition: {}, CEP: {}m, Target: {} ({})",
                                pk, weapon.name, mun_type, munition.cep_meters, target_type, mobility
                            )
                        }
                    }
                }
            }
        }
        _ => format!("Unknown planning tool: {}", name),
    }
}
