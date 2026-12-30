use super::types::{Expression, Pose};
use crate::canvas::VectorCanvas;
use crate::models::AgeGroup;
use tiny_skia::{PathBuilder, Transform};

pub fn draw_head_base(
    canvas: &mut VectorCanvas,
    head_cx: f32,
    head_y: f32,
    hs: f32,
    dir: f32,
    skin_color: [u8; 3],
    face_shape: &str,
    weight_factor: f32,
) {
    let outline = ([30, 32, 40], 4.8 * hs);
    let chubby_boost = if weight_factor > 1.15 {
        (weight_factor - 1.0) * 28.0 * hs
    } else {
        0.0
    };

    // Double chin / fuller lower jaw for heavier characters
    if chubby_boost > 2.0 {
        canvas.fill_ellipse(
            head_cx + dir * 10.0 * hs,
            head_y + 56.0 * hs,
            58.0 * hs + chubby_boost * 0.6,
            26.0 * hs,
            skin_color,
            Some(outline),
        );
    }

    match face_shape.to_ascii_lowercase().as_str() {
        "oval" => {
            canvas.fill_ellipse(
                head_cx,
                head_y,
                68.0 * hs + chubby_boost * 0.4,
                84.0 * hs,
                skin_color,
                Some(outline),
            );
        }
        "square" => {
            canvas.fill_rounded_rect(
                head_cx - (70.0 * hs + chubby_boost * 0.4),
                head_y - 74.0 * hs,
                140.0 * hs + chubby_boost * 0.8,
                148.0 * hs,
                34.0 * hs,
                skin_color,
                255,
                Some(outline),
            );
        }
        "chubby" => {
            canvas.fill_ellipse(
                head_cx,
                head_y + 4.0 * hs,
                86.0 * hs + chubby_boost * 0.4,
                74.0 * hs,
                skin_color,
                Some(outline),
            );
        }
        _ => {
            // Default "round"
            canvas.fill_ellipse(
                head_cx,
                head_y,
                76.0 * hs + chubby_boost * 0.45,
                76.0 * hs,
                skin_color,
                Some(outline),
            );
        }
    }
}

pub fn draw_hair(
    canvas: &mut VectorCanvas,
    cx: f32,
    head_y: f32,
    hs: f32,
    dir: f32,
    hair_color: [u8; 3],
    skin_color: [u8; 3],
    style: &str,
    face_shape: &str,
    age: AgeGroup,
) {
    let outline = ([30, 32, 40], 4.8 * hs);
    let color = if age == AgeGroup::Old && hair_color == [55, 40, 35] {
        [215, 218, 226]
    } else {
        hair_color
    };

    // Match hair cap width/height to the character's face_shape
    let (rx, ry) = match face_shape.to_ascii_lowercase().as_str() {
        "oval" => (71.0 * hs, 86.0 * hs),
        "chubby" => (88.0 * hs, 76.0 * hs),
        _ => (79.0 * hs, 79.0 * hs),
    };

    match style.to_ascii_lowercase().as_str() {
        "bald" => {
            canvas.fill_circle(cx - dir * 56.0 * hs, head_y - 4.0 * hs, 24.0 * hs, color, Some(outline));
            canvas.fill_circle(cx - dir * 48.0 * hs, head_y + 14.0 * hs, 20.0 * hs, color, Some(outline));
        }
        "long" => {
            canvas.fill_rounded_rect(
                cx - dir * (rx * 0.92) - 22.0 * hs,
                head_y - 35.0 * hs,
                68.0 * hs,
                165.0 * hs,
                28.0 * hs,
                color,
                255,
                Some(outline),
            );
            canvas.fill_ellipse(cx - dir * 6.0 * hs, head_y - 16.0 * hs, rx, ry, color, Some(outline));
            canvas.fill_ellipse(cx + dir * 10.0 * hs, head_y + 12.0 * hs, rx * 0.91, ry * 0.91, skin_color, None);
        }
        "bun" => {
            canvas.fill_circle(cx - dir * 24.0 * hs, head_y - (ry + 12.0 * hs), 28.0 * hs, color, Some(outline));
            canvas.fill_ellipse(cx - dir * 6.0 * hs, head_y - 16.0 * hs, rx, ry, color, Some(outline));
            canvas.fill_ellipse(cx + dir * 10.0 * hs, head_y + 12.0 * hs, rx * 0.91, ry * 0.91, skin_color, None);
        }
        "spiky" => {
            canvas.fill_ellipse(cx - dir * 6.0 * hs, head_y - 16.0 * hs, rx, ry, color, Some(outline));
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
            canvas.fill_ellipse(cx + dir * 10.0 * hs, head_y + 12.0 * hs, rx * 0.91, ry * 0.91, skin_color, None);
        }
        _ => {
            if age == AgeGroup::Baby {
                canvas.fill_circle(cx + dir * 6.0 * hs, head_y - 84.0 * hs, 16.0 * hs, color, Some(outline));
                canvas.fill_circle(cx - dir * 10.0 * hs, head_y - 80.0 * hs, 13.0 * hs, color, Some(outline));
            } else {
                canvas.fill_ellipse(cx - dir * 6.0 * hs, head_y - 16.0 * hs, rx, ry, color, Some(outline));
                canvas.fill_ellipse(cx + dir * 10.0 * hs, head_y + 12.0 * hs, rx * 0.91, ry * 0.91, skin_color, None);
            }
        }
    }
}

