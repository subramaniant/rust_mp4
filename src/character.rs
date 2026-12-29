use crate::canvas::VectorCanvas;
use crate::models::{Action, AgeGroup, CharacterDef};
use tiny_skia::{PathBuilder, Transform};

fn draw_chair(canvas: &mut VectorCanvas, cx: f32, ground_y: f32, bs: f32, dir: f32) {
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

fn draw_hair(
    canvas: &mut VectorCanvas,
    cx: f32,
    head_y: f32,
    hs: f32,
    dir: f32,
    hair_color: [u8; 3],
    skin_color: [u8; 3],
    style: &str,
    age: AgeGroup,
) {
    let stroke_w = 4.8 * hs;
    let outline = ([30, 32, 40], stroke_w);
    let color = if age == AgeGroup::Old && hair_color == [55, 40, 35] {
        [215, 218, 226]
    } else {
        hair_color
    };

    match style.to_ascii_lowercase().as_str() {
        "bald" => {
            canvas.fill_circle(
                cx - dir * 56.0 * hs,
                head_y - 4.0 * hs,
                24.0 * hs,
                color,
                Some(outline),
            );
            canvas.fill_circle(
                cx - dir * 48.0 * hs,
                head_y + 14.0 * hs,
                20.0 * hs,
                color,
                Some(outline),
            );
        }
        "long" => {
            canvas.fill_rounded_rect(
                cx - dir * 72.0 * hs - 22.0 * hs,
                head_y - 35.0 * hs,
                68.0 * hs,
                165.0 * hs,
                28.0 * hs,
                color,
                255,
                Some(outline),
            );
            canvas.fill_circle(
                cx - dir * 8.0 * hs,
                head_y - 22.0 * hs,
                80.0 * hs,
                color,
                Some(outline),
            );
            canvas.fill_circle(
                cx + dir * 12.0 * hs,
                head_y + 12.0 * hs,
                72.0 * hs,
                skin_color,
                None,
            );
        }
        "bun" => {
            canvas.fill_circle(
                cx - dir * 24.0 * hs,
                head_y - 88.0 * hs,
                28.0 * hs,
                color,
                Some(outline),
            );
            canvas.fill_circle(
                cx - dir * 8.0 * hs,
                head_y - 22.0 * hs,
                79.0 * hs,
                color,
                Some(outline),
            );
            canvas.fill_circle(
                cx + dir * 10.0 * hs,
                head_y + 12.0 * hs,
                72.0 * hs,
                skin_color,
                None,
            );
        }
        "spiky" => {
            canvas.fill_circle(
                cx - dir * 8.0 * hs,
                head_y - 22.0 * hs,
                79.0 * hs,
                color,
                Some(outline),
            );
            for (ox, oy, tip_x, tip_y) in [
                (-38.0, -64.0, -54.0, -108.0),
                (-10.0, -74.0, -14.0, -122.0),
                (20.0, -70.0, 32.0, -116.0),
                (44.0, -54.0, 66.0, -94.0),
            ] {
                canvas.fill_triangle(
                    (cx + dir * (ox - 16.0) * hs, head_y + oy * hs),
                    (cx + dir * (ox + 16.0) * hs, head_y + oy * hs),
                    (cx + dir * tip_x * hs, head_y + tip_y * hs),
                    color,
                    Some(outline),
                );
            }
            canvas.fill_circle(
                cx + dir * 10.0 * hs,
                head_y + 12.0 * hs,
                72.0 * hs,
                skin_color,
                None,
            );
        }
        _ => {
            if age == AgeGroup::Baby {
                canvas.fill_circle(
                    cx + dir * 6.0 * hs,
                    head_y - 84.0 * hs,
                    16.0 * hs,
                    color,
                    Some(outline),
                );
                canvas.fill_circle(
                    cx - dir * 10.0 * hs,
                    head_y - 80.0 * hs,
                    13.0 * hs,
                    color,
                    Some(outline),
                );
            } else {
                canvas.fill_circle(
                    cx - dir * 8.0 * hs,
                    head_y - 22.0 * hs,
                    79.0 * hs,
                    color,
                    Some(outline),
                );
                canvas.fill_circle(
                    cx + dir * 10.0 * hs,
                    head_y + 12.0 * hs,
                    72.0 * hs,
                    skin_color,
                    None,
                );
            }
        }
    }
}

fn draw_hat(
    canvas: &mut VectorCanvas,
    cx: f32,
    head_y: f32,
    hs: f32,
    dir: f32,
    hat: &str,
    shirt_color: [u8; 3],
) {
    let outline = ([30, 32, 40], 4.5 * hs);
    match hat.to_ascii_lowercase().as_str() {
        "cap" => {
            canvas.fill_ellipse(
                cx - dir * 4.0 * hs,
                head_y - 56.0 * hs,
                74.0 * hs,
                36.0 * hs,
                shirt_color,
                Some(outline),
            );
            canvas.fill_rounded_rect(
                cx + dir * 10.0 * hs - if dir < 0.0 { 78.0 * hs } else { 0.0 },
                head_y - 54.0 * hs,
                78.0 * hs,
                14.0 * hs,
                7.0 * hs,
                [45, 50, 65],
                255,
                Some(outline),
            );
        }
        "beanie" => {
            canvas.fill_rounded_rect(
                cx - 76.0 * hs,
                head_y - 84.0 * hs,
                152.0 * hs,
                44.0 * hs,
                20.0 * hs,
                shirt_color,
                255,
                Some(outline),
            );
            canvas.fill_circle(
                cx - dir * 8.0 * hs,
                head_y - 94.0 * hs,
                16.0 * hs,
                [255, 255, 255],
                Some(outline),
            );
        }
        "tophat" => {
            canvas.fill_rounded_rect(
                cx - 48.0 * hs,
                head_y - 134.0 * hs,
                96.0 * hs,
                76.0 * hs,
                8.0 * hs,
                [40, 44, 54],
                255,
                Some(outline),
            );
            canvas.fill_rect(
                cx - 46.0 * hs,
                head_y - 76.0 * hs,
                92.0 * hs,
                14.0 * hs,
                shirt_color,
            );
            canvas.fill_rounded_rect(
                cx - 82.0 * hs,
                head_y - 64.0 * hs,
                164.0 * hs,
                14.0 * hs,
                7.0 * hs,
                [40, 44, 54],
                255,
                Some(outline),
            );
        }
        _ => {}
    }
}

fn draw_super8_camera(canvas: &mut VectorCanvas, hand_x: f32, hand_y: f32, bs: f32, dir: f32, t: f32) {
    let outline = ([25, 28, 35], 3.2 * bs);
    let body_w = 46.0 * bs;
    let body_h = 34.0 * bs;
    let body_left = if dir > 0.0 {
        hand_x - 10.0 * bs
    } else {
        hand_x - body_w + 10.0 * bs
    };
    let body_top = hand_y - body_h * 0.65;

    // Top film reel
    canvas.fill_circle(
        body_left + body_w * 0.45,
        body_top - 10.0 * bs,
        13.0 * bs,
        [55, 60, 72],
        Some(outline),
    );
    // Camera body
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
    // Lens barrel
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
    // Blinking red recording light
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

fn draw_pistol(canvas: &mut VectorCanvas, hand_x: f32, hand_y: f32, bs: f32, dir: f32) {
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

fn draw_cigarette(canvas: &mut VectorCanvas, hand_x: f32, hand_y: f32, bs: f32, dir: f32, t: f32) {
    let tip_x = hand_x + dir * 24.0 * bs;
    let tip_y = hand_y - 8.0 * bs;
    canvas.draw_line(hand_x, hand_y - 2.0 * bs, tip_x, tip_y, 3.6 * bs, [245, 245, 240]);
    canvas.fill_circle(tip_x, tip_y, 2.4 * bs, [245, 105, 45], None);

    // Rising smoke wisps
    let drift = (t * 2.5).sin() * 5.0 * bs;
    canvas.fill_circle(tip_x + drift, tip_y - 14.0 * bs, 3.5 * bs, [225, 230, 238], None);
    canvas.fill_circle(tip_x - drift * 0.8, tip_y - 26.0 * bs, 5.0 * bs, [225, 230, 238], None);
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum Expression {
    Neutral,
    Happy,
    Excited,
    Angry,
    Sad,
    Surprised,
}

impl Expression {
    fn from_opt(s: Option<&str>) -> Self {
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
enum Pose {
    Default,
    Pointing,
    Filming,
    Waving,
    Smoking,
    Aiming,
}

impl Pose {
    fn from_opt(s: Option<&str>) -> Self {
        match s.unwrap_or("").to_ascii_lowercase().as_str() {
            "pointing" | "point" => Self::Pointing,
            "filming" | "camera" | "recording" => Self::Filming,
            "waving" | "wave" => Self::Waving,
            "smoking" | "smoke" => Self::Smoking,
            "aiming" | "gun" | "shooting" => Self::Aiming,
            _ => Self::Default,
        }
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
    let expr = if is_speaking {
        Expression::from_opt(expression)
    } else {
        Expression::Neutral
    };
    let pose = Pose::from_opt(raw_action);

    let age = AgeGroup::from_str(char_def.and_then(|c| c.age.as_deref()));
    let bs = stage_scale * age.body_scale();
    let hs = bs * age.head_ratio();

    let shirt_color = char_def.and_then(|c| c.shirt_color).unwrap_or([80, 130, 210]);
    let hair_color = char_def.and_then(|c| c.hair_color).unwrap_or([55, 40, 35]);
    let skin_color = char_def.and_then(|c| c.skin_color).unwrap_or([242, 195, 158]);
    let hair_style = char_def.and_then(|c| c.hair_style.as_deref()).unwrap_or("short");
    let hat = char_def.and_then(|c| c.hat.as_deref()).unwrap_or("none");
    let has_glasses = char_def.and_then(|c| c.glasses).unwrap_or(false);

    let pants_color = [55, 65, 85];
    let shoe_color = [40, 42, 50];
    let outline_col = [30, 32, 40];
    let outline = (outline_col, 4.5 * bs);

    let (cx, facing_right, gait_phase, vertical_bounce, lean_x) = match action {
        Action::Walking => {
            let phase = t * 6.5;
            let travel = (t * 1.4).sin() * 90.0;
            let dir_bool = (t * 1.4).cos() >= 0.0;
            (
                (base_cx + travel).clamp(160.0, stage_width - 160.0),
                dir_bool,
                phase,
                -phase.sin().abs() * 7.0 * bs,
                if dir_bool { 6.0 * bs } else { -6.0 * bs },
            )
        }
        Action::Running => {
            let phase = t * 13.0;
            let travel = (t * 2.6).sin() * 140.0;
            let dir_bool = (t * 2.6).cos() >= 0.0;
            (
                (base_cx + travel).clamp(160.0, stage_width - 160.0),
                dir_bool,
                phase,
                -phase.sin().abs() * 14.0 * bs,
                if dir_bool { 16.0 * bs } else { -16.0 * bs },
            )
        }
        Action::Sitting => (base_cx, default_facing_right, 0.0, 0.0, 0.0),
        Action::Standing => {
            let talk_bob = if is_speaking && mouth_open > 2.5 {
                (t * 9.0).sin() * (mouth_open * 0.25)
            } else {
                0.0
            };
            (base_cx, default_facing_right, 0.0, talk_bob, 0.0)
        }
    };

    let dir = if facing_right { 1.0 } else { -1.0 };

    // Ground shadow
    canvas.fill_ellipse(cx, ground_y - 4.0, 68.0 * bs, 12.0 * bs, [25, 28, 35], None);

    // Chair when sitting
    if action == Action::Sitting {
        draw_chair(canvas, cx, ground_y, bs, dir);
    }

    let hip_y = if action == Action::Sitting {
        ground_y - 98.0 * bs
    } else {
        ground_y - 108.0 * bs + vertical_bounce
    };
    let torso_h = 135.0 * bs;
    let torso_top_y = hip_y - torso_h;
    let shoulder_y = torso_top_y + 28.0 * bs;

    // Back Arm (also supports holding camera with both hands)
    let arm_swing = match action {
        Action::Walking => -gait_phase.sin() * 26.0 * bs,
        Action::Running => -gait_phase.sin() * 44.0 * bs,
        Action::Sitting => 18.0 * dir * bs,
        Action::Standing => {
            if is_speaking {
                -(t * 7.0).sin() * 10.0 * bs
            } else {
                0.0
            }
        }
    };
    let (back_hand_x, back_hand_y) = if pose == Pose::Filming {
        (cx + dir * 48.0 * bs, torso_top_y - 46.0 * bs)
    } else {
        let bx = cx - dir * 14.0 * bs - arm_swing;
        let by = if action == Action::Sitting {
            hip_y - 6.0 * bs
        } else {
            hip_y + 8.0 * bs - arm_swing.abs() * 0.25
        };
        (bx, by)
    };
    canvas.draw_capsule(
        cx - dir * 12.0 * bs + lean_x * 0.5,
        shoulder_y,
        back_hand_x,
        back_hand_y,
        20.0 * bs,
        shirt_color,
        outline_col,
        3.5 * bs,
    );
    canvas.fill_circle(back_hand_x, back_hand_y, 12.0 * bs, skin_color, Some(outline));

    // Legs & Shoes
    let leg_len = 98.0 * bs;
    let foot_y = ground_y - 10.0 * bs;
    match action {
        Action::Sitting => {
            let knee_x = cx + dir * 56.0 * bs;
            let knee_y = hip_y + 4.0 * bs;
            let ankle_x = knee_x + dir * 10.0 * bs;
            let ankle_y = ground_y - 16.0 * bs;
            canvas.draw_capsule(
                cx,
                hip_y,
                knee_x,
                knee_y,
                26.0 * bs,
                pants_color,
                outline_col,
                3.5 * bs,
            );
            canvas.draw_capsule(
                knee_x,
                knee_y,
                ankle_x,
                ankle_y,
                22.0 * bs,
                pants_color,
                outline_col,
                3.5 * bs,
            );
            canvas.fill_ellipse(
                ankle_x + dir * 12.0 * bs,
                ankle_y + 6.0 * bs,
                20.0 * bs,
                10.0 * bs,
                shoe_color,
                Some(outline),
            );
        }
        Action::Walking | Action::Running => {
            let stride = if action == Action::Running {
                48.0 * bs
            } else {
                28.0 * bs
            };
            let lift = if action == Action::Running {
                22.0 * bs
            } else {
                10.0 * bs
            };
            let s1 = gait_phase.sin();
            let s2 = (gait_phase + std::f32::consts::PI).sin();

            let f1_x = cx + s1 * stride;
            let f1_y = foot_y - s1.max(0.0) * lift;
            canvas.draw_capsule(
                cx - dir * 8.0 * bs,
                hip_y,
                f1_x,
                f1_y,
                23.0 * bs,
                pants_color,
                outline_col,
                3.5 * bs,
            );
            canvas.fill_ellipse(
                f1_x + dir * 10.0 * bs,
                f1_y + 4.0 * bs,
                20.0 * bs,
                10.0 * bs,
                shoe_color,
                Some(outline),
            );

            let f2_x = cx + s2 * stride;
            let f2_y = foot_y - s2.max(0.0) * lift;
            canvas.draw_capsule(
                cx + dir * 8.0 * bs,
                hip_y,
                f2_x,
                f2_y,
                24.0 * bs,
                pants_color,
                outline_col,
                3.5 * bs,
            );
            canvas.fill_ellipse(
                f2_x + dir * 10.0 * bs,
                f2_y + 4.0 * bs,
                20.0 * bs,
                10.0 * bs,
                shoe_color,
                Some(outline),
            );
        }
        Action::Standing => {
            let f1_x = cx - dir * 16.0 * bs;
            let f2_x = cx + dir * 18.0 * bs;
            canvas.draw_capsule(
                f1_x,
                hip_y,
                f1_x,
                hip_y + leg_len,
                23.0 * bs,
                pants_color,
                outline_col,
                3.5 * bs,
            );
            canvas.fill_ellipse(
                f1_x + dir * 10.0 * bs,
                foot_y + 4.0 * bs,
                20.0 * bs,
                10.0 * bs,
                shoe_color,
                Some(outline),
            );
            canvas.draw_capsule(
                f2_x,
                hip_y,
                f2_x,
                hip_y + leg_len,
                24.0 * bs,
                pants_color,
                outline_col,
                3.5 * bs,
            );
            canvas.fill_ellipse(
                f2_x + dir * 10.0 * bs,
                foot_y + 4.0 * bs,
                20.0 * bs,
                10.0 * bs,
                shoe_color,
                Some(outline),
            );
        }
    }

    // Torso
    canvas.fill_rounded_rect(
        cx - 56.0 * bs + lean_x * 0.4,
        torso_top_y,
        112.0 * bs,
        torso_h + 12.0 * bs,
        44.0 * bs,
        shirt_color,
        255,
        Some(outline),
    );
    if age == AgeGroup::Baby {
        canvas.fill_ellipse(
            cx + dir * 14.0 * bs + lean_x * 0.4,
            torso_top_y + 52.0 * bs,
            30.0 * bs,
            24.0 * bs,
            [255, 255, 255],
            Some(([30, 32, 40], 3.0 * bs)),
        );
    }

    // Front Arm (supports action-specific poses)
    let (front_hand_x, front_hand_y) = match pose {
        Pose::Pointing => (
            cx + dir * (92.0 + (t * 6.0).sin() * 5.0) * bs,
            shoulder_y + 4.0 * bs,
        ),
        Pose::Filming => (cx + dir * 56.0 * bs, torso_top_y - 42.0 * bs),
        Pose::Waving => (
            cx + dir * (62.0 + (t * 8.5).sin() * 20.0) * bs,
            shoulder_y - 52.0 * bs,
        ),
        Pose::Smoking => (
            cx + dir * 46.0 * bs,
            shoulder_y + 12.0 * bs - (t * 2.0).sin().abs() * 12.0 * bs,
        ),
        Pose::Aiming => (cx + dir * 88.0 * bs, shoulder_y + 6.0 * bs),
        Pose::Default => match action {
            Action::Walking | Action::Running => {
                (cx + arm_swing, hip_y + 6.0 * bs - arm_swing.abs() * 0.3)
            }
            Action::Sitting => (
                cx + dir * 42.0 * bs,
                hip_y - 4.0 * bs
                    - if is_speaking {
                        (t * 8.0).sin().abs() * 14.0 * bs
                    } else {
                        0.0
                    },
            ),
            Action::Standing => {
                if is_speaking {
                    (
                        cx + dir * (48.0 + (t * 6.0).sin() * 12.0) * bs,
                        shoulder_y + 38.0 * bs - (t * 8.0).sin().abs() * 22.0 * bs,
                    )
                } else {
                    (cx + dir * 10.0 * bs, hip_y + 10.0 * bs)
                }
            }
        },
    };
    canvas.draw_capsule(
        cx + lean_x * 0.5,
        shoulder_y,
        front_hand_x,
        front_hand_y,
        21.0 * bs,
        shirt_color,
        outline_col,
        3.5 * bs,
    );
    canvas.fill_circle(front_hand_x, front_hand_y, 12.5 * bs, skin_color, Some(outline));

    // Pose props attached to the front hand
    match pose {
        Pose::Pointing => {
            // Extended pointing index finger
            canvas.draw_capsule(
                front_hand_x,
                front_hand_y - 2.0 * bs,
                front_hand_x + dir * 18.0 * bs,
                front_hand_y - 3.0 * bs,
                5.5 * bs,
                skin_color,
                outline_col,
                2.5 * bs,
            );
        }
        Pose::Filming => draw_super8_camera(canvas, front_hand_x, front_hand_y, bs, dir, t),
        Pose::Aiming => draw_pistol(canvas, front_hand_x, front_hand_y, bs, dir),
        Pose::Smoking => draw_cigarette(canvas, front_hand_x, front_hand_y, bs, dir, t),
        _ => {}
    }

    // Neck
    let neck_h = if age == AgeGroup::Baby { 22.0 } else { 36.0 };
    let head_cx = cx + lean_x;
    canvas.fill_rounded_rect(
        head_cx - 17.0 * bs,
        torso_top_y - (neck_h - 10.0) * bs,
        34.0 * bs,
        neck_h * bs,
        10.0 * bs,
        skin_color,
        255,
        Some(outline),
    );

    // Head
    let head_r = 76.0 * hs;
    let head_y = torso_top_y - (neck_h - 14.0) * bs - head_r * 0.85;
    canvas.fill_circle(
        head_cx,
        head_y,
        head_r,
        skin_color,
        Some(([30, 32, 40], 4.8 * hs)),
    );

    draw_hair(
        canvas,
        head_cx,
        head_y,
        hs * 0.93,
        dir,
        hair_color,
        skin_color,
        hair_style,
        age,
    );

    if let Some(head_path) = PathBuilder::from_circle(head_cx, head_y, head_r) {
        let p = VectorCanvas::make_paint([30, 32, 40], 255);
        let s = VectorCanvas::make_stroke(4.8 * hs);
        canvas
            .pixmap
            .stroke_path(&head_path, &p, &s, Transform::identity(), None);
    }

    // Cheek blush
    let blush_w = if matches!(age, AgeGroup::Baby | AgeGroup::Kid) {
        14.5
    } else {
        12.0
    };
    let blush_col = if expr == Expression::Angry {
        [235, 110, 110]
    } else {
        [240, 145, 145]
    };
    canvas.fill_ellipse(
        head_cx + dir * 34.0 * hs,
        head_y + 20.0 * hs,
        blush_w * hs,
        7.5 * hs,
        blush_col,
        None,
    );

    // Senior wrinkles
    if age == AgeGroup::Old {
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

    // Eye
    let eye_x = head_cx + dir * 30.0 * hs;
    let eye_y = head_y - 11.0 * hs;
    let eye_r = match expr {
        Expression::Excited | Expression::Surprised => 16.5 * hs,
        Expression::Sad => 12.5 * hs,
        _ => 13.5 * hs,
    };
    let pupil_r = if expr == Expression::Surprised {
        4.6 * hs
    } else {
        6.0 * hs
    };

    if blink {
        canvas.draw_line(
            eye_x - 13.0 * hs,
            eye_y,
            eye_x + 13.0 * hs,
            eye_y,
            4.8 * hs,
            [30, 32, 40],
        );
    } else {
        canvas.fill_circle(
            eye_x,
            eye_y,
            eye_r,
            [255, 255, 255],
            Some(([30, 32, 40], 3.8 * hs)),
        );
        canvas.fill_circle(eye_x + dir * 3.8 * hs, eye_y, pupil_r, [30, 32, 40], None);
        canvas.fill_circle(
            eye_x + dir * 5.8 * hs,
            eye_y - 2.2 * hs,
            2.3 * hs,
            [255, 255, 255],
            None,
        );

        // Angry slanted eyelid cover
        if expr == Expression::Angry {
            canvas.fill_triangle(
                (eye_x - dir * 15.0 * hs, eye_y - 15.0 * hs),
                (eye_x + dir * 15.0 * hs, eye_y - 15.0 * hs),
                (eye_x + dir * 15.0 * hs, eye_y - 2.0 * hs),
                skin_color,
                None,
            );
        }
    }

    // Glasses
    if has_glasses {
        let frame_col = [35, 38, 48];
        canvas.fill_rounded_rect(
            eye_x - 19.0 * hs,
            eye_y - 16.0 * hs,
            38.0 * hs,
            31.0 * hs,
            9.0 * hs,
            [220, 245, 255],
            75,
            Some((frame_col, 3.8 * hs)),
        );
        canvas.draw_line(
            eye_x - dir * 19.0 * hs,
            eye_y - 3.5 * hs,
            head_cx - dir * 16.0 * hs,
            eye_y - 2.0 * hs,
            3.8 * hs,
            frame_col,
        );
    }

    // Eyebrow
    let brow_col = if age == AgeGroup::Old {
        [215, 218, 226]
    } else {
        [30, 32, 40]
    };
    let (brow_back_y, brow_front_y) = match expr {
        Expression::Angry => (eye_y - 26.0 * hs, eye_y - 14.0 * hs),
        Expression::Sad => (eye_y - 17.0 * hs, eye_y - 27.0 * hs),
        Expression::Surprised => (eye_y - 32.0 * hs, eye_y - 34.0 * hs),
        Expression::Excited | Expression::Happy => (eye_y - 26.0 * hs, eye_y - 28.0 * hs),
        Expression::Neutral => {
            let lift = if mouth_open > 4.0 { -4.5 * hs } else { 0.0 };
            (eye_y - 22.0 * hs + lift, eye_y - 24.0 * hs + lift)
        }
    };
    canvas.draw_line(
        eye_x - dir * 14.0 * hs,
        brow_back_y,
        eye_x + dir * 14.0 * hs,
        brow_front_y,
        5.2 * hs,
        brow_col,
    );

    // Nose
    let nose_r = if matches!(age, AgeGroup::Baby | AgeGroup::Kid) {
        7.0
    } else {
        9.5
    };
    canvas.fill_circle(
        head_cx + dir * 70.0 * hs,
        head_y + 7.0 * hs,
        nose_r * hs,
        skin_color,
        Some(([30, 32, 40], 3.8 * hs)),
    );

    // Mouth
    let mouth_x = head_cx + dir * 40.0 * hs;
    let mouth_y = head_y + 35.0 * hs;
    let scaled_mouth = mouth_open * hs;

    if mouth_open > 2.0 {
        let rx = if expr == Expression::Surprised {
            11.5 * hs
        } else {
            15.0 * hs
        };
        canvas.fill_ellipse(
            mouth_x,
            mouth_y,
            rx,
            scaled_mouth,
            [180, 45, 55],
            Some(([30, 32, 40], 3.8 * hs)),
        );
        canvas.fill_ellipse(
            mouth_x,
            mouth_y + scaled_mouth * 0.4,
            (rx * 0.56).max(3.0 * hs),
            (scaled_mouth * 0.45).max(2.0 * hs),
            [235, 110, 120],
            None,
        );
    } else if age == AgeGroup::Baby {
        canvas.fill_circle(
            mouth_x + dir * 6.0 * hs,
            mouth_y,
            10.5 * hs,
            [115, 200, 245],
            Some(([30, 32, 40], 3.2 * hs)),
        );
        canvas.fill_circle(
            mouth_x + dir * 10.5 * hs,
            mouth_y,
            4.8 * hs,
            [255, 230, 110],
            Some(([30, 32, 40], 2.8 * hs)),
        );
    } else if expr == Expression::Surprised {
        canvas.fill_circle(
            mouth_x,
            mouth_y + 2.0 * hs,
            7.5 * hs,
            [180, 45, 55],
            Some(([30, 32, 40], 3.8 * hs)),
        );
    } else {
        let (corner_dy, ctrl_dy) = match expr {
            Expression::Angry => (3.5 * hs, -5.5 * hs),
            Expression::Sad => (4.5 * hs, -6.5 * hs),
            Expression::Happy | Expression::Excited => (-4.5 * hs, 9.5 * hs),
            _ => (-2.0 * hs, 5.5 * hs),
        };
        let mut pb = PathBuilder::new();
        pb.move_to(mouth_x - 14.0 * hs, mouth_y + corner_dy);
        pb.quad_to(
            mouth_x,
            mouth_y + ctrl_dy,
            mouth_x + 14.0 * hs,
            mouth_y + corner_dy,
        );
        if let Some(curve) = pb.finish() {
            let p = VectorCanvas::make_paint([30, 32, 40], 255);
            let s = VectorCanvas::make_stroke(4.2 * hs);
            canvas
                .pixmap
                .stroke_path(&curve, &p, &s, Transform::identity(), None);
        }
    }

    draw_hat(canvas, head_cx, head_y, hs * 0.93, dir, hat, shirt_color);
}
