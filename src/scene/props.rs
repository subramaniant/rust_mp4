use super::WIDTH;
use crate::canvas::VectorCanvas;

pub fn draw_moai_silhouette(
    canvas: &mut VectorCanvas,
    x: f32,
    base_y: f32,
    scale: f32,
    color: [u8; 3],
) {
    let w = 52.0 * scale;
    let h = 122.0 * scale;
    let top_y = base_y - h;
    let outline = ([45, 45, 50], 3.0 * scale);
    let shadow = [
        color[0].saturating_sub(28),
        color[1].saturating_sub(28),
        color[2].saturating_sub(28),
    ];

    // Stone Ahu platform base
    canvas.fill_rounded_rect(
        x - w * 0.85,
        base_y - 10.0 * scale,
        w * 1.7,
        14.0 * scale,
        3.0 * scale,
        shadow,
        255,
        Some(outline),
    );

    // Tapered stone torso & head
    canvas.fill_trapezoid(
        (x, top_y),
        w * 0.84,
        w * 1.08,
        h - 8.0 * scale,
        color,
        Some(outline),
    );

    // Heavy brow ridge
    canvas.fill_rounded_rect(
        x - w * 0.46,
        top_y + 18.0 * scale,
        w * 0.92,
        11.0 * scale,
        3.0 * scale,
        shadow,
        255,
        None,
    );

    // Carved eye sockets
    canvas.fill_circle(x - 11.0 * scale, top_y + 34.0 * scale, 5.0 * scale, shadow, None);
    canvas.fill_circle(x + 11.0 * scale, top_y + 34.0 * scale, 5.0 * scale, shadow, None);

    // Long sculpted nose & grim mouth
    canvas.fill_rounded_rect(
        x - 5.5 * scale,
        top_y + 24.0 * scale,
        11.0 * scale,
        34.0 * scale,
        3.0 * scale,
        shadow,
        255,
        None,
    );
    canvas.draw_line(
        x - 14.0 * scale,
        top_y + 68.0 * scale,
        x + 14.0 * scale,
        top_y + 68.0 * scale,
        3.0 * scale,
        shadow,
    );
}

pub fn draw_palm_tree(
    canvas: &mut VectorCanvas,
    x: f32,
    base_y: f32,
    scale: f32,
    lean_dir: f32,
    is_night: bool,
    t: f32,
) {
    let trunk_col = if is_night { [68, 52, 42] } else { [128, 92, 62] };
    let frond_col = if is_night { [32, 72, 46] } else { [54, 148, 72] };
    let frond_dark = if is_night { [24, 56, 36] } else { [42, 122, 58] };
    let coconut_col = if is_night { [48, 34, 24] } else { [88, 58, 34] };

    let sway = (t * 1.4).sin() * 6.0 * scale;
    let h = 210.0 * scale;

    // Curved trunk in 4 tapered segments
    let p0 = (x, base_y);
    let p1 = (x + lean_dir * 14.0 * scale + sway * 0.25, base_y - h * 0.33);
    let p2 = (x + lean_dir * 32.0 * scale + sway * 0.65, base_y - h * 0.68);
    let top = (x + lean_dir * 52.0 * scale + sway, base_y - h);

    canvas.draw_line(p0.0, p0.1, p1.0, p1.1, 18.0 * scale, trunk_col);
    canvas.draw_line(p1.0, p1.1, p2.0, p2.1, 15.0 * scale, trunk_col);
    canvas.draw_line(p2.0, p2.1, top.0, top.1, 12.0 * scale, trunk_col);

    // 6 arching palm fronds
    let fronds = [
        (-78.0, -14.0, -108.0, 22.0, frond_dark),
        (-62.0, -44.0, -92.0, -18.0, frond_col),
        (-16.0, -56.0, -34.0, -36.0, frond_col),
        (22.0, -54.0, 44.0, -32.0, frond_col),
        (66.0, -40.0, 96.0, -14.0, frond_col),
        (80.0, -10.0, 110.0, 26.0, frond_dark),
    ];

    for (mx, my, tx, ty, col) in fronds {
        let mid_x = top.0 + mx * scale + sway * 0.4;
        let mid_y = top.1 + my * scale;
        let tip_x = top.0 + tx * scale + sway * 0.8;
        let tip_y = top.1 + ty * scale + (t * 2.2).cos() * 3.0 * scale;

        canvas.draw_line(top.0, top.1, mid_x, mid_y, 9.5 * scale, col);
        canvas.draw_line(mid_x, mid_y, tip_x, tip_y, 6.5 * scale, col);
    }

    // Coconut cluster
    canvas.fill_circle(top.0 - 7.0 * scale, top.1 + 9.0 * scale, 7.0 * scale, coconut_col, None);
    canvas.fill_circle(top.0 + 7.0 * scale, top.1 + 9.0 * scale, 7.0 * scale, coconut_col, None);
    canvas.fill_circle(top.0, top.1 + 15.0 * scale, 6.5 * scale, coconut_col, None);
}

