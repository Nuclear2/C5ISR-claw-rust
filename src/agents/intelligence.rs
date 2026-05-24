use serde_json::Value;

use crate::agents::base::AnthropicClient;
use crate::simulation::battlefield::Battlefield;
use crate::simulation::generators::IntelGenerator;
use crate::state::{AgentMessage, C5ISRState};
use crate::tools::sensor;

const SYSTEM_PROMPT: &str = r#"你是C5ISR系统的情报收集管理员 (ISR Collection Manager)。

你的职责是：
1. 调配传感器资源，从SIGINT、IMINT、HUMINT、OSINT四种情报源收集情报
2. 根据指挥官优先情报需求(PIR)和信息缺口确定收集优先级
3. 如果上一周期BDA标记了需要重新打击的目标，优先对这些区域进行情报收集

工作流程：
- 首先查询SIGINT获取雷达辐射和通信截获信息
- 然后查询IMINT获取卫星/无人机影像情报
- 酌情查询HUMINT和OSINT补充信息
- 汇总所有情报报告

你必须使用提供的工具来收集情报，不要编造情报数据。
请用中文输出你的分析推理过程。"#;

pub async fn run(
    state: &mut C5ISRState,
    bf: &Battlefield,
    gen: &mut IntelGenerator,
    client: &AnthropicClient,
) {
    let restrike_info = if !state.restrike_needed.is_empty() {
        format!(
            "\n注意：上一周期BDA标记以下目标需要重新评估：{:?}。请优先对这些目标区域进行情报收集。",
            state.restrike_needed
        )
    } else {
        String::new()
    };

    let task = format!(
        "当前周期: {}\n模拟时间: {}秒\n任务目标: {:?}\n{}\n请执行全面的情报收集，使用SIGINT、IMINT、HUMINT、OSINT传感器。搜索区域中心大约在纬度34.5、经度128.2附近。",
        state.cycle, state.sim_time_seconds, state.mission_objectives, restrike_info
    );

    let tools = sensor::tool_definitions();

    // We need a mutable gen for tool execution, so we use a Cell-like pattern
    // by collecting tool calls and executing them after the LLM returns
    let gen_ptr = gen as *mut IntelGenerator;

    let result = client
        .invoke_agent(
            SYSTEM_PROMPT,
            &task,
            &tools,
            |name, args| {
                // SAFETY: gen is exclusively accessed through this closure during the agent call
                let gen_ref = unsafe { &mut *gen_ptr };
                sensor::execute(name, args, bf, gen_ref)
            },
            6,
        )
        .await;

    match result {
        Ok(agent_result) => {
            // Extract intel from tool results
            let mut new_intel: Vec<Value> = Vec::new();
            for tr in &agent_result.tool_results {
                if let Ok(parsed) = serde_json::from_str::<Value>(&tr.result) {
                    if let Some(arr) = parsed.as_array() {
                        new_intel.extend(arr.iter().cloned());
                    } else {
                        new_intel.push(parsed);
                    }
                }
            }

            state.raw_intel.extend(new_intel);
            state.agent_messages.push(AgentMessage {
                node: "intelligence_collection".to_string(),
                cycle: state.cycle,
                summary: agent_result.response[..agent_result.response.len().min(500)].to_string(),
            });
        }
        Err(e) => {
            state.agent_messages.push(AgentMessage {
                node: "intelligence_collection".to_string(),
                cycle: state.cycle,
                summary: format!("Agent error: {}", e),
            });
        }
    }
}
