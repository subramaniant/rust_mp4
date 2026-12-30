use crate::canvas::VectorCanvas;

pub fn draw_chair(canvas: &mut VectorCanvas, cx: f32, ground_y: f32, bs: f32, dir: f32) {
    let wood = [145, 92, 52];
    let outline = ([30, 32, 40], 4.0 * bs);
    let seat_y = ground_y - 95.0 * bs;
    let back_x = cx - dir * 56.0 * bs;

    canvas.fill_rounded_rect(
        back_x - 10.0 * bs,
        seat_y - 115.0 * bs,
        20.0 * bs,
        125.0 * bs,
        8.0 * bs,
        wood,
        255,
        Some(outline),
    );
    canvas.fill_rect(cx - 46.0 * bs, seat_y + 10.0 * bs, 14.0 * bs, 85.0 * bs, wood);
    canvas.fill_rect(cx + 32.0 * bs, seat_y + 10.0 * bs, 14.0 * bs, 85.0 * bs, wood);
    canvas.fill_rounded_rect(
        cx - 62.0 * bs,
        seat_y,
        124.0 * bs,
        18.0 * bs,
        8.0 * bs,
        [175, 115, 65],
        255,
        Some(outline),
    );
}

pub fn draw_super8_camera(
    canvas: &mut VectorCanvas,
    hand_x: f32,
    hand_y: f32,
    bs: f32,
    dir: f32,
    t: f32,
) {
    let outline = ([25, 28, 35], 3.2 * bs);
    let body_w = 46.0 * bs;
    let body_h = 34.0 * bs;
    let body_left = if dir > 0.0 {
        hand_x - 10.0 * bs
    } else {
        hand_x - body_w + 10.0 * bs
    };
    let body_top = hand_y - body_h * 0.65;

    canvas.fill_circle(
        body_left + body_w * 0.45,
        body_top - 10.0 * bs,
        13.0 * bs,
        [55, 60, 72],
        Some(outline),
    );
    canvas.fill_rounded_rect(
        body_left,
        body_top,
        body_w,
        body_h,
        6.0 * bs,
        [45, 50, 60],
        255,
        Some(outline),
    );
    let lens_x = if dir > 0.0 {
        body_left + body_w
    } else {
        body_left - 18.0 * bs
    };
    canvas.fill_rounded_rect(
        lens_x,
        body_top + 8.0 * bs,
        18.0 * bs,
        16.0 * bs,
        3.0 * bs,
        [75, 82, 95],
        255,
        Some(outline),
    );
    if (t * 3.0).sin() > 0.0 {
        canvas.fill_circle(
            body_left + body_w * 0.5,
            body_top + 10.0 * bs,
            3.5 * bs,
            [235, 55, 55],
            None,
        );
    }
}

pub fn draw_pistol(canvas: &mut VectorCanvas, hand_x: f32, hand_y: f32, bs: f32, dir: f32) {
    let outline = ([25, 28, 35], 3.0 * bs);
    let barrel_w = 34.0 * bs;
    let barrel_x = if dir > 0.0 {
        hand_x
    } else {
        hand_x - barrel_w
    };
    canvas.fill_rounded_rect(
        barrel_x,
        hand_y - 11.0 * bs,
        barrel_w,
        10.0 * bs,
        3.0 * bs,
        [48, 52, 62],
        255,
        Some(outline),
    );
}

pub fn draw_cigarette(
    canvas: &mut VectorCanvas,
    hand_x: f32,
    hand_y: f32,
    bs: f32,
    dir: f32,
    t: f32,
) {
    let tip_x = hand_x + dir * 24.0 * bs;
    let tip_y = hand_y - 8.0 * bs;
    canvas.draw_line(hand_x, hand_y - 2.0 * bs, tip_x, tip_y, 3.6 * bs, [245, 245, 240]);
    canvas.fill_circle(tip_x, tip_y, 2.4 * bs, [245, 105, 45], None);

    let drift = (t * 2.5).sin() * 5.0 * bs;
    canvas.fill_circle(tip_x + drift, tip_y - 14.0 * bs, 3.5 * bs, [225, 230, 238], None);
    canvas.fill_circle(tip_x - drift * 0.8, tip_y - 26.0 * bs, 5.0 * bs, [225, 230, 238], None);
}

pub fn draw_book(canvas: &mut VectorCanvas, hand_x: f32, hand_y: f32, bs: f32, dir: f32) {
    let outline = ([30, 32, 40], 3.0 * bs);
    let cover_w = 48.0 * bs;
    let cover_h = 34.0 * bs;
    let left = if dir > 0.0 {
        hand_x - 8.0 * bs
    } else {
        hand_x - cover_w + 8.0 * bs
    };
    let top = hand_y - cover_h * 0.75;

    // Hardcover backing
    canvas.fill_rounded_rect(
        left - 3.0 * bs,
        top - 2.0 * bs,
        cover_w + 6.0 * bs,
        cover_h + 5.0 * bs,
        5.0 * bs,
        [155, 58, 52],
        255,
        Some(outline),
    );
    // Open white pages
    canvas.fill_rounded_rect(
        left,
        top,
        cover_w,
        cover_h,
        4.0 * bs,
        [250, 248, 240],
        255,
        Some(outline),
    );
    // Center spine crease
    let mid_x = left + cover_w * 0.5;
    canvas.draw_line(
        mid_x,
        top + 2.0 * bs,
        mid_x,
        top + cover_h - 2.0 * bs,
        2.5 * bs,
        [185, 180, 170],
    );
}

pub fn draw_phone_handset(canvas: &mut VectorCanvas, hand_x: f32, hand_y: f32, bs: f32, dir: f32) {
    let outline = ([25, 28, 35], 3.0 * bs);
    let phone_col = [42, 46, 56];

    let ear_x = hand_x - dir * 6.0 * bs;
    let ear_y = hand_y - 24.0 * bs;
    let mouth_x = hand_x + dir * 12.0 * bs;
    let mouth_y = hand_y + 18.0 * bs;

    // Curved handle grip
    canvas.draw_line(ear_x, ear_y, mouth_x, mouth_y, 9.0 * bs, phone_col);
    // Earpiece & mouthpiece caps
    canvas.fill_circle(ear_x, ear_y, 8.5 * bs, phone_col, Some(outline));
    canvas.fill_circle(mouth_x, mouth_y, 8.5 * bs, phone_col, Some(outline));
}
