use serde_json::{json, Value};

use crate::agents::base::ToolDefinition;
use crate::simulation::battlefield::Battlefield;

pub fn tool_definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition {
            name: "classify_target".to_string(),
            description: "Classify a detected entity into a military target category and assign initial priority.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "entity_type": {"type": "string", "description": "Detected entity type (e.g., SAM_SITE, RADAR, ARMOR)"},
                    "confidence": {"type": "number", "description": "Detection confidence level (0.0-1.0)"},
                    "intel_sources": {"type": "string", "description": "Comma-separated list of INT sources"}
                },
                "required": ["entity_type", "confidence", "intel_sources"]
            }),
        },
        ToolDefinition {
            name: "prioritize_targets".to_string(),
            description: "Rank confirmed targets by military value, time-sensitivity, and engagement accessibility.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "target_list_summary": {"type": "string", "description": "JSON summary of targets to prioritize"},
                    "criteria": {"type": "string", "description": "Prioritization criteria"}
                },
                "required": ["target_list_summary"]
            }),
        },
        ToolDefinition {
            name: "collateral_check".to_string(),
            description: "Estimate collateral damage risk for a target based on proximity to protected sites.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "target_lat": {"type": "number", "description": "Target latitude"},
                    "target_lon": {"type": "number", "description": "Target longitude"}
                },
                "required": ["target_lat", "target_lon"]
            }),
        },
        ToolDefinition {
            name: "check_no_strike_list".to_string(),
            description: "Validate that target location is not on the no-strike or restricted target list.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "target_lat": {"type": "number", "description": "Target latitude"},
                    "target_lon": {"type": "number", "description": "Target longitude"}
                },
                "required": ["target_lat", "target_lon"]
            }),
        },
    ]
}

pub fn execute(name: &str, args: &Value, bf: &Battlefield) -> String {
    match name {
        "classify_target" => {
            let entity_type = args.get("entity_type").and_then(|s| s.as_str()).unwrap_or("UNKNOWN");
            let confidence = args.get("confidence").and_then(|v| v.as_f64()).unwrap_or(0.5);
            let intel_sources = args.get("intel_sources").and_then(|s| s.as_str()).unwrap_or("");
            let num_sources = intel_sources.split(',').count();
            let high_value = ["SAM_SITE", "RADAR", "C2_NODE"];

            let priority = if high_value.contains(&entity_type) && confidence > 0.6 {
                if num_sources >= 2 { "CRITICAL" } else { "HIGH" }
            } else if confidence > 0.5 {
                if high_value.contains(&entity_type) { "HIGH" } else { "MEDIUM" }
            } else {
                "LOW"
            };

            format!(
                "Classification: {}, Priority: {}, Confidence: {}, Sources: {}",
                entity_type, priority, confidence, num_sources
            )
        }
        "prioritize_targets" => {
            let summary = args.get("target_list_summary").and_then(|s| s.as_str()).unwrap_or("");
            let criteria = args.get("criteria").and_then(|s| s.as_str()).unwrap_or("military_value");
            let truncated = &summary[..summary.len().min(400)];
            format!(
                "Target prioritization complete using criteria: {}. \
                 Targets ranked by composite score of military value, time-sensitivity, \
                 and weapon accessibility. Input: {}", criteria, truncated
            )
        }
        "collateral_check" => {
            let lat = args.get("target_lat").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let lon = args.get("target_lon").and_then(|v| v.as_f64()).unwrap_or(0.0);
            check_nsz(bf, lat, lon, true)
        }
        "check_no_strike_list" => {
            let lat = args.get("target_lat").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let lon = args.get("target_lon").and_then(|v| v.as_f64()).unwrap_or(0.0);
            check_nsz(bf, lat, lon, false)
        }
        _ => format!("Unknown targeting tool: {}", name),
    }
}

fn check_nsz(bf: &Battlefield, lat: f64, lon: f64, collateral_mode: bool) -> String {
    for nsz in &bf.no_strike_zones {
        let dist = ((lat - nsz.location.0).powi(2) + (lon - nsz.location.1).powi(2)).sqrt();
        let dist_km = dist * 111.0;
        if dist_km < nsz.radius_km {
            if collateral_mode {
                return format!(
                    "HIGH RISK: Target within {:.1}km of no-strike zone '{}'. Engagement NOT recommended.",
                    dist_km, nsz.name
                );
            } else {
                return format!("BLOCKED: Location conflicts with no-strike zone '{}'", nsz.name);
            }
        }
    }
    if collateral_mode {
        "LOW RISK: No protected sites within danger radius. Engagement approved.".to_string()
    } else {
        "CLEAR: Location not on no-strike list".to_string()
    }
}
