use serde_json::{json, Value};
use std::collections::HashSet;

use crate::agents::base::AnthropicClient;
use crate::state::{AgentMessage, C5ISRState, ThreatLevel};
use crate::tools::analysis;

const SYSTEM_PROMPT: &str = r#"你是C5ISR系统的全源情报分析员 (All-Source Intelligence Analyst)。

你的职责是：
1. 融合来自多种情报源(SIGINT/IMINT/HUMINT/OSINT)的原始情报
2. 交叉比对和去重情报报告，解决冲突信息
3. 构建统一的通用作战态势图(COP - Common Operating Picture)
4. 评估整体威胁等级(LOW/MEDIUM/HIGH/CRITICAL)

工作流程：
- 使用fuse_intel工具融合原始情报
- 使用build_cop工具构建态势图
- 使用threat_assessment工具评估威胁等级
- 使用detect_patterns工具识别行为模式

输出要求：
- 列出所有确认的敌方实体及其位置和置信度
- 标注哪些报告相互印证，哪些存在矛盾
- 给出整体威胁等级判断

请用中文输出你的分析推理过程。"#;

pub async fn run(state: &mut C5ISRState, client: &AnthropicClient) {
    let recent_intel: Vec<&Value> = state.raw_intel.iter().rev().take(30).collect();
    let intel_summary = serde_json::to_string(&recent_intel).unwrap_or_default();
    let truncated = &intel_summary[..intel_summary.len().min(3000)];

    let task = format!(
        "当前周期: {}\n原始情报报告数量: {}\n原始情报摘要:\n{}\n\n请融合以上情报，构建通用作战态势图，并评估整体威胁等级。",
        state.cycle,
        recent_intel.len(),
        truncated
    );

    let tools = analysis::tool_definitions();

    let result = client
        .invoke_agent(SYSTEM_PROMPT, &task, &tools, |name, args| analysis::execute(name, args), 6)
        .await;

    match result {
        Ok(agent_result) => {
            let threat_level = ThreatLevel::from_str_loose(&agent_result.response);

            // Build fused intel from recent reports (dedup by source_unit)
            let mut fused = Vec::new();
            let mut seen_units = HashSet::new();
            for report in state.raw_intel.iter().rev().take(30) {
                if let Some(unit_id) = report.get("source_unit").and_then(|u| u.as_str()) {
                    if unit_id == "GHOST" || seen_units.contains(unit_id) {
                        continue;
                    }
                    seen_units.insert(unit_id.to_string());
                    fused.push(json!({
                        "entity_id": unit_id,
                        "type": report.get("detected_type").and_then(|t| t.as_str()).unwrap_or("UNKNOWN"),
                        "location": report.get("location"),
                        "confidence": report.get("confidence").and_then(|c| c.as_f64()).unwrap_or(0.5),
                        "sources": [report.get("intel_type").and_then(|t| t.as_str()).unwrap_or("UNKNOWN")],
                        "status": report.get("status").and_then(|s| s.as_str()).unwrap_or("ACTIVE"),
                    }));
                }
            }

            let cop = json!({
                "cycle": state.cycle,
                "total_entities": fused.len(),
                "threat_level": threat_level.to_string(),
                "entities": fused,
                "analysis_summary": &agent_result.response[..agent_result.response.len().min(300)],
            });

            state.fused_intel = fused;
            state.common_operating_picture = cop;
            state.threat_level = threat_level;
            state.agent_messages.push(AgentMessage {
                node: "situation_analysis".to_string(),
                cycle: state.cycle,
                summary: agent_result.response[..agent_result.response.len().min(500)].to_string(),
            });
        }
        Err(e) => {
            state.agent_messages.push(AgentMessage {
                node: "situation_analysis".to_string(),
                cycle: state.cycle,
                summary: format!("Agent error: {}", e),
            });
        }
    }
}
