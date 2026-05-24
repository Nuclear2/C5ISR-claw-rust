use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TargetType {
    #[serde(rename = "SAM_SITE")]
    SamSite,
    #[serde(rename = "RADAR")]
    Radar,
    #[serde(rename = "ARMOR")]
    Armor,
    #[serde(rename = "INFANTRY")]
    Infantry,
    #[serde(rename = "C2_NODE")]
    C2Node,
    #[serde(rename = "SUPPLY_DEPOT")]
    SupplyDepot,
    #[serde(rename = "AIRFIELD")]
    Airfield,
    #[serde(rename = "NAVAL_VESSEL")]
    NavalVessel,
}

impl std::fmt::Display for TargetType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SamSite => write!(f, "SAM_SITE"),
            Self::Radar => write!(f, "RADAR"),
            Self::Armor => write!(f, "ARMOR"),
            Self::Infantry => write!(f, "INFANTRY"),
            Self::C2Node => write!(f, "C2_NODE"),
            Self::SupplyDepot => write!(f, "SUPPLY_DEPOT"),
            Self::Airfield => write!(f, "AIRFIELD"),
            Self::NavalVessel => write!(f, "NAVAL_VESSEL"),
        }
    }
}

impl TargetType {
    pub fn is_high_value(&self) -> bool {
        matches!(self, Self::SamSite | Self::Radar | Self::C2Node)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, PartialOrd)]
pub enum Priority {
    #[serde(rename = "CRITICAL")]
    Critical,
    #[serde(rename = "HIGH")]
    High,
    #[serde(rename = "MEDIUM")]
    Medium,
    #[serde(rename = "LOW")]
    Low,
}

impl Priority {
    pub fn sort_order(&self) -> u8 {
        match self {
            Self::Critical => 0,
            Self::High => 1,
            Self::Medium => 2,
            Self::Low => 3,
        }
    }
}

impl std::fmt::Display for Priority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Critical => write!(f, "CRITICAL"),
            Self::High => write!(f, "HIGH"),
            Self::Medium => write!(f, "MEDIUM"),
            Self::Low => write!(f, "LOW"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TargetStatus {
    #[serde(rename = "DETECTED")]
    Detected,
    #[serde(rename = "CONFIRMED")]
    Confirmed,
    #[serde(rename = "ENGAGED")]
    Engaged,
    #[serde(rename = "DESTROYED")]
    Destroyed,
    #[serde(rename = "RE_EVALUATE")]
    ReEvaluate,
}

impl std::fmt::Display for TargetStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Detected => write!(f, "DETECTED"),
            Self::Confirmed => write!(f, "CONFIRMED"),
            Self::Engaged => write!(f, "ENGAGED"),
            Self::Destroyed => write!(f, "DESTROYED"),
            Self::ReEvaluate => write!(f, "RE_EVALUATE"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Mobility {
    #[serde(rename = "STATIC")]
    Static,
    #[serde(rename = "MOBILE")]
    Mobile,
}

impl std::fmt::Display for Mobility {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Static => write!(f, "STATIC"),
            Self::Mobile => write!(f, "MOBILE"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Target {
    pub id: String,
    #[serde(rename = "type")]
    pub target_type: TargetType,
    pub location: (f64, f64),
    pub confidence: f64,
    pub priority: Priority,
    pub status: TargetStatus,
    pub first_detected_cycle: i32,
    pub intel_sources: Vec<String>,
    pub estimated_strength: i32,
    pub mobility: Mobility,
    pub description: String,
}

impl Default for Target {
    fn default() -> Self {
        Self {
            id: String::new(),
            target_type: TargetType::Radar,
            location: (0.0, 0.0),
            confidence: 0.5,
            priority: Priority::Medium,
            status: TargetStatus::Detected,
            first_detected_cycle: 0,
            intel_sources: Vec::new(),
            estimated_strength: 1,
            mobility: Mobility::Static,
            description: String::new(),
        }
    }
}
