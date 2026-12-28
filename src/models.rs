use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;

#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    pub project: Option<serde_json::Value>,
    pub output: Option<OutputConfig>,
    pub input: Option<InputConfig>,
    pub settings: Option<SettingsConfig>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct OutputConfig {
    pub filename: Option<String>,
    pub format: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct InputConfig {
    pub source: Option<String>,
    pub directories: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SettingsConfig {
    pub quality: Option<f64>,
    pub duration: Option<u32>,
    pub compression: Option<bool>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SampleData {
    #[serde(default)]
    pub cast: HashMap<String, CharacterDef>,
    pub scenes: Vec<SceneItem>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct CharacterDef {
    pub name: Option<String>,
    pub age: Option<String>,
    pub shirt_color: Option<[u8; 3]>,
    pub hair_color: Option<[u8; 3]>,
    pub skin_color: Option<[u8; 3]>,
    pub hair_style: Option<String>,
    pub hat: Option<String>,
    pub glasses: Option<bool>,
    #[serde(alias = "gender", alias = "sex")]
    pub voice: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SceneItem {
    #[serde(default)]
    pub start: f32,
    #[serde(default)]
    pub end: f32,
    pub background: Option<String>,
    pub show_text: Option<bool>,
    pub action: Option<String>,
    #[serde(default)]
    pub cast: Vec<String>,
    pub dialogue: Vec<DialogueLine>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DialogueLine {
    pub speaker: String,
    #[serde(default)]
    pub start: f32,
    #[serde(default)]
    pub end: f32,
    pub text: String,
    pub expression: Option<String>,
    pub action: Option<String>,
    #[serde(skip)]
    pub mouth_envelope: Vec<f32>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AgeGroup {
    Baby,
    Kid,
    Teen,
    Adult,
    Old,
}

impl AgeGroup {
    pub fn from_str(s: Option<&str>) -> Self {
        match s.unwrap_or("adult").to_ascii_lowercase().as_str() {
            "baby" | "toddler" => Self::Baby,
            "kid" | "child" => Self::Kid,
            "teen" | "teenager" => Self::Teen,
            "old" | "senior" | "elder" => Self::Old,
            _ => Self::Adult,
        }
    }

    pub fn body_scale(self) -> f32 {
        match self {
            Self::Baby => 0.56,
            Self::Kid => 0.74,
            Self::Teen => 0.90,
            Self::Adult => 1.0,
            Self::Old => 0.94,
        }
    }

    pub fn head_ratio(self) -> f32 {
        match self {
            Self::Baby => 1.24,
            Self::Kid => 1.12,
            Self::Teen => 1.03,
            Self::Adult => 1.0,
            Self::Old => 1.0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Standing,
    Walking,
    Running,
    Sitting,
}

impl Action {
    pub fn from_str(s: Option<&str>) -> Self {
        match s.unwrap_or("standing").to_ascii_lowercase().as_str() {
            "walking" | "walk" => Self::Walking,
            "running" | "run" => Self::Running,
            "sitting" | "sit" | "seating" | "seat" => Self::Sitting,
            _ => Self::Standing,
        }
    }
}

pub fn read_json<T: for<'de> Deserialize<'de>>(path: &str) -> Result<T, String> {
    let file = File::open(path).map_err(|e| format!("Failed to open {path}: {e}"))?;
    let reader = BufReader::new(file);
    serde_json::from_reader(reader).map_err(|e| format!("Invalid JSON in {path}: {e}"))
}
