use crate::models::{Action, AgeGroup, CharacterDef};

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Expression {
    Neutral,
    Happy,
    Excited,
    Angry,
    Sad,
    Surprised,
}

impl Expression {
    pub fn from_opt(s: Option<&str>) -> Self {
        match s.unwrap_or("neutral").to_ascii_lowercase().as_str() {
            "happy" => Self::Happy,
            "excited" => Self::Excited,
            "angry" => Self::Angry,
            "sad" => Self::Sad,
            "surprised" => Self::Surprised,
            _ => Self::Neutral,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Pose {
    Default,
    Pointing,
    Filming,
    Waving,
    Smoking,
    Aiming,
    Reading,
    Phone,
    Embrace,
}


impl Pose {
    pub fn from_opt(s: Option<&str>) -> Self {
        match s.unwrap_or("").to_ascii_lowercase().as_str() {
            "pointing" | "point" => Self::Pointing,
            "filming" | "camera" | "recording" => Self::Filming,
            "waving" | "wave" => Self::Waving,
            "smoking" | "smoke" => Self::Smoking,
            "aiming" | "gun" | "shooting" => Self::Aiming,
            "reading" | "book" => Self::Reading,
            "phone" | "calling" | "call" => Self::Phone,
            "embrace" | "hug" | "dance" | "kiss" => Self::Embrace,

            _ => Self::Default,
        }
    }
}

pub struct RenderContext<'a> {
    pub base_cx: f32,
    pub ground_y: f32,
    pub stage_width: f32,
    pub stage_scale: f32,
    pub default_facing_right: bool,
    pub char_def: Option<&'a CharacterDef>,
    pub age: AgeGroup,
    pub action: Action,
    pub pose: Pose,
    pub expression: Expression,
    pub t: f32,
    pub is_speaking: bool,
    pub mouth_open: f32,
    pub blink: bool,
}
