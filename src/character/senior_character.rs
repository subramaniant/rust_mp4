use super::renderer::CharacterRenderer;
use crate::canvas::VectorCanvas;

pub struct SeniorCharacter;

impl CharacterRenderer for SeniorCharacter {
    fn draw_head_details(&self, canvas: &mut VectorCanvas, head_cx: f32, head_y: f32, hs: f32, dir: f32) {
        // Forehead wrinkles
        canvas.draw_line(
            head_cx + dir * 10.0 * hs,
            head_y - 40.0 * hs,
            head_cx + dir * 45.0 * hs,
            head_y - 42.0 * hs,
            2.4 * hs,
            [165, 130, 105],
        );
        canvas.draw_line(
            head_cx + dir * 14.0 * hs,
            head_y - 32.0 * hs,
            head_cx + dir * 42.0 * hs,
            head_y - 34.0 * hs,
            2.4 * hs,
            [165, 130, 105],
        );
    }
}
