use super::renderer::CharacterRenderer;
use crate::canvas::VectorCanvas;

pub struct BabyCharacter;

impl CharacterRenderer for BabyCharacter {
    fn draw_torso_details(&self, canvas: &mut VectorCanvas, cx: f32, torso_top_y: f32, bs: f32, dir: f32, _shirt_color: [u8; 3],) {
        // Baby bib
        canvas.fill_ellipse(
            cx + dir * 14.0 * bs,
            torso_top_y + 52.0 * bs,
            30.0 * bs,
            24.0 * bs,
            [255, 255, 255],
            Some(([30, 32, 40], 3.0 * bs)),
        );
    }
}
