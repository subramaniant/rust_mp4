mod adult_character;
mod baby;
mod boy_character;
mod girl_character;
mod officer_character;
mod parts;
mod props;
mod renderer;
mod senior_character;
mod types;

use adult_character::AdultCharacter;
use baby::BabyCharacter;
use boy_character::BoyCharacter;
use crate::canvas::VectorCanvas;
use crate::models::{Action, AgeGroup, CharacterDef};
use girl_character::GirlCharacter;
use officer_character::OfficerCharacter;
use renderer::CharacterRenderer;
use senior_character::SeniorCharacter;
use types::{Expression, Pose, RenderContext};

static BABY_RENDERER: BabyCharacter = BabyCharacter;
static BOY_RENDERER: BoyCharacter = BoyCharacter;
static GIRL_RENDERER: GirlCharacter = GirlCharacter;
static ADULT_RENDERER: AdultCharacter = AdultCharacter;
static SENIOR_RENDERER: SeniorCharacter = SeniorCharacter;
static OFFICER_RENDERER: OfficerCharacter = OfficerCharacter;

fn create_character_renderer(
    age: AgeGroup,
    char_def: Option<&CharacterDef>,
) -> &'static dyn CharacterRenderer {
    if let Some(role) = char_def.and_then(|c| c.role.as_deref()) {
        match role.to_ascii_lowercase().as_str() {
            "officer" | "police" | "soldier" | "agent" | "conductor" | "guard" => {
                return &OFFICER_RENDERER;
            }
            _ => {}
        }
    }

    let is_female = char_def
        .and_then(|c| c.voice.as_deref())
        .map(|v| v.eq_ignore_ascii_case("female"))
        .unwrap_or(false);

    match age {
        AgeGroup::Baby => &BABY_RENDERER,
        AgeGroup::Kid if is_female => &GIRL_RENDERER,
        AgeGroup::Kid => &BOY_RENDERER,
        AgeGroup::Old => &SENIOR_RENDERER,
        AgeGroup::Teen | AgeGroup::Adult => &ADULT_RENDERER,
    }
}

pub fn draw_character(
    canvas: &mut VectorCanvas,
    base_cx: f32,
    ground_y: f32,
    stage_width: f32,
    stage_scale: f32,
    default_facing_right: bool,
    char_def: Option<&CharacterDef>,
    action: Action,
    raw_action: Option<&str>,
    t: f32,
    is_speaking: bool,
    mouth_open: f32,
    blink: bool,
    expression: Option<&str>,
) {
    let age = AgeGroup::from_str(char_def.and_then(|c| c.age.as_deref()));
    let renderer = create_character_renderer(age, char_def);

    let ctx = RenderContext {
        base_cx,
        ground_y,
        stage_width,
        stage_scale,
        default_facing_right,
        char_def,
        age,
        action,
        pose: Pose::from_opt(raw_action),
        expression: if is_speaking {
            Expression::from_opt(expression)
        } else {
            Expression::Neutral
        },
        t,
        is_speaking,
        mouth_open,
        blink,
    };

    renderer.render(canvas, &ctx);
}
