use crate::agents::base::AnthropicClient;
use crate::models::OrderStatus;
use crate::simulation::battlefield::Battlefield;
use crate::state::{AgentMessage, C5ISRState};
use crate::tools::execution as exec_tools;

const SYSTEM_PROMPT: &str = r#"你是C5ISR系统的执行控制官 (Execution Controller)。

你的职责是：
1. 审核打击计划并下达打击命令
2. 使用issue_order工具执行每个打击计划
3. 监控武器平台状态
4. 记录执行结果

工作流程：
- 审核每个打击计划的合理性
- 使用issue_order工具逐一执行打击命令
- 使用monitor_status工具检查武器平台状态
- 如发现异常，使用abort_mission工具中止任务

注意事项：
- 按优先级从高到低依次执行
- 确认武器平台状态为READY后再下达命令
- 记录每次打击的结果（命中/未命中/损伤情况）

请用中文输出你的执行过程和结果。"#;

pub async fn run(state: &mut C5ISRState, bf: &mut Battlefield, client: &AnthropicClient) {
    if state.strike_plans.is_empty() {
        state.active_orders = Vec::new();
        state.execution_log.push(format!("[Cycle {}] No strike plans to execute.", state.cycle));
        state.agent_messages.push(AgentMessage {
            node: "execution_control".to_string(),
            cycle: state.cycle,
            summary: "No strike plans available for execution.".to_string(),
        });
        return;
    }

    let plans_summary: Vec<String> = state.strike_plans.iter().map(|p| {
        format!("Order {}: {} -> {} using {} (Priority: {})", p.order_id, p.weapon_platform_id, p.target_id, p.munition_type, p.priority)
    }).collect();

    let task = format!(
        "当前周期: {}\n打击计划数量: {}\n\n打击计划:\n{}\n\n请逐一执行以上打击命令。对每个计划使用issue_order工具下达命令，然后使用monitor_status工具确认武器平台状态。",
        state.cycle, state.strike_plans.len(), plans_summary.join("\n")
    );

    let tools = exec_tools::tool_definitions();
    let bf_ptr = bf as *mut Battlefield;

    let result = client
        .invoke_agent(
            SYSTEM_PROMPT,
            &task,
            &tools,
            |name, args| {
                let bf_ref = unsafe { &mut *bf_ptr };
                exec_tools::execute(name, args, bf_ref)
            },
            6,
        )
        .await;

    // Mark all orders as complete
    let mut executed_orders = state.strike_plans.clone();
    for order in &mut executed_orders {
        order.status = OrderStatus::Complete;
    }

    let mut log_entries: Vec<String> = executed_orders.iter().map(|o| {
        format!("[Cycle {}] {}: {} -> {} ({}) - EXECUTED", state.cycle, o.order_id, o.weapon_platform_id, o.target_id, o.munition_type)
    }).collect();

    if let Ok(ref agent_result) = result {
        for tr in &agent_result.tool_results {
            if tr.tool == "issue_order" {
                let truncated = &tr.result[..tr.result.len().min(200)];
                log_entries.push(format!("[Cycle {}] RESULT: {}", state.cycle, truncated));
            }
        }
    }

    state.active_orders = executed_orders;
    state.execution_log.extend(log_entries);

    // Update sim time
    state.sim_time_seconds = bf.sim_time;

    let summary = match result {
        Ok(r) => r.response[..r.response.len().min(500)].to_string(),
        Err(e) => format!("Agent error: {}", e),
    };
    state.agent_messages.push(AgentMessage {
        node: "execution_control".to_string(),
        cycle: state.cycle,
        summary,
    });
}
