use uuid::Uuid;

use crate::agents::base::AnthropicClient;
use crate::models::{CollateralRisk, OrderStatus, StrikeOrder, WeaponStatus};
use crate::simulation::battlefield::Battlefield;
use crate::state::{AgentMessage, C5ISRState};
use crate::tools::planning;

const SYSTEM_PROMPT: &str = r#"你是C5ISR系统的打击规划官 (Strike Planner)。

你的职责是：
1. 为优先目标队列中的每个目标匹配最佳武器平台和弹药
2. 评估每种武器-目标配对的杀伤概率(Pk)
3. 在有限资源下优化武器分配
4. 制定打击计划（目标、武器、弹药、优先级、附带损伤风险）

决策原则：
- 优先使用Pk最高的武器-弹药组合
- 避免对单一目标过度分配资源
- 保留部分弹药用于后续周期
- CRITICAL目标必须分配武器

请用中文输出你的分析推理过程。"#;

pub async fn run(state: &mut C5ISRState, bf: &Battlefield, client: &AnthropicClient) {
    let mut targets_info = Vec::new();
    for t in state.confirmed_targets.iter().take(10) {
        targets_info.push(format!(
            "{}: {}, Priority={}, Location=({:.4}, {:.4}), Confidence={}",
            t.id, t.target_type, t.priority, t.location.0, t.location.1, t.confidence
        ));
    }

    let mut weapons_info = Vec::new();
    for wp in &state.available_weapons {
        let mun_str: Vec<String> = wp.munitions.iter().map(|m| format!("{} x{}", m.munition_type, m.quantity)).collect();
        weapons_info.push(format!(
            "{} ({}): {:?}, Status={}, Munitions=[{}], Range={}km",
            wp.id, wp.name, wp.weapon_type, wp.status, mun_str.join(", "), wp.range_km
        ));
    }

    let task = format!(
        "当前周期: {}\n优先目标队列: {:?}\n\n确认目标列表:\n{}\n\n可用武器平台:\n{}\n\n请为每个高优先级目标制定武器-目标配对方案，评估Pk，并制定打击计划。",
        state.cycle,
        state.priority_target_queue.iter().take(10).collect::<Vec<_>>(),
        targets_info.join("\n"),
        weapons_info.join("\n"),
    );

    let tools = planning::tool_definitions();

    let result = client
        .invoke_agent(SYSTEM_PROMPT, &task, &tools, |name, args| planning::execute(name, args, bf), 6)
        .await;

    // Generate strike orders for top priority targets
    let mut strike_plans = Vec::new();
    for target in state.confirmed_targets.iter().take(5) {
        if !matches!(target.priority, crate::models::target::Priority::Critical | crate::models::target::Priority::High) {
            continue;
        }

        // Find best weapon
        let mut best_weapon_id = None;
        let mut best_munition = None;
        let target_type_str = target.target_type.to_string();

        for wp in &state.available_weapons {
            if !matches!(wp.status, WeaponStatus::Ready | WeaponStatus::Tasked) {
                continue;
            }
            for m in &wp.munitions {
                if m.quantity > 0 && m.suitable_against.iter().any(|t| t == &target_type_str) {
                    best_weapon_id = Some(wp.id.clone());
                    best_munition = Some(m.munition_type.clone());
                    break;
                }
            }
            if best_weapon_id.is_some() {
                break;
            }
        }

        if let (Some(wid), Some(mun)) = (best_weapon_id, best_munition) {
            strike_plans.push(StrikeOrder {
                order_id: format!("ORD-{}", &Uuid::new_v4().to_string()[..6]),
                target_id: target.id.clone(),
                weapon_platform_id: wid,
                munition_type: mun,
                priority: target.priority.to_string(),
                time_on_target: state.sim_time_seconds + 300,
                status: OrderStatus::Planned,
                collateral_risk: CollateralRisk::Low,
            });
        }
    }

    state.strike_plans = strike_plans;

    let summary = match result {
        Ok(r) => r.response[..r.response.len().min(500)].to_string(),
        Err(e) => format!("Agent error: {}", e),
    };
    state.agent_messages.push(AgentMessage {
        node: "strike_planning".to_string(),
        cycle: state.cycle,
        summary,
    });
}
