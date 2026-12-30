use super::renderer::CharacterRenderer;
use crate::canvas::VectorCanvas;

pub struct GirlCharacter;

impl CharacterRenderer for GirlCharacter {
    fn draw_torso_details(
        &self,
        canvas: &mut VectorCanvas,
        cx: f32,
        torso_top_y: f32,
        bs: f32,
        dir: f32,
        _shirt_color: [u8; 3],
    ) {
        let outline = ([30, 32, 40], 4.2 * bs);

        // Rounded white Peter Pan collar at neckline
        canvas.fill_ellipse(
            cx + dir * 8.0 * bs,
            torso_top_y + 16.0 * bs,
            26.0 * bs,
            10.0 * bs,
            [255, 255, 255],
            Some(([30, 32, 40], 2.5 * bs)),
        );

        // Dress buttons down the front
        for by in [44.0, 68.0, 92.0] {
            canvas.fill_circle(
                cx + dir * 24.0 * bs,
                torso_top_y + by * bs,
                4.2 * bs,
                [255, 255, 255],
                None,
            );
        }

        // Flared trapezoid skirt matching the exact dress/shirt color
        let skirt_top_y = torso_top_y + 108.0 * bs;
        canvas.fill_trapezoid(
            (cx, skirt_top_y),
            106.0 * bs,
            148.0 * bs,
            44.0 * bs,
            _shirt_color,
            Some(outline),
        );
    }
}