pub fn draw_facial_hair(
    canvas: &mut VectorCanvas,
    head_cx: f32,
    head_y: f32,
    hs: f32,
    dir: f32,
    skin_color: [u8; 3],
    hair_color: [u8; 3],
    style: &str,
) {

    let outline = ([30, 32, 40], 2.8 * hs);
    match style.to_ascii_lowercase().as_str() {
        "mustache" => {
            canvas.fill_ellipse(
                head_cx + dir * 44.0 * hs,
                head_y + 22.0 * hs,
                18.0 * hs,
                6.5 * hs,
                hair_color,
                Some(outline),
            );
        }
        "beard" => {
            canvas.fill_ellipse(
                head_cx + dir * 24.0 * hs,
                head_y + 44.0 * hs,
                46.0 * hs,
                32.0 * hs,
                hair_color,
                Some(outline),
            );
            canvas.fill_ellipse(
                head_cx + dir * 44.0 * hs,
                head_y + 22.0 * hs,
                18.0 * hs,
                6.5 * hs,
                hair_color,
                Some(outline),
            );
        }
              "stubble" => {
            // Soft skin-blended stubble shadow around the chin/jaw
            let stubble_col = [
                ((skin_color[0] as u16 * 3 + hair_color[0] as u16 * 2) / 5) as u8,
                ((skin_color[1] as u16 * 3 + hair_color[1] as u16 * 2) / 5) as u8,
                ((skin_color[2] as u16 * 3 + hair_color[2] as u16 * 2) / 5) as u8,
            ];
            canvas.fill_ellipse(
                head_cx + dir * 24.0 * hs,
                head_y + 44.0 * hs,
                38.0 * hs,
                21.0 * hs,
                stubble_col,
                None,
            );
        }

        _ => {}
    }
}

pub fn draw_hat(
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

pub fn draw_face_features(
    canvas: &mut VectorCanvas,
    head_cx: f32,
    head_y: f32,
    hs: f32,
    dir: f32,
    skin_color: [u8; 3],
    eye_color: [u8; 3],
    age: AgeGroup,
    expr: Expression,
    has_glasses: bool,
    mouth_open: f32,
    blink: bool,
) {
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
        head_cx + dir * 12.0 * hs,
        head_y + 14.0 * hs,
        blush_w * hs,
        6.5 * hs,
        blush_col,
        None,
    );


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
        // Colored iris ring
        canvas.fill_circle(
            eye_x + dir * 3.4 * hs,
            eye_y,
            pupil_r * 1.45,
            eye_color,
            None,
        );
        // Dark pupil & specular catchlight
        canvas.fill_circle(
            eye_x + dir * 3.8 * hs,
            eye_y,
            pupil_r * 0.85,
            [25, 28, 35],
            None,
        );
        canvas.fill_circle(
            eye_x + dir * 5.8 * hs,
            eye_y - 2.2 * hs,
            2.3 * hs,
            [255, 255, 255],
            None,
        );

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
}

