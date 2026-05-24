use serde_json::{json, Value};

use crate::agents::base::ToolDefinition;
use crate::simulation::battlefield::Battlefield;

pub fn tool_definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition {
            name: "issue_order".to_string(),
            description: "Issue a strike order to a weapon platform to engage a specific target.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "target_id": {"type": "string", "description": "ID of the target to engage"},
                    "weapon_platform_id": {"type": "string", "description": "ID of the weapon platform to use"},
                    "munition_type": {"type": "string", "description": "Type of munition to employ"}
                },
                "required": ["target_id", "weapon_platform_id", "munition_type"]
            }),
        },
        ToolDefinition {
            name: "monitor_status".to_string(),
            description: "Check the current status of a weapon platform.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "weapon_platform_id": {"type": "string", "description": "ID of the weapon platform to check"}
                },
                "required": ["weapon_platform_id"]
            }),
        },
        ToolDefinition {
            name: "abort_mission".to_string(),
            description: "Abort an in-progress mission.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "order_id": {"type": "string", "description": "ID of the order to abort"},
                    "reason": {"type": "string", "description": "Reason for abort"}
                },
                "required": ["order_id", "reason"]
            }),
        },
    ]
}

pub fn execute(name: &str, args: &Value, bf: &mut Battlefield) -> String {
    match name {
        "issue_order" => {
            let target_id = args.get("target_id").and_then(|s| s.as_str()).unwrap_or("");
            let weapon_id = args.get("weapon_platform_id").and_then(|s| s.as_str()).unwrap_or("");
            let munition_type = args.get("munition_type").and_then(|s| s.as_str()).unwrap_or("");

            let result = bf.execute_strike(target_id, weapon_id, munition_type);
            bf.advance_time(300);

            if result.get("success").and_then(|s| s.as_bool()) != Some(true) {
                let reason = result.get("reason").and_then(|r| r.as_str()).unwrap_or("Unknown error");
                return format!("ORDER FAILED: {}", reason);
            }

            if result.get("already_destroyed").and_then(|a| a.as_bool()) == Some(true) {
                return format!("TARGET {} already destroyed. No engagement necessary.", target_id);
            }

            let hit = result.get("hit").and_then(|h| h.as_bool()).unwrap_or(false);
            let hit_status = if hit { "HIT" } else { "MISS" };
            let damage = result.get("damage_pct").and_then(|d| d.as_f64()).unwrap_or(0.0);
            let remaining = result.get("target_strength_remaining").and_then(|r| r.as_i64()).unwrap_or(0);
            let destroyed = result.get("target_destroyed").and_then(|d| d.as_bool()).unwrap_or(false);
            let mun_remaining = result.get("munition_remaining").and_then(|m| m.as_i64()).unwrap_or(0);

            format!(
                "STRIKE EXECUTED: {} -> {} using {}\n  Result: {}\n  Damage: {:.0}%\n  Target strength remaining: {}%\n  Target destroyed: {}\n  Munition remaining: {}",
                weapon_id, target_id, munition_type, hit_status,
                damage * 100.0, remaining, destroyed, mun_remaining
            )
        }
        "monitor_status" => {
            let wp_id = args.get("weapon_platform_id").and_then(|s| s.as_str()).unwrap_or("");
            match bf.weapons.get(wp_id) {
                None => format!("ERROR: Platform {} not found", wp_id),
                Some(weapon) => {
                    let mun_summary: Vec<String> = weapon.munitions.iter()
                        .map(|m| format!("{} x{}", m.munition_type, m.quantity))
                        .collect();
                    format!(
                        "Platform: {} ({})\n  Status: {}\n  Type: {:?}\n  Munitions: {}\n  Range: {}km",
                        weapon.name, wp_id, weapon.status, weapon.weapon_type,
                        mun_summary.join(", "), weapon.range_km
                    )
                }
            }
        }
        "abort_mission" => {
            let order_id = args.get("order_id").and_then(|s| s.as_str()).unwrap_or("");
            let reason = args.get("reason").and_then(|s| s.as_str()).unwrap_or("");
            format!("MISSION ABORTED: Order {} cancelled. Reason: {}", order_id, reason)
        }
        _ => format!("Unknown execution tool: {}", name),
    }
}