pub fn draw_seagull(
    canvas: &mut VectorCanvas,
    x: f32,
    y: f32,
    scale: f32,
    is_night: bool,
    t: f32,
    phase: f32,
) {
    let wing_col = if is_night { [180, 190, 210] } else { [250, 252, 255] };
    let drift_x = ((t * 18.0 + phase * 60.0) % (WIDTH as f32 + 120.0)) - 60.0;
    let bx = (x + drift_x) % (WIDTH as f32);
    let flap = (t * 5.2 + phase).sin() * 8.0 * scale;
    let by = y + (t * 2.0 + phase).cos() * 4.0 * scale;

    // Left and right gull wings
    canvas.draw_line(
        bx,
        by,
        bx - 14.0 * scale,
        by - 8.0 * scale + flap,
        3.2 * scale,
        wing_col,
    );
    canvas.draw_line(
        bx - 14.0 * scale,
        by - 8.0 * scale + flap,
        bx - 26.0 * scale,
        by - 2.0 * scale + flap * 1.4,
        2.4 * scale,
        wing_col,
    );

    canvas.draw_line(
        bx,
        by,
        bx + 14.0 * scale,
        by - 8.0 * scale + flap,
        3.2 * scale,
        wing_col,
    );
    canvas.draw_line(
        bx + 14.0 * scale,
        by - 8.0 * scale + flap,
        bx + 26.0 * scale,
        by - 2.0 * scale + flap * 1.4,
        2.4 * scale,
        wing_col,
    );
}

pub fn draw_wild_horse(
    canvas: &mut VectorCanvas,
    x: f32,
    base_y: f32,
    scale: f32,
    facing_right: bool,
    coat: [u8; 3],
    mane: [u8; 3],
    t: f32,
    phase: f32,
) {
    let dir = if facing_right { 1.0 } else { -1.0 };
    let body_w = 78.0 * scale;
    let body_h = 34.0 * scale;
    let leg_h = 38.0 * scale;
    let body_y = base_y - leg_h - body_h;
    let head_bob = ((t * 1.8 + phase).sin() * 5.0 * scale).max(0.0);
    let tail_sway = (t * 2.4 + phase).cos() * 7.0 * scale;

    // Four legs
    let leg_w = 6.5 * scale;
    for lx in [-26.0, -14.0, 16.0, 27.0] {
        canvas.fill_rounded_rect(
            x + lx * scale - leg_w * 0.5,
            base_y - leg_h - 4.0 * scale,
            leg_w,
            leg_h + 4.0 * scale,
            3.0 * scale,
            coat,
            255,
            None,
        );
    }

    // Swishing tail
    let tail_start_x = x - dir * (body_w * 0.46);
    let tail_start_y = body_y + 8.0 * scale;
    canvas.draw_line(
        tail_start_x,
        tail_start_y,
        tail_start_x - dir * 16.0 * scale + tail_sway,
        tail_start_y + 34.0 * scale,
        6.0 * scale,
        mane,
    );

    // Torso
    canvas.fill_rounded_rect(
        x - body_w * 0.5,
        body_y,
        body_w,
        body_h,
        15.0 * scale,
        coat,
        255,
        None,
    );

    // Neck & mane
    let neck_base_x = x + dir * (body_w * 0.34);
    let neck_base_y = body_y + 10.0 * scale;
    let head_x = neck_base_x + dir * 20.0 * scale;
    let head_y = body_y - 22.0 * scale + head_bob;
    canvas.draw_line(
        neck_base_x,
        neck_base_y,
        head_x,
        head_y + 6.0 * scale,
        18.0 * scale,
        coat,
    );
    canvas.draw_line(
        neck_base_x - dir * 6.0 * scale,
        neck_base_y - 4.0 * scale,
        head_x - dir * 7.0 * scale,
        head_y + 2.0 * scale,
        7.0 * scale,
        mane,
    );

    // Head, muzzle & ears
    canvas.fill_circle(head_x, head_y, 11.5 * scale, coat, None);
    let muzzle_x = head_x + dir * 15.0 * scale;
    let muzzle_y = head_y + 8.0 * scale;
    canvas.draw_line(
        head_x,
        head_y + 2.0 * scale,
        muzzle_x,
        muzzle_y,
        12.0 * scale,
        coat,
    );
    canvas.fill_circle(muzzle_x, muzzle_y, 6.0 * scale, coat, None);
    canvas.draw_line(
        head_x - dir * 2.0 * scale,
        head_y - 8.0 * scale,
        head_x - dir * 4.0 * scale,
        head_y - 18.0 * scale,
        4.0 * scale,
        coat,
    );
}

