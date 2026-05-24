use serde_json::{json, Value};

use crate::agents::base::ToolDefinition;
use crate::simulation::battlefield::Battlefield;
use crate::simulation::generators::IntelGenerator;

pub fn tool_definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition {
            name: "assess_damage".to_string(),
            description: "Assess battle damage for a specific target using post-strike intelligence.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "target_id": {"type": "string", "description": "ID of the target to assess"}
                },
                "required": ["target_id"]
            }),
        },
        ToolDefinition {
            name: "compare_before_after".to_string(),
            description: "Compare pre-strike and post-strike intelligence for a target.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "target_id": {"type": "string", "description": "ID of the target to compare"}
                },
                "required": ["target_id"]
            }),
        },
        ToolDefinition {
            name: "restrike_decision".to_string(),
            description: "Determine whether a target needs re-engagement based on damage assessment.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "target_id": {"type": "string", "description": "ID of the target"},
                    "damage_percentage": {"type": "number", "description": "Percentage of damage inflicted (0.0-1.0)"},
                    "functional_kill": {"type": "boolean", "description": "Whether the target has been functionally killed"}
                },
                "required": ["target_id", "damage_percentage", "functional_kill"]
            }),
        },
        ToolDefinition {
            name: "check_mission_objectives".to_string(),
            description: "Check if mission objectives have been met based on current BDA results.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "objectives_summary": {"type": "string", "description": "Summary of mission objectives"},
                    "destroyed_targets_summary": {"type": "string", "description": "Summary of destroyed targets"}
                },
                "required": ["objectives_summary", "destroyed_targets_summary"]
            }),
        },
    ]
}

pub fn execute(name: &str, args: &Value, bf: &Battlefield, gen: &mut IntelGenerator) -> String {
    match name {
        "assess_damage" => {
            let target_id = args.get("target_id").and_then(|s| s.as_str()).unwrap_or("");
            let intel = gen.generate_post_strike_intel(bf, target_id);
            if intel.get("error").is_some() {
                return format!("ERROR: {}", intel["error"]);
            }
            format!(
                "BDA REPORT for {} ({}):\n  Location: ({:.4}, {:.4})\n  Damage: {:.0}%\n  Functional Kill: {}\n  Physical Kill: {}\n  Confidence: {:.0}%\n  Source: {}\n  Notes: {}",
                target_id,
                intel["target_type"].as_str().unwrap_or(""),
                intel["location"][0].as_f64().unwrap_or(0.0),
                intel["location"][1].as_f64().unwrap_or(0.0),
                intel["damage_percentage"].as_f64().unwrap_or(0.0) * 100.0,
                intel["functional_kill"].as_bool().unwrap_or(false),
                intel["physical_kill"].as_bool().unwrap_or(false),
                intel["confidence"].as_f64().unwrap_or(0.0) * 100.0,
                intel["assessment_source"].as_str().unwrap_or(""),
                intel["imagery_notes"].as_str().unwrap_or(""),
            )
        }
        "compare_before_after" => {
            let target_id = args.get("target_id").and_then(|s| s.as_str()).unwrap_or("");
            match bf.units.get(target_id) {
                None => format!("ERROR: Unknown target {}", target_id),
                Some(unit) => {
                    let damage = 100 - unit.strength;
                    let status = if unit.destroyed { "DESTROYED" } else if damage > 0 { "DAMAGED" } else { "INTACT" };
                    format!(
                        "BEFORE/AFTER for {}:\n  Type: {}\n  Pre-strike strength: 100%\n  Post-strike strength: {}%\n  Damage inflicted: {}%\n  Status: {}\n  Is decoy: {}",
                        target_id, unit.unit_type, unit.strength, damage, status, unit.is_decoy
                    )
                }
            }
        }
        "restrike_decision" => {
            let target_id = args.get("target_id").and_then(|s| s.as_str()).unwrap_or("");
            let damage = args.get("damage_percentage").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let func_kill = args.get("functional_kill").and_then(|v| v.as_bool()).unwrap_or(false);

            if func_kill || damage >= 0.7 {
                format!(
                    "TARGET {}: No restrike needed. Damage sufficient ({:.0}%), functional kill: {}",
                    target_id, damage * 100.0, func_kill
                )
            } else {
                format!(
                    "TARGET {}: RESTRIKE RECOMMENDED. Damage insufficient ({:.0}%), functional kill: {}. Recommend re-engagement in next cycle.",
                    target_id, damage * 100.0, func_kill
                )
            }
        }
        "check_mission_objectives" => {
            let active = bf.get_active_targets();
            let destroyed: Vec<_> = bf.units.values().filter(|u| u.destroyed).collect();
            let total = bf.units.len();

            let mut active_types: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
            for u in &active {
                *active_types.entry(u.unit_type.to_string()).or_insert(0) += 1;
            }

            let objectives_summary = args.get("objectives_summary").and_then(|s| s.as_str()).unwrap_or("");
            let met = active.len() <= 2;

            format!(
                "MISSION STATUS:\n  Total targets: {}\n  Destroyed: {}\n  Active: {}\n  Active by type: {:?}\n  Objectives: {}\n  Assessment: {}",
                total, destroyed.len(), active.len(), active_types, objectives_summary,
                if met { "OBJECTIVES MET" } else { "OBJECTIVES NOT MET - continue operations" }
            )
        }
        _ => format!("Unknown BDA tool: {}", name),
    }
}
