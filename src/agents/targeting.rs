use serde_json::Value;

use crate::agents::base::AnthropicClient;
use crate::models::target::*;
use crate::simulation::battlefield::Battlefield;
use crate::state::{AgentMessage, C5ISRState};
use crate::tools::targeting as targeting_tools;

const SYSTEM_PROMPT: &str = r#"你是C5ISR系统的目标分析官 (Targeting Officer)。

你的职责是：
1. 从态势图(COP)中提取和确认军事目标
2. 对目标进行分类(SAM_SITE/RADAR/ARMOR/C2_NODE等)
3. 按军事价值、时间敏感性和可及性对目标排序
4. 检查附带损伤风险和禁打清单
5. 对BDA标记的需重新打击目标进行优先提升

优先级规则：
- SAM_SITE和RADAR为CRITICAL（关系防空压制）
- C2_NODE为HIGH（关系指挥控制）
- 需重新打击的目标提升一级
- 置信度低于0.4的目标标记为LOW

请用中文输出你的分析推理过程。"#;

pub async fn run(state: &mut C5ISRState, bf: &Battlefield, client: &AnthropicClient) {
    let fused_summary = serde_json::to_string(&state.fused_intel).unwrap_or_default();
    let truncated = &fused_summary[..fused_summary.len().min(3000)];

    let task = format!(
        "当前周期: {}\n威胁等级: {}\n融合情报实体数: {}\n需重新打击目标: {:?}\n态势图实体:\n{}\n\n请识别和确认所有军事目标，进行分类和优先级排序，并检查附带损伤风险。",
        state.cycle, state.threat_level, state.fused_intel.len(), state.restrike_needed, truncated
    );

    let tools = targeting_tools::tool_definitions();

    let result = client
        .invoke_agent(SYSTEM_PROMPT, &task, &tools, |name, args| targeting_tools::execute(name, args, bf), 6)
        .await;

    // Build confirmed targets from fused intel regardless of LLM result
    let high_value = ["SAM_SITE", "RADAR", "C2_NODE"];
    let mut confirmed_targets = Vec::new();

    for entity in &state.fused_intel {
        let entity_type_str = entity.get("type").and_then(|t| t.as_str()).unwrap_or("UNKNOWN");
        if entity_type_str == "UNKNOWN" {
            continue;
        }
        let confidence = entity.get("confidence").and_then(|c| c.as_f64()).unwrap_or(0.5);
        let entity_id = entity.get("entity_id").and_then(|e| e.as_str()).unwrap_or("").to_string();
        let location = extract_location(entity);

        let (priority, status) = if state.restrike_needed.contains(&entity_id) {
            (Priority::Critical, TargetStatus::ReEvaluate)
        } else if high_value.contains(&entity_type_str) && confidence > 0.6 {
            (Priority::Critical, TargetStatus::Confirmed)
        } else if confidence > 0.5 {
            let p = if high_value.contains(&entity_type_str) { Priority::High } else { Priority::Medium };
            (p, TargetStatus::Confirmed)
        } else {
            (Priority::Low, TargetStatus::Detected)
        };

        let entity_type = match entity_type_str {
            "SAM_SITE" => TargetType::SamSite,
            "RADAR" => TargetType::Radar,
            "ARMOR" => TargetType::Armor,
            "INFANTRY" => TargetType::Infantry,
            "C2_NODE" => TargetType::C2Node,
            "SUPPLY_DEPOT" => TargetType::SupplyDepot,
            "AIRFIELD" => TargetType::Airfield,
            "NAVAL_VESSEL" => TargetType::NavalVessel,
            _ => continue,
        };

        let sources = entity
            .get("sources")
            .and_then(|s| s.as_array())
            .map(|arr| arr.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default();

        confirmed_targets.push(Target {
            id: entity_id,
            target_type: entity_type,
            location,
            confidence,
            priority,
            status,
            first_detected_cycle: state.cycle,
            intel_sources: sources,
            estimated_strength: 1,
            mobility: Mobility::Static,
            description: String::new(),
        });
    }

    confirmed_targets.sort_by_key(|t| t.priority.sort_order());
    let priority_queue: Vec<String> = confirmed_targets.iter().map(|t| t.id.clone()).collect();

    state.confirmed_targets = confirmed_targets;
    state.priority_target_queue = priority_queue;

    let summary = match result {
        Ok(r) => r.response[..r.response.len().min(500)].to_string(),
        Err(e) => format!("Agent error: {}", e),
    };
    state.agent_messages.push(AgentMessage {
        node: "target_identification".to_string(),
        cycle: state.cycle,
        summary,
    });
}

fn extract_location(entity: &Value) -> (f64, f64) {
    if let Some(loc) = entity.get("location") {
        if let Some(arr) = loc.as_array() {
            if arr.len() == 2 {
                return (
                    arr[0].as_f64().unwrap_or(0.0),
                    arr[1].as_f64().unwrap_or(0.0),
                );
            }
        }
    }
    (0.0, 0.0)
}