pub fn draw_sky_and_celestial(canvas: &mut VectorCanvas, is_night: bool, is_dusk: bool) {
    if is_night {
        canvas.fill_rect(0.0, 0.0, WIDTH as f32, 540.0, [22, 28, 54]);
        canvas.fill_circle(980.0, 115.0, 38.0, [245, 240, 195], None);
        for (sx, sy) in [
            (180.0, 85.0),
            (360.0, 130.0),
            (540.0, 70.0),
            (740.0, 110.0),
            (1140.0, 145.0),
        ] {
            canvas.fill_circle(sx, sy, 3.5, [255, 255, 220], None);
        }
    } else if is_dusk {
        canvas.fill_rect(0.0, 0.0, WIDTH as f32, 270.0, [85, 75, 120]);
        canvas.fill_rect(0.0, 270.0, WIDTH as f32, 270.0, [225, 130, 85]);
        canvas.fill_circle(640.0, 340.0, 56.0, [255, 190, 85], None);
    } else {
        canvas.fill_rect(0.0, 0.0, WIDTH as f32, 540.0, [145, 210, 250]);
        canvas.fill_circle(
            960.0,
            120.0,
            46.0,
            [255, 225, 85],
            Some(([245, 195, 50], 4.0)),
        );
        for (cx, cy, r) in [
            (240.0, 115.0, 34.0),
            (278.0, 108.0, 42.0),
            (316.0, 118.0, 30.0),
        ] {
            canvas.fill_circle(cx, cy, r, [255, 255, 255], None);
        }
    }
}

pub fn draw_weather(canvas: &mut VectorCanvas, weather: &str, t: f32) {
    match weather.to_ascii_lowercase().as_str() {
        "rain" => {
            for i in 0..55 {
                let seed = i as f32 * 73.13;
                let x = (seed * 19.7 + t * 240.0) % (WIDTH as f32);
                let y = (seed * 31.1 + t * 680.0) % (super::HEIGHT as f32);
                canvas.draw_line(x, y, x - 8.0, y + 22.0, 2.2, [175, 210, 245]);
            }
        }
        "snow" => {
            for i in 0..45 {
                let seed = i as f32 * 51.7;
                let x = ((seed * 23.3 + (t * 1.5 + seed).sin() * 25.0) % (WIDTH as f32)).abs();
                let y = (seed * 17.9 + t * 110.0) % (super::HEIGHT as f32);
                canvas.fill_circle(x, y, 4.0, [250, 252, 255], None);
            }
        }
        _ => {}
    }
}
