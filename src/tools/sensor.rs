use serde_json::{json, Value};

use crate::agents::base::ToolDefinition;
use crate::simulation::battlefield::Battlefield;
use crate::simulation::generators::IntelGenerator;

pub fn tool_definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition {
            name: "query_sigint".to_string(),
            description: "Query signals intelligence (SIGINT) sensors for radar emissions and communications intercepts in the specified area.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "area_lat": {"type": "number", "description": "Latitude of the search area center"},
                    "area_lon": {"type": "number", "description": "Longitude of the search area center"}
                },
                "required": []
            }),
        },
        ToolDefinition {
            name: "query_imint".to_string(),
            description: "Query imagery intelligence (IMINT) from satellite and drone sensors for the specified area.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "area_lat": {"type": "number", "description": "Latitude of the search area center"},
                    "area_lon": {"type": "number", "description": "Longitude of the search area center"}
                },
                "required": []
            }),
        },
        ToolDefinition {
            name: "query_humint".to_string(),
            description: "Query human intelligence (HUMINT) sources for agent reports and civilian tips.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "region": {"type": "string", "description": "Region name or 'all' for all regions"}
                },
                "required": []
            }),
        },
        ToolDefinition {
            name: "query_osint".to_string(),
            description: "Query open-source intelligence (OSINT) from social media, news reports, and commercial imagery.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "keywords": {"type": "string", "description": "Search keywords for OSINT collection"}
                },
                "required": []
            }),
        },
    ]
}

pub fn execute(name: &str, args: &Value, bf: &Battlefield, gen: &mut IntelGenerator) -> String {
    match name {
        "query_sigint" => {
            let area = get_area(args);
            let reports = gen.generate_sigint(bf, area);
            serde_json::to_string(&reports).unwrap_or_default()
        }
        "query_imint" => {
            let area = get_area(args);
            let reports = gen.generate_imint(bf, area);
            serde_json::to_string(&reports).unwrap_or_default()
        }
        "query_humint" => {
            let region = args.get("region").and_then(|r| r.as_str());
            let reports = gen.generate_humint(bf, region);
            serde_json::to_string(&reports).unwrap_or_default()
        }
        "query_osint" => {
            let reports = gen.generate_osint(bf, None);
            serde_json::to_string(&reports).unwrap_or_default()
        }
        _ => format!("Unknown sensor tool: {}", name),
    }
}

fn get_area(args: &Value) -> Option<(f64, f64)> {
    let lat = args.get("area_lat").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let lon = args.get("area_lon").and_then(|v| v.as_f64()).unwrap_or(0.0);
    if lat != 0.0 || lon != 0.0 {
        Some((lat, lon))
    } else {
        None
    }
}
