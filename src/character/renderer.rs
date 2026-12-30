use super::parts::{
    draw_face_features, draw_facial_hair, draw_hair, draw_hand, draw_hat, draw_head_base,
};
use super::props::{
    draw_book, draw_chair, draw_cigarette, draw_phone_handset, draw_pistol, draw_super8_camera,
};
use super::types::{Pose, RenderContext};
use crate::canvas::VectorCanvas;
use crate::models::{Action, AgeGroup};

pub trait CharacterRenderer {
    fn draw_torso_details(
        &self,
        _canvas: &mut VectorCanvas,
        _cx: f32,
        _torso_top_y: f32,
        _bs: f32,
        _dir: f32,
        _shirt_color: [u8; 3],
    ) {
    }

    fn draw_head_details(
        &self,
        _canvas: &mut VectorCanvas,
        _head_cx: f32,
        _head_y: f32,
        _hs: f32,
        _dir: f32,
    ) {
    }

    fn render(&self, canvas: &mut VectorCanvas, ctx: &RenderContext) {
        let bs = ctx.stage_scale * ctx.age.body_scale();
        let hs = bs * ctx.age.head_ratio();

        let hf = ctx.char_def.map(|c| c.height_factor()).unwrap_or(1.0);
        let wf = ctx.char_def.map(|c| c.weight_factor()).unwrap_or(1.0);
        let limb_w = wf.sqrt();

        let shirt_color = ctx
            .char_def
            .and_then(|c| c.shirt_color)
            .unwrap_or([80, 130, 210]);
        let pants_color = ctx
            .char_def
            .and_then(|c| c.pants_color)
            .unwrap_or([55, 65, 85]);
        let hair_color = ctx
            .char_def
            .and_then(|c| c.hair_color)
            .unwrap_or([55, 40, 35]);
        let skin_color = ctx
            .char_def
            .and_then(|c| c.skin_color)
            .unwrap_or([242, 195, 158]);
        let eye_color = ctx
            .char_def
            .and_then(|c| c.eye_color)
            .unwrap_or([55, 85, 130]);
        let hair_style = ctx
            .char_def
            .and_then(|c| c.hair_style.as_deref())
            .unwrap_or("short");
        let facial_hair = ctx
            .char_def
            .and_then(|c| c.facial_hair.as_deref())
            .unwrap_or("none");
        let face_shape = ctx
            .char_def
            .and_then(|c| c.face_shape.as_deref())
            .unwrap_or("round");
        let hat = ctx.char_def.and_then(|c| c.hat.as_deref()).unwrap_or("none");
        let has_glasses = ctx.char_def.and_then(|c| c.glasses).unwrap_or(false);

        let shoe_color = [40, 42, 50];
        let outline_col = [30, 32, 40];
        let outline = (outline_col, 4.5 * bs);

        let (cx, facing_right, gait_phase, vertical_bounce, lean_x) = match ctx.action {
            Action::Walking => {
                let phase = ctx.t * 6.5;
                let travel = (ctx.t * 1.4).sin() * 90.0;
                let dir_bool = (ctx.t * 1.4).cos() >= 0.0;
                (
                    (ctx.base_cx + travel).clamp(160.0, ctx.stage_width - 160.0),
                    dir_bool,
                    phase,
                    -phase.sin().abs() * 7.0 * bs,
                    if dir_bool { 6.0 * bs } else { -6.0 * bs },
                )
            }
            Action::Running => {
                let phase = ctx.t * 13.0;
                let travel = (ctx.t * 2.6).sin() * 140.0;
                let dir_bool = (ctx.t * 2.6).cos() >= 0.0;
                (
                    (ctx.base_cx + travel).clamp(160.0, ctx.stage_width - 160.0),
                    dir_bool,
                    phase,
                    -phase.sin().abs() * 14.0 * bs,
                    if dir_bool { 16.0 * bs } else { -16.0 * bs },
                )
            }
            Action::Sitting => (ctx.base_cx, ctx.default_facing_right, 0.0, 0.0, 0.0),
            Action::Standing => {
                let talk_bob = if ctx.is_speaking && ctx.mouth_open > 2.5 {
                    (ctx.t * 9.0).sin() * (ctx.mouth_open * 0.25)
                } else {
                    0.0
                };
                (ctx.base_cx, ctx.default_facing_right, 0.0, talk_bob, 0.0)
            }
        };

        let dir = if facing_right { 1.0 } else { -1.0 };

        canvas.fill_ellipse(
            cx,
            ctx.ground_y - 4.0,
            68.0 * bs * wf,
            12.0 * bs,
            [25, 28, 35],
            None,
        );

        if ctx.action == Action::Sitting {
            draw_chair(canvas, cx, ctx.ground_y, bs, dir);
        }

        let leg_len = 98.0 * bs * hf;
        let hip_y = if ctx.action == Action::Sitting {
            ctx.ground_y - 98.0 * bs
        } else {
            ctx.ground_y - (10.0 * bs + leg_len) + vertical_bounce
        };
        let torso_h = 135.0 * bs * hf;
        let torso_w = 112.0 * bs * wf;
        let torso_top_y = hip_y - torso_h;
        let shoulder_y = torso_top_y + 28.0 * bs;

        let arm_swing = match ctx.action {
            Action::Walking => -gait_phase.sin() * 26.0 * bs,
            Action::Running => -gait_phase.sin() * 44.0 * bs,
            Action::Sitting => 18.0 * dir * bs,
            Action::Standing => {
                if ctx.is_speaking {
                    -(ctx.t * 7.0).sin() * 10.0 * bs
                } else {
                    0.0
                }
            }
        };

        // Back Arm (supports two-handed poses: Filming, Reading, Embrace)
        let (back_hand_x, back_hand_y) = match ctx.pose {
            Pose::Filming => (cx + dir * 48.0 * bs * wf, torso_top_y - 46.0 * bs),
            Pose::Reading => (cx + dir * 64.0 * bs * wf, shoulder_y + 34.0 * bs),
            Pose::Embrace => (
                cx + dir * 74.0 * bs * wf,
                shoulder_y + (6.0 + (ctx.t * 3.0).sin() * 4.0) * bs,
            ),
            _ => {
                let bx = cx - dir * 14.0 * bs * wf - arm_swing;
                let by = if ctx.action == Action::Sitting {
                    hip_y - 6.0 * bs
                } else {
                    hip_y + 8.0 * bs - arm_swing.abs() * 0.25
                };
                (bx, by)
            }
        };
        canvas.draw_capsule(
            cx - dir * 12.0 * bs * wf + lean_x * 0.5,
            shoulder_y,
            back_hand_x,
            back_hand_y,
            20.0 * bs * limb_w,
            shirt_color,
            outline_col,
            3.5 * bs,
        );
        draw_hand(
            canvas,
            back_hand_x,
            back_hand_y,
            bs,
            limb_w,
            dir,
            skin_color,
            ctx.pose,
            false,
        );

        // Legs & Shoes
        let foot_y = ctx.ground_y - 10.0 * bs;
        match ctx.action {
            Action::Sitting => {
                let knee_x = cx + dir * 56.0 * bs;
                let knee_y = hip_y + 4.0 * bs;
                let ankle_x = knee_x + dir * 10.0 * bs;
                let ankle_y = ctx.ground_y - 16.0 * bs;
                canvas.draw_capsule(
                    cx,
                    hip_y,
                    knee_x,
                    knee_y,
                    26.0 * bs * limb_w,
                    pants_color,
                    outline_col,
                    3.5 * bs,
                );
                canvas.draw_capsule(
                    knee_x,
                    knee_y,
                    ankle_x,
                    ankle_y,
                    22.0 * bs * limb_w,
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
                let stride = if ctx.action == Action::Running {
                    48.0 * bs * hf
                } else {
                    28.0 * bs * hf
                };
                let lift = if ctx.action == Action::Running {
                    22.0 * bs
                } else {
                    10.0 * bs
                };
                let s1 = gait_phase.sin();
                let s2 = (gait_phase + std::f32::consts::PI).sin();

                for (offset, s) in [(-8.0, s1), (8.0, s2)] {
                    let fx = cx + s * stride;
                    let fy = foot_y - s.max(0.0) * lift;
                    canvas.draw_capsule(
                        cx + dir * offset * bs * wf,
                        hip_y,
                        fx,
                        fy,
                        23.5 * bs * limb_w,
                        pants_color,
                        outline_col,
                        3.5 * bs,
                    );
                    canvas.fill_ellipse(
                        fx + dir * 10.0 * bs,
                        fy + 4.0 * bs,
                        20.0 * bs,
                        10.0 * bs,
                        shoe_color,
                        Some(outline),
                    );
                }
            }
            Action::Standing => {
                for offset in [-16.0, 18.0] {
                    let fx = cx + dir * offset * bs * wf;
                    canvas.draw_capsule(
                        fx,
                        hip_y,
                        fx,
                        hip_y + leg_len,
                        23.5 * bs * limb_w,
                        pants_color,
                        outline_col,
                        3.5 * bs,
                    );
                    canvas.fill_ellipse(
                        fx + dir * 10.0 * bs,
                        foot_y + 4.0 * bs,
                        20.0 * bs,
                        10.0 * bs,
                        shoe_color,
                        Some(outline),
                    );
                }
            }
        }

        // Torso
        canvas.fill_rounded_rect(
            cx - torso_w * 0.5 + lean_x * 0.4,
            torso_top_y,
            torso_w,
            torso_h + 12.0 * bs,
            (44.0 * bs * wf).min(torso_w * 0.48),
            shirt_color,
            255,
            Some(outline),
        );

        // Rounded belly contour for heavier characters
        if wf > 1.15 {
            canvas.fill_ellipse(
                cx + dir * 10.0 * bs + lean_x * 0.4,
                hip_y - 34.0 * bs,
                torso_w * 0.54,
                44.0 * bs,
                shirt_color,
                Some(outline),
            );
        }

        self.draw_torso_details(
            canvas,
            cx + lean_x * 0.4,
            torso_top_y,
            bs,
            dir,
            shirt_color,
        );

        // Front Arm & Pose Props
        let (front_hand_x, front_hand_y) = match ctx.pose {
            Pose::Pointing => (
                cx + dir * (92.0 * wf + (ctx.t * 6.0).sin() * 5.0) * bs,
                shoulder_y + 4.0 * bs,
            ),
            Pose::Filming => (cx + dir * 56.0 * bs * wf, torso_top_y - 42.0 * bs),
            Pose::Waving => (
                cx + dir * (62.0 * wf + (ctx.t * 8.5).sin() * 20.0) * bs,
                shoulder_y - 52.0 * bs,
            ),
            Pose::Smoking => (
                cx + dir * 46.0 * bs * wf,
                shoulder_y + 12.0 * bs - (ctx.t * 2.0).sin().abs() * 12.0 * bs,
            ),
            Pose::Aiming => (cx + dir * 88.0 * bs * wf, shoulder_y + 6.0 * bs),
            Pose::Reading => (cx + dir * 48.0 * bs * wf, shoulder_y + 38.0 * bs),
            Pose::Phone => (cx + dir * 24.0 * bs, torso_top_y - 44.0 * bs),
            Pose::Embrace => (
                cx + dir * 68.0 * bs * wf,
                shoulder_y + (14.0 - (ctx.t * 3.0).sin() * 4.0) * bs,
            ),
            Pose::Default => match ctx.action {
                Action::Walking | Action::Running => {
                    (cx + arm_swing, hip_y + 6.0 * bs - arm_swing.abs() * 0.3)
                }
                Action::Sitting => (
                    cx + dir * 42.0 * bs * wf,
                    hip_y - 4.0 * bs
                        - if ctx.is_speaking {
                            (ctx.t * 8.0).sin().abs() * 14.0 * bs
                        } else {
                            0.0
                        },
                ),
                Action::Standing => {
                    if ctx.is_speaking {
                        (
                            cx + dir * (48.0 * wf + (ctx.t * 6.0).sin() * 12.0) * bs,
                            shoulder_y + 38.0 * bs - (ctx.t * 8.0).sin().abs() * 22.0 * bs,
                        )
                    } else {
                        (cx + dir * 10.0 * bs * wf, hip_y + 10.0 * bs)
                    }
                }
            },
        };
        canvas.draw_capsule(
            cx + lean_x * 0.5,
            shoulder_y,
            front_hand_x,
            front_hand_y,
            21.0 * bs * limb_w,
            shirt_color,
            outline_col,
            3.5 * bs,
        );
        draw_hand(
            canvas,
            front_hand_x,
            front_hand_y,
            bs,
            limb_w,
            dir,
            skin_color,
            ctx.pose,
            true,
        );

        match ctx.pose {
            Pose::Filming => draw_super8_camera(canvas, front_hand_x, front_hand_y, bs, dir, ctx.t),
            Pose::Aiming => draw_pistol(canvas, front_hand_x, front_hand_y, bs, dir),
            Pose::Smoking => draw_cigarette(canvas, front_hand_x, front_hand_y, bs, dir, ctx.t),
            Pose::Reading => draw_book(canvas, front_hand_x, front_hand_y, bs, dir),
            Pose::Phone => draw_phone_handset(canvas, front_hand_x, front_hand_y, bs, dir),
            _ => {}
        }

        // Neck & Head
        let neck_h = if ctx.age == AgeGroup::Baby { 22.0 } else { 36.0 };
        let head_cx = cx + lean_x;
        canvas.fill_rounded_rect(
            head_cx - 17.0 * bs * limb_w,
            torso_top_y - (neck_h - 10.0) * bs,
            34.0 * bs * limb_w,
            neck_h * bs,
            10.0 * bs,
            skin_color,
            255,
            Some(outline),
        );

        let is_listening = !ctx.is_speaking
            && ctx.char_def.is_some()
            && (ctx.t * 1.1 + ctx.base_cx * 0.01).sin() > 0.35;
        let listener_nod = if is_listening {
            ((ctx.t * 7.5 + ctx.base_cx * 0.02).sin()).max(0.0) * 3.4 * hs
        } else {
            0.0
        };

        let head_r = 76.0 * hs;
        let head_y = torso_top_y - (neck_h - 14.0) * bs - head_r * 0.85 + listener_nod;

        draw_head_base(
            canvas,
            head_cx,
            head_y,
            hs,
            dir,
            skin_color,
            face_shape,
            wf,
        );

        draw_hair(
            canvas,
            head_cx,
            head_y,
            hs * 0.96,
            dir,
            hair_color,
            skin_color,
            hair_style,
            face_shape,
            ctx.age,
        );

        self.draw_head_details(canvas, head_cx, head_y, hs, dir);
        draw_facial_hair(
            canvas,
            head_cx,
            head_y,
            hs,
            dir,
            skin_color,
            hair_color,
            facial_hair,
        );
        draw_face_features(
            canvas,
            head_cx,
            head_y,
            hs,
            dir,
            skin_color,
            eye_color,
            ctx.age,
            ctx.expression,
            has_glasses,
            ctx.mouth_open,
            ctx.blink,
        );
        draw_hat(canvas, head_cx, head_y, hs * 0.93, dir, hat, shirt_color);
    }
}
