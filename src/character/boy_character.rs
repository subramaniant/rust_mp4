use super::renderer::CharacterRenderer;
use crate::canvas::VectorCanvas;

pub struct BoyCharacter;

impl CharacterRenderer for BoyCharacter {
    fn draw_torso_details(&self, canvas: &mut VectorCanvas, cx: f32, torso_top_y: f32, bs: f32, dir: f32, _shirt_color: [u8; 3],) {
        // Subtle shirt pocket accent
        canvas.fill_rounded_rect(
            cx + dir * 18.0 * bs,
            torso_top_y + 42.0 * bs,
            20.0 * bs,
            22.0 * bs,
            4.0 * bs,
            [255, 255, 255],
            70,
            None,
        );
    }
}
