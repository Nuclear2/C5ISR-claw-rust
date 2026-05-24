use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{DamageAssessment, StrikeOrder, Target, WeaponPlatform};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ThreatLevel {
    LOW,
    MEDIUM,
    HIGH,
    CRITICAL,
}

impl std::fmt::Display for ThreatLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LOW => write!(f, "LOW"),
            Self::MEDIUM => write!(f, "MEDIUM"),
            Self::HIGH => write!(f, "HIGH"),
            Self::CRITICAL => write!(f, "CRITICAL"),
        }
    }
}

impl ThreatLevel {
    pub fn from_str_loose(s: &str) -> Self {
        let upper = s.to_uppercase();
        if upper.contains("CRITICAL") {
            Self::CRITICAL
        } else if upper.contains("HIGH") {
            Self::HIGH
        } else if upper.contains("MEDIUM") {
            Self::MEDIUM
        } else {
            Self::LOW
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentMessage {
    pub node: String,
    pub cycle: i32,
    pub summary: String,
}

/// Master state flowing through the 6-node reconnaissance-strike-BDA loop.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct C5ISRState {
    // --- Simulation metadata ---
    pub cycle: i32,
    pub sim_time_seconds: i32,
    pub mission_complete: bool,
    pub max_cycles: i32,
    pub mission_objectives: Vec<String>,
    pub scenario_name: String,

    // --- Node 1: Intelligence Collection (accumulates) ---
    pub raw_intel: Vec<Value>,
    pub sensor_status: serde_json::Map<String, Value>,

    // --- Node 2: Situation Analysis (overwritten) ---
    pub fused_intel: Vec<Value>,
    pub common_operating_picture: Value,
    pub threat_level: ThreatLevel,

    // --- Node 3: Target Identification (overwritten) ---
    pub confirmed_targets: Vec<Target>,
    pub priority_target_queue: Vec<String>,

    // --- Node 4: Strike Planning (overwritten) ---
    pub available_weapons: Vec<WeaponPlatform>,
    pub strike_plans: Vec<StrikeOrder>,

    // --- Node 5: Execution Control ---
    pub active_orders: Vec<StrikeOrder>,
    pub execution_log: Vec<String>, // accumulates

    // --- Node 6: BDA ---
    pub damage_assessments: Vec<DamageAssessment>,
    pub restrike_needed: Vec<String>,

    // --- Agent reasoning trace (accumulates) ---
    pub agent_messages: Vec<AgentMessage>,
}

impl Default for C5ISRState {
    fn default() -> Self {
        Self {
            cycle: 0,
            sim_time_seconds: 0,
            mission_complete: false,
            max_cycles: 10,
            mission_objectives: Vec::new(),
            scenario_name: String::new(),
            raw_intel: Vec::new(),
            sensor_status: serde_json::Map::new(),
            fused_intel: Vec::new(),
            common_operating_picture: Value::Null,
            threat_level: ThreatLevel::LOW,
            confirmed_targets: Vec::new(),
            priority_target_queue: Vec::new(),
            available_weapons: Vec::new(),
            strike_plans: Vec::new(),
            active_orders: Vec::new(),
            execution_log: Vec::new(),
            damage_assessments: Vec::new(),
            restrike_needed: Vec::new(),
            agent_messages: Vec::new(),
        }
    }
}