pub fn draw_hand(
    canvas: &mut VectorCanvas,
    hand_x: f32,
    hand_y: f32,
    bs: f32,
    limb_w: f32,
    dir: f32,
    skin_color: [u8; 3],
    pose: Pose,
    is_front: bool,
) {
    let s = bs * limb_w;
    let outline_col = [30, 32, 40];
    let outline = (outline_col, 3.2 * bs);

    match pose {
        Pose::Pointing if is_front => {
            // Closed fist palm
            canvas.fill_ellipse(
                hand_x + dir * 2.0 * s,
                hand_y,
                11.0 * s,
                9.5 * s,
                skin_color,
                Some(outline),
            );
            // Extended index finger
            canvas.draw_capsule(
                hand_x + dir * 6.0 * s,
                hand_y - 4.0 * s,
                hand_x + dir * 24.0 * s,
                hand_y - 4.5 * s,
                4.2 * s,
                skin_color,
                outline_col,
                2.5 * bs,
            );
            // Curled middle/ring fingers
            for dy in [1.0, 5.5] {
                canvas.fill_ellipse(
                    hand_x + dir * 9.0 * s,
                    hand_y + dy * s,
                    5.5 * s,
                    3.2 * s,
                    skin_color,
                    Some(([30, 32, 40], 2.2 * bs)),
                );
            }
            // Raised thumb
            canvas.draw_capsule(
                hand_x,
                hand_y - 4.0 * s,
                hand_x + dir * 5.0 * s,
                hand_y - 13.0 * s,
                4.0 * s,
                skin_color,
                outline_col,
                2.4 * bs,
            );
        }
        Pose::Waving | Pose::Embrace => {
            // Open palm with 4 spread fingers & thumb
            canvas.fill_ellipse(
                hand_x,
                hand_y - 2.0 * s,
                10.5 * s,
                11.5 * s,
                skin_color,
                Some(outline),
            );
            // Thumb pointing inward
            canvas.draw_capsule(
                hand_x - dir * 6.0 * s,
                hand_y,
                hand_x - dir * 15.0 * s,
                hand_y - 8.0 * s,
                3.8 * s,
                skin_color,
                outline_col,
                2.3 * bs,
            );
            // Four spread fingers
            let fingers = [
                (-6.0, -10.0, -9.0, -22.0),
                (-2.0, -11.0, -2.5, -25.0),
                (2.5, -10.5, 4.0, -24.0),
                (6.5, -9.0, 10.0, -20.0),
            ];
            for (bx, by, tx, ty) in fingers {
                canvas.draw_capsule(
                    hand_x + dir * bx * s,
                    hand_y + by * s,
                    hand_x + dir * tx * s,
                    hand_y + ty * s,
                    3.2 * s,
                    skin_color,
                    outline_col,
                    2.1 * bs,
                );
            }
        }
        Pose::Filming | Pose::Reading | Pose::Phone | Pose::Aiming => {
            // Gripping palm + 3 wrapped finger knuckles + thumb
            canvas.fill_ellipse(
                hand_x,
                hand_y,
                11.0 * s,
                10.0 * s,
                skin_color,
                Some(outline),
            );
            for dy in [-5.0, 0.0, 5.0] {
                canvas.fill_ellipse(
                    hand_x + dir * 7.5 * s,
                    hand_y + dy * s,
                    5.2 * s,
                    3.0 * s,
                    skin_color,
                    Some(([30, 32, 40], 2.0 * bs)),
                );
            }
            canvas.draw_capsule(
                hand_x - dir * 2.0 * s,
                hand_y - 5.0 * s,
                hand_x + dir * 6.0 * s,
                hand_y - 12.0 * s,
                3.8 * s,
                skin_color,
                outline_col,
                2.2 * bs,
            );
        }
        _ => {
            // Relaxed natural hand (palm + thumb + 3 subtle downward/forward fingers)
            canvas.fill_ellipse(
                hand_x,
                hand_y,
                10.0 * s,
                11.0 * s,
                skin_color,
                Some(outline),
            );
            // Thumb
            canvas.draw_capsule(
                hand_x + dir * 4.0 * s,
                hand_y - 3.0 * s,
                hand_x + dir * 12.0 * s,
                hand_y + 3.0 * s,
                3.6 * s,
                skin_color,
                outline_col,
                2.2 * bs,
            );
            // Three relaxed fingers
            for (ox, len) in [(-4.5, 17.0), (0.0, 19.0), (4.5, 16.5)] {
                canvas.draw_capsule(
                    hand_x + dir * ox * s,
                    hand_y + 6.0 * s,
                    hand_x + dir * (ox + 2.5) * s,
                    hand_y + len * s,
                    3.1 * s,
                    skin_color,
                    outline_col,
                    2.0 * bs,
                );
            }
        }
    }
}
