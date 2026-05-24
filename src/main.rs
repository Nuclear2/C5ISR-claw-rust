mod agents;
mod graph;
mod models;
mod simulation;
mod state;
mod tools;
mod ui;

use clap::Parser;

use agents::base::AnthropicClient;
use simulation::scenario::{create_simulation, load_scenario};
use state::C5ISRState;
use ui::dashboard;

#[derive(Parser, Debug)]
#[command(name = "c5isr-claw", about = "C5ISR Autonomous Agent System - Reconnaissance-Strike-BDA Loop")]
struct Args {
    /// Path to scenario JSON file
    #[arg(long)]
    scenario: Option<String>,

    /// Maximum number of cycles
    #[arg(long)]
    max_cycles: Option<i32>,

    /// Random seed for simulation
    #[arg(long, default_value_t = 42)]
    seed: u64,

    /// Disable dashboard, use plain logging
    #[arg(long)]
    no_dashboard: bool,

    /// Enable debug output
    #[arg(long)]
    debug: bool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    let args = Args::parse();

    // Check API key
    let api_key = std::env::var("ANTHROPIC_API_KEY").unwrap_or_default();
    if api_key.is_empty() {
        eprintln!("ERROR: ANTHROPIC_API_KEY not set.");
        eprintln!("Set it via: export ANTHROPIC_API_KEY='sk-ant-...'");
        std::process::exit(1);
    }

    // Load scenario
    println!("C5ISR 自主作战循环系统");
    println!("Autonomous Reconnaissance-Strike-BDA Loop\n");

    let scenario = load_scenario(args.scenario.as_deref())?;
    let name = scenario.get("name").and_then(|n| n.as_str()).unwrap_or("Unknown");
    let desc = scenario.get("description").and_then(|d| d.as_str()).unwrap_or("");
    let objectives: Vec<String> = scenario
        .get("mission_objectives")
        .and_then(|o| o.as_array())
        .map(|arr| arr.iter().filter_map(|v| v.as_str().map(String::from)).collect())
        .unwrap_or_default();

    println!("场景: {}", name);
    println!("描述: {}", desc);
    println!("任务目标: {}\n", objectives.join(", "));

    let max_cycles = args
        .max_cycles
        .or_else(|| scenario.get("max_cycles").and_then(|m| m.as_i64()).map(|m| m as i32))
        .unwrap_or(10);

    // Initialize simulation
    let (mut bf, mut gen) = create_simulation(&scenario, args.seed);
    println!(
        "战场初始化: {} 个敌方单位, {} 个武器平台",
        bf.units.len(),
        bf.weapons.len()
    );

    // Build initial state
    let available_weapons: Vec<_> = bf.weapons.values().cloned().collect();
    let mut state = C5ISRState {
        max_cycles,
        mission_objectives: objectives,
        scenario_name: name.to_string(),
        available_weapons,
        ..Default::default()
    };

    // Create LLM client
    let base_url = std::env::var("ANTHROPIC_BASE_URL")
        .unwrap_or_else(|_| "https://api.jiekou.ai/anthropic".to_string());
    let model = std::env::var("ANTHROPIC_MODEL")
        .unwrap_or_else(|_| "claude-opus-4-6".to_string());
    let client = AnthropicClient::new(api_key, base_url, model);

    println!("LangGraph 图编译完成: 6节点循环拓扑, 最大 {} 周期\n", max_cycles);
    println!("════════════════════════════════════════════════════════════════");
    println!("                    开始自主作战循环");
    println!("════════════════════════════════════════════════════════════════");

    let use_dashboard = !args.no_dashboard && !args.debug;

    // Run the loop
    graph::run_loop(&mut state, &mut bf, &mut gen, &client, use_dashboard).await;

    // Print mission summary
    dashboard::print_mission_summary(&state);

    Ok(())
}
