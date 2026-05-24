use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AssessmentSource {
    IMINT,
    SIGINT,
    HUMINT,
    ESTIMATED,
}

impl std::fmt::Display for AssessmentSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IMINT => write!(f, "IMINT"),
            Self::SIGINT => write!(f, "SIGINT"),
            Self::HUMINT => write!(f, "HUMINT"),
            Self::ESTIMATED => write!(f, "ESTIMATED"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DamageAssessment {
    pub target_id: String,
    pub order_id: String,
    pub cycle: i32,
    pub damage_percentage: f64,
    pub functional_kill: bool,
    pub physical_kill: bool,
    pub restrike_recommended: bool,
    pub confidence: f64,
    pub assessment_source: AssessmentSource,
    pub notes: String,
}
