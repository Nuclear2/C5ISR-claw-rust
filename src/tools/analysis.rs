use serde_json::{json, Value};

use crate::agents::base::ToolDefinition;

pub fn tool_definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition {
            name: "fuse_intel".to_string(),
            description: "Fuse and correlate multi-source intelligence reports. Cross-reference SIGINT, IMINT, HUMINT, and OSINT data.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "raw_reports_summary": {"type": "string", "description": "JSON string summary of raw intelligence reports to fuse"}
                },
                "required": ["raw_reports_summary"]
            }),
        },
        ToolDefinition {
            name: "build_cop".to_string(),
            description: "Build a Common Operating Picture (COP) from fused intelligence data.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "fused_data_summary": {"type": "string", "description": "Summary of fused intelligence for COP generation"}
                },
                "required": ["fused_data_summary"]
            }),
        },
        ToolDefinition {
            name: "threat_assessment".to_string(),
            description: "Evaluate the overall threat level based on the Common Operating Picture (LOW/MEDIUM/HIGH/CRITICAL).".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "cop_summary": {"type": "string", "description": "Summary of the current COP"}
                },
                "required": ["cop_summary"]
            }),
        },
        ToolDefinition {
            name: "detect_patterns".to_string(),
            description: "Analyze intelligence history to detect movement patterns, behavioral anomalies, and trend indicators.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "intel_history_summary": {"type": "string", "description": "Summary of historical intelligence data"}
                },
                "required": ["intel_history_summary"]
            }),
        },
    ]
}

pub fn execute(name: &str, args: &Value) -> String {
    match name {
        "fuse_intel" => {
            let summary = args.get("raw_reports_summary").and_then(|s| s.as_str()).unwrap_or("");
            let truncated = &summary[..summary.len().min(500)];
            format!(
                "Intel fusion complete. Cross-referenced reports from multiple INT sources. \
                 Corroborating reports increase confidence. Conflicting reports flagged for further collection. \
                 Input data: {}", truncated
            )
        }
        "build_cop" => {
            let summary = args.get("fused_data_summary").and_then(|s| s.as_str()).unwrap_or("");
            let truncated = &summary[..summary.len().min(300)];
            format!(
                "COP updated. Friendly and enemy dispositions mapped. \
                 Key areas of interest identified. Based on: {}", truncated
            )
        }
        "threat_assessment" => {
            let summary = args.get("cop_summary").and_then(|s| s.as_str()).unwrap_or("");
            let truncated = &summary[..summary.len().min(300)];
            format!(
                "Threat assessment computed based on enemy order of battle, \
                 observed activity patterns, and assessed capabilities. Input: {}", truncated
            )
        }
        "detect_patterns" => {
            let summary = args.get("intel_history_summary").and_then(|s| s.as_str()).unwrap_or("");
            let truncated = &summary[..summary.len().min(300)];
            format!(
                "Pattern analysis complete. Examined historical intel for recurring behaviors, \
                 movement corridors, and timing patterns. History analyzed: {}", truncated
            )
        }
        _ => format!("Unknown analysis tool: {}", name),
    }
}
