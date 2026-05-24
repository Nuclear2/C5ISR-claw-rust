use crate::agents::base::AnthropicClient;
use crate::models::bda::{AssessmentSource, DamageAssessment};
use crate::simulation::battlefield::Battlefield;
use crate::simulation::generators::IntelGenerator;
use crate::state::{AgentMessage, C5ISRState};
use crate::tools::bda as bda_tools;

const SYSTEM_PROMPT: &str = r#"你是C5ISR系统的毁伤评估官 (Battle Damage Assessment Officer)。

你的职责是：
1. 对每个被打击的目标进行毁伤评估
2. 使用assess_damage工具获取打击后情报
3. 使用compare_before_after工具对比打击前后状态
4. 使用restrike_decision工具决定是否需要重新打击
5. 使用check_mission_objectives工具评估任务目标完成情况

如果所有关键目标已被摧毁或存活目标数≤2，可以判定任务完成。

请用中文输出你的评估过程和结论。"#;

pub async fn run(
    state: &mut C5ISRState,
    bf: &Battlefield,
    gen: &mut IntelGenerator,
    client: &AnthropicClient,
) {
    if state.active_orders.is_empty() {
        state.damage_assessments = Vec::new();
        state.restrike_needed = Vec::new();
        state.agent_messages.push(AgentMessage {
            node: "battle_damage_assessment".to_string(),
            cycle: state.cycle,
            summary: "No strikes to assess.".to_string(),
        });
        return;
    }

    let orders_summary: Vec<String> = state.active_orders.iter().map(|o| {
        format!("Order {}: target={}, weapon={}", o.order_id, o.target_id, o.weapon_platform_id)
    }).collect();

    let target_ids: Vec<String> = state.active_orders.iter().map(|o| o.target_id.clone()).collect();
    let unique_targets: std::collections::HashSet<_> = target_ids.iter().cloned().collect();

    let task = format!(
        "当前周期: {}\n已执行打击数: {}\n目标ID列表: {:?}\n任务目标: {:?}\n\n已执行的打击:\n{}\n\n请对每个被打击目标使用assess_damage工具进行毁伤评估，使用compare_before_after对比打击前后状态，使用restrike_decision判断是否需要重新打击，最后使用check_mission_objectives评估任务目标完成情况。",
        state.cycle, state.active_orders.len(), unique_targets, state.mission_objectives, orders_summary.join("\n")
    );

    let tools = bda_tools::tool_definitions();
    let gen_ptr = gen as *mut IntelGenerator;

    let result = client
        .invoke_agent(
            SYSTEM_PROMPT,
            &task,
            &tools,
            |name, args| {
                let gen_ref = unsafe { &mut *gen_ptr };
                bda_tools::execute(name, args, bf, gen_ref)
            },
            6,
        )
        .await;

    let mut assessments = Vec::new();
    let mut restrike_list = Vec::new();
    let mut mission_complete = false;

    if let Ok(ref agent_result) = result {
        for tr in &agent_result.tool_results {
            match tr.tool.as_str() {
                "assess_damage" => {
                    let target_id = tr.args.get("target_id").and_then(|s| s.as_str()).unwrap_or("").to_string();

                    // Parse damage from result text
                    let mut damage_pct = 0.0;
                    let mut func_kill = false;
                    let mut phys_kill = false;

                    if let Some(pos) = tr.result.find("Damage:") {
                        let after = &tr.result[pos + 7..];
                        if let Some(end) = after.find('\n') {
                            let damage_str = after[..end].trim();
                            if let Some(pct_str) = damage_str.strip_suffix('%') {
                                damage_pct = pct_str.parse::<f64>().unwrap_or(0.0) / 100.0;
                            }
                        }
                    }
                    if tr.result.contains("Functional Kill: true") {
                        func_kill = true;
                    }
                    if tr.result.contains("Physical Kill: true") {
                        phys_kill = true;
                    }

                    let order_id = state.active_orders.iter()
                        .find(|o| o.target_id == target_id)
                        .map(|o| o.order_id.clone())
                        .unwrap_or_default();

                    let restrike_rec = !func_kill && damage_pct < 0.7;
                    if restrike_rec && !restrike_list.contains(&target_id) {
                        restrike_list.push(target_id.clone());
                    }

                    assessments.push(DamageAssessment {
                        target_id,
                        order_id,
                        cycle: state.cycle,
                        damage_percentage: damage_pct,
                        functional_kill: func_kill,
                        physical_kill: phys_kill,
                        restrike_recommended: restrike_rec,
                        confidence: 0.8,
                        assessment_source: AssessmentSource::IMINT,
                        notes: tr.result[..tr.result.len().min(200)].to_string(),
                    });
                }
                "restrike_decision" => {
                    if tr.result.contains("RESTRIKE RECOMMENDED") {
                        if let Some(tid) = tr.args.get("target_id").and_then(|s| s.as_str()) {
                            if !restrike_list.contains(&tid.to_string()) {
                                restrike_list.push(tid.to_string());
                            }
                        }
                    }
                }
                "check_mission_objectives" => {
                    if tr.result.contains("OBJECTIVES MET") {
                        mission_complete = true;
                    }
                }
                _ => {}
            }
        }
    }

    if state.cycle >= state.max_cycles - 1 {
        mission_complete = true;
    }

    state.damage_assessments = assessments;
    state.restrike_needed = restrike_list;
    if mission_complete {
        state.mission_complete = true;
    }

    let summary = match result {
        Ok(r) => r.response[..r.response.len().min(500)].to_string(),
        Err(e) => format!("Agent error: {}", e),
    };
    state.agent_messages.push(AgentMessage {
        node: "battle_damage_assessment".to_string(),
        cycle: state.cycle,
        summary,
    });
}
