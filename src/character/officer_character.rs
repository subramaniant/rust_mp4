use super::renderer::CharacterRenderer;
use crate::canvas::VectorCanvas;

pub struct OfficerCharacter;

impl CharacterRenderer for OfficerCharacter {
    fn draw_torso_details(
        &self,
        canvas: &mut VectorCanvas,
        cx: f32,
        torso_top_y: f32,
        bs: f32,
        dir: f32,
        shirt_color: [u8; 3],
    ) {
        let outline = ([30, 32, 40], 2.5 * bs);
        let gold = [235, 190, 65];
        let dark_trim = [
            shirt_color[0].saturating_sub(35),
            shirt_color[1].saturating_sub(35),
            shirt_color[2].saturating_sub(35),
        ];

        // White undershirt collar V at neckline
        canvas.fill_triangle(
            (cx + dir * 2.0 * bs, torso_top_y + 4.0 * bs),
            (cx + dir * 28.0 * bs, torso_top_y + 4.0 * bs),
            (cx + dir * 16.0 * bs, torso_top_y + 32.0 * bs),
            [245, 247, 250],
            Some(outline),
        );

        // Uniform necktie
        canvas.fill_triangle(
            (cx + dir * 11.0 * bs, torso_top_y + 10.0 * bs),
            (cx + dir * 21.0 * bs, torso_top_y + 10.0 * bs),
            (cx + dir * 16.0 * bs, torso_top_y + 68.0 * bs),
            [35, 40, 52],
            None,
        );

        // Shoulder epaulette strap
        canvas.fill_rounded_rect(
            cx - dir * 32.0 * bs - 18.0 * bs,
            torso_top_y + 10.0 * bs,
            36.0 * bs,
            10.0 * bs,
            4.0 * bs,
            dark_trim,
            255,
            Some(outline),
        );

        // Gold uniform shield badge on chest
        let badge_x = cx + dir * 34.0 * bs;
        let badge_y = torso_top_y + 42.0 * bs;
        canvas.fill_circle(badge_x, badge_y, 9.5 * bs, gold, Some(outline));
        canvas.fill_circle(badge_x, badge_y, 4.0 * bs, [255, 235, 145], None);

        // Utility belt & brass buckle across lower torso
        let belt_y = torso_top_y + 114.0 * bs;
        canvas.fill_rect(cx - 54.0 * bs, belt_y, 108.0 * bs, 14.0 * bs, [32, 35, 44]);
        canvas.fill_rounded_rect(
            cx + dir * 16.0 * bs - 10.0 * bs,
            belt_y - 2.0 * bs,
            20.0 * bs,
            18.0 * bs,
            3.0 * bs,
            gold,
            255,
            Some(outline),
        );
    }

    fn draw_head_details(
        &self,
        canvas: &mut VectorCanvas,
        head_cx: f32,
        head_y: f32,
        hs: f32,
        dir: f32,
    ) {
        let outline = ([30, 32, 40], 4.2 * hs);
        let cap_navy = [42, 52, 74];
        let gold = [235, 190, 65];

        // Peaked uniform cap crown
        canvas.fill_trapezoid(
            (head_cx - dir * 4.0 * hs, head_y - 96.0 * hs),
            156.0 * hs,
            126.0 * hs,
            36.0 * hs,
            cap_navy,
            Some(outline),
        );

        // Cap band
        canvas.fill_rect(
            head_cx - 66.0 * hs,
            head_y - 62.0 * hs,
            132.0 * hs,
            14.0 * hs,
            [28, 32, 42],
        );

        // Gold cap emblem
        canvas.fill_circle(
            head_cx + dir * 24.0 * hs,
            head_y - 74.0 * hs,
            9.0 * hs,
            gold,
            Some(([30, 32, 40], 2.5 * hs)),
        );

        // Glossy dark visor bill
        let visor_x = if dir > 0.0 {
            head_cx + 8.0 * hs
        } else {
            head_cx - 86.0 * hs
        };
        canvas.fill_rounded_rect(
            visor_x,
            head_y - 52.0 * hs,
            78.0 * hs,
            13.0 * hs,
            6.0 * hs,
            [25, 28, 35],
            255,
            Some(outline),
        );
    }
}
