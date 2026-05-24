use crate::state::C5ISRState;

const NODE_NAMES: &[(&str, &str)] = &[
    ("intelligence_collection", "情报收集"),
    ("situation_analysis", "态势分析"),
    ("target_identification", "目标识别"),
    ("strike_planning", "打击规划"),
    ("execution_control", "执行控制"),
    ("battle_damage_assessment", "毁伤评估"),
];

pub fn print_node_status(active_node: &str, state: &C5ISRState) {
    let hours = state.sim_time_seconds / 3600;
    let minutes = (state.sim_time_seconds % 3600) / 60;
    let secs = state.sim_time_seconds % 60;

    println!("┌──────────────────────────────────────────────────────────────┐");
    println!(
        "│  C5ISR 自主作战循环  │  周期: {}  │  仿真时间: {:02}:{:02}:{:02}  │",
        state.cycle, hours, minutes, secs
    );
    println!("├──────────────────────────────────────────────────────────────┤");

    // Node progress
    for (key, zh) in NODE_NAMES {
        if *key == active_node {
            println!("│  >>> {} <<<", zh);
        } else {
            println!("│      {}", zh);
        }
    }

    // COP summary
    println!("├──────────────────────────────────────────────────────────────┤");
    println!("│  威胁等级: {}  │  目标: {} 确认  │  计划: {} 个", state.threat_level, state.confirmed_targets.len(), state.strike_plans.len());

    // Targets
    if !state.confirmed_targets.is_empty() {
        println!("├──────────────────────────────────────────────────────────────┤");
        for t in state.confirmed_targets.iter().take(5) {
            println!(
                "│  {} {} {:>8} [{}] ({:.2}, {:.2})",
                t.id, t.target_type, t.priority.to_string(), t.status, t.location.0, t.location.1
            );
        }
    }

    // BDA
    if !state.damage_assessments.is_empty() {
        println!("├──────────────────────────────────────────────────────────────┤");
        for a in state.damage_assessments.iter().take(5) {
            let status = if a.physical_kill {
                "摧毁"
            } else if a.functional_kill {
                "功能杀伤"
            } else {
                "需重击"
            };
            println!("│  {}: {:.0}% 毁伤 | {}", a.target_id, a.damage_percentage * 100.0, status);
        }
        if !state.restrike_needed.is_empty() {
            println!("│  需重新打击: {:?}", state.restrike_needed);
        }
    }

    println!("└──────────────────────────────────────────────────────────────┘");
}

pub fn print_mission_summary(state: &C5ISRState) {
    println!("\n════════════════════════════════════════════════════════════════");
    println!("                    任务总结 MISSION SUMMARY");
    println!("════════════════════════════════════════════════════════════════");
    println!("  总周期数:     {}", state.cycle + 1);
    println!("  仿真时间:     {} 分钟", state.sim_time_seconds / 60);
    println!("  情报报告数:   {}", state.raw_intel.len());
    println!("  确认目标数:   {}", state.confirmed_targets.len());
    println!("  执行打击数:   {}", state.execution_log.len());
    println!("  毁伤评估数:   {}", state.damage_assessments.len());
    println!("  需重击目标:   {}", state.restrike_needed.len());
    println!(
        "  任务完成:     {}",
        if state.mission_complete { "是" } else { "否" }
    );

    if !state.damage_assessments.is_empty() {
        println!("\n  毁伤评估详情:");
        for a in &state.damage_assessments {
            let status = if a.physical_kill {
                "摧毁"
            } else if a.functional_kill {
                "功能杀伤"
            } else {
                "需重击"
            };
            println!(
                "    {}: {:.0}% 毁伤 | {} | 置信度 {:.0}%",
                a.target_id,
                a.damage_percentage * 100.0,
                status,
                a.confidence * 100.0
            );
        }
    }
    println!("════════════════════════════════════════════════════════════════");
}
