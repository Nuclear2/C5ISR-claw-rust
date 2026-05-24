use crate::agents::{intelligence, situation, targeting, strike, execution, bda};
use crate::agents::base::AnthropicClient;
use crate::simulation::battlefield::Battlefield;
use crate::simulation::generators::IntelGenerator;
use crate::state::C5ISRState;
use crate::ui::dashboard;

/// Run the 6-node reconnaissance-strike-BDA loop.
pub async fn run_loop(
    state: &mut C5ISRState,
    bf: &mut Battlefield,
    gen: &mut IntelGenerator,
    client: &AnthropicClient,
    use_dashboard: bool,
) {
    loop {
        let nodes = [
            "intelligence_collection",
            "situation_analysis",
            "target_identification",
            "strike_planning",
            "execution_control",
            "battle_damage_assessment",
        ];

        // Node 1: Intelligence Collection
        if use_dashboard {
            dashboard::print_node_status(nodes[0], state);
        }
        intelligence::run(state, bf, gen, client).await;
        if !use_dashboard {
            print_plain_update(nodes[0], state);
        }

        // Node 2: Situation Analysis
        if use_dashboard {
            dashboard::print_node_status(nodes[1], state);
        }
        situation::run(state, client).await;
        if !use_dashboard {
            print_plain_update(nodes[1], state);
        }

        // Node 3: Target Identification
        if use_dashboard {
            dashboard::print_node_status(nodes[2], state);
        }
        targeting::run(state, bf, client).await;
        if !use_dashboard {
            print_plain_update(nodes[2], state);
        }

        // Node 4: Strike Planning
        if use_dashboard {
            dashboard::print_node_status(nodes[3], state);
        }
        strike::run(state, bf, client).await;
        if !use_dashboard {
            print_plain_update(nodes[3], state);
        }

        // Node 5: Execution Control
        if use_dashboard {
            dashboard::print_node_status(nodes[4], state);
        }
        execution::run(state, bf, client).await;
        if !use_dashboard {
            print_plain_update(nodes[4], state);
        }

        // Node 6: Battle Damage Assessment
        if use_dashboard {
            dashboard::print_node_status(nodes[5], state);
        }
        bda::run(state, bf, gen, client).await;
        if !use_dashboard {
            print_plain_update(nodes[5], state);
        }

        // Check termination
        if state.mission_complete || state.cycle >= state.max_cycles {
            break;
        }
        state.cycle += 1;
        println!("\n--- 进入周期 {} ---\n", state.cycle);
    }
}

fn print_plain_update(node: &str, state: &C5ISRState) {
    let zh = match node {
        "intelligence_collection" => "情报收集",
        "situation_analysis" => "态势分析",
        "target_identification" => "目标识别",
        "strike_planning" => "打击规划",
        "execution_control" => "执行控制",
        "battle_damage_assessment" => "毁伤评估",
        _ => node,
    };
    println!("\n>>> 节点: {} <<<", zh);

    if let Some(msg) = state.agent_messages.last() {
        if msg.node == node {
            let summary = &msg.summary[..msg.summary.len().min(300)];
            println!("  {}", summary);
        }
    }

    match node {
        "situation_analysis" => println!("  威胁等级: {}", state.threat_level),
        "target_identification" => println!("  确认目标: {} 个", state.confirmed_targets.len()),
        "strike_planning" => println!("  打击计划: {} 个", state.strike_plans.len()),
        "execution_control" => {
            for log in state.execution_log.iter().rev().take(3) {
                println!("  {}", log);
            }
        }
        "battle_damage_assessment" => {
            for a in &state.damage_assessments {
                println!("  BDA {}: {:.0}% 毁伤", a.target_id, a.damage_percentage * 100.0);
            }
            if !state.restrike_needed.is_empty() {
                println!("  需重击: {:?}", state.restrike_needed);
            }
            if state.mission_complete {
                println!("  >>> 任务完成! <<<");
            }
        }
        _ => {}
    }
}
