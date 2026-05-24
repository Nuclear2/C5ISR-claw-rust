use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum WeaponType {
    #[serde(rename = "AIRCRAFT")]
    Aircraft,
    #[serde(rename = "MISSILE")]
    Missile,
    #[serde(rename = "ARTILLERY")]
    Artillery,
    #[serde(rename = "NAVAL_FIRE")]
    NavalFire,
    #[serde(rename = "CYBER")]
    Cyber,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum WeaponStatus {
    #[serde(rename = "READY")]
    Ready,
    #[serde(rename = "TASKED")]
    Tasked,
    #[serde(rename = "IN_TRANSIT")]
    InTransit,
    #[serde(rename = "WINCHESTER")]
    Winchester,
    #[serde(rename = "RTB")]
    Rtb,
}

impl std::fmt::Display for WeaponStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ready => write!(f, "READY"),
            Self::Tasked => write!(f, "TASKED"),
            Self::InTransit => write!(f, "IN_TRANSIT"),
            Self::Winchester => write!(f, "WINCHESTER"),
            Self::Rtb => write!(f, "RTB"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Munition {
    #[serde(rename = "type")]
    pub munition_type: String,
    pub quantity: i32,
    pub cep_meters: f64,
    pub suitable_against: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeaponPlatform {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub weapon_type: WeaponType,
    pub munitions: Vec<Munition>,
    pub location: (f64, f64),
    pub status: WeaponStatus,
    pub range_km: f64,
    pub sortie_time_minutes: i32,
}
