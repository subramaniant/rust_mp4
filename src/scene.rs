use crate::canvas::VectorCanvas;
use crate::character::draw_character;
use crate::models::{Action, SampleData};
use ab_glyph::FontArc;

pub const WIDTH: u32 = 1280;
pub const HEIGHT: u32 = 720;

fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if current.is_empty() {
            current.push_str(word);
        } else if current.len() + 1 + word.len() <= max_chars {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(current);
            current = word.to_string();
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn draw_moai_silhouette(canvas: &mut VectorCanvas, x: f32, base_y: f32, scale: f32, color: [u8; 3]) {
    let w = 46.0 * scale;
    let h = 115.0 * scale;
    let top_y = base_y - h;
    // Torso & head
    canvas.fill_rounded_rect(x - w * 0.5, top_y, w, h, 8.0 * scale, color, 255, None);
    // Brow ridge & nose projection
    canvas.fill_rounded_rect(
        x - w * 0.55,
        top_y + 18.0 * scale,
        w * 1.1,
        12.0 * scale,
        4.0 * scale,
        color,
        255,
        None,
    );
    canvas.fill_rounded_rect(
        x - 6.0 * scale,
        top_y + 24.0 * scale,
        14.0 * scale,
        36.0 * scale,
        4.0 * scale,
        color,
        255,
        None,
    );
}

fn draw_wild_horse(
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

    // Neck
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

    // Mane along back of neck
    canvas.draw_line(
        neck_base_x - dir * 6.0 * scale,
        neck_base_y - 4.0 * scale,
        head_x - dir * 7.0 * scale,
        head_y + 2.0 * scale,
        7.0 * scale,
        mane,
    );

    // Head & muzzle
    canvas.fill_circle(head_x, head_y, 11.5 * scale, coat, None);
    let muzzle_x = head_x + dir * 15.0 * scale;
    let muzzle_y = head_y + 8.0 * scale;
    canvas.draw_line(head_x, head_y + 2.0 * scale, muzzle_x, muzzle_y, 12.0 * scale, coat);
    canvas.fill_circle(muzzle_x, muzzle_y, 6.0 * scale, coat, None);

    // Ears
    canvas.draw_line(
        head_x - dir * 2.0 * scale,
        head_y - 8.0 * scale,
        head_x - dir * 4.0 * scale,
        head_y - 18.0 * scale,
        4.0 * scale,
        coat,
    );
}

fn draw_sky_and_celestial(canvas: &mut VectorCanvas, is_night: bool, is_dusk: bool) {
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
        canvas.fill_circle(960.0, 120.0, 46.0, [255, 225, 85], Some(([245, 195, 50], 4.0)));
        for (cx, cy, r) in [
            (240.0, 115.0, 34.0),
            (278.0, 108.0, 42.0),
            (316.0, 118.0, 30.0),
        ] {
            canvas.fill_circle(cx, cy, r, [255, 255, 255], None);
        }
    }
}

fn draw_background(canvas: &mut VectorCanvas, bg: &str, t: f32) {
    let tag = bg.to_ascii_lowercase();
    let is_night = tag.contains("night");
    let is_dusk = tag.contains("dusk") || tag.contains("sunset");

    let (horse_coat, horse_mane) = if is_night {
        ([52, 42, 38], [28, 22, 20])
    } else if is_dusk {
        ([92, 62, 45], [45, 30, 22])
    } else {
        ([125, 82, 52], [55, 36, 24])
    };

    if tag.contains("moai") || tag.contains("quarry") {
        draw_sky_and_celestial(canvas, is_night, is_dusk);
        let sea = if is_night { [25, 45, 75] } else { [55, 135, 195] };
        canvas.fill_rect(0.0, 420.0, WIDTH as f32, 120.0, sea);

        let hill = if is_night { [40, 65, 45] } else { [85, 165, 75] };
        let fg = if is_night { [32, 52, 36] } else { [75, 148, 65] };
        canvas.fill_ellipse(420.0, 540.0, 560.0, 140.0, hill, None);
        canvas.fill_rect(0.0, 534.0, WIDTH as f32, 186.0, fg);

        // Standing Moai statues along the ridge
        let stone = if is_night { [70, 75, 85] } else { [125, 122, 118] };
        draw_moai_silhouette(canvas, 210.0, 495.0, 0.95, stone);
        draw_moai_silhouette(canvas, 340.0, 485.0, 1.15, stone);
        draw_moai_silhouette(canvas, 960.0, 490.0, 1.05, stone);
        draw_moai_silhouette(canvas, 1100.0, 505.0, 0.85, stone);

        // Procedural wild horses idling among the Moai
        draw_wild_horse(canvas, 135.0, 536.0, 0.88, true, horse_coat, horse_mane, t, 0.0);
        draw_wild_horse(canvas, 1175.0, 540.0, 0.82, false, horse_coat, horse_mane, t, 2.1);
    } else if tag.contains("beach") {
        draw_sky_and_celestial(canvas, is_night, is_dusk);
        let sea = if is_night { [24, 52, 88] } else { [45, 155, 215] };
        let sand = if is_night { [135, 120, 95] } else { [238, 212, 155] };
        canvas.fill_rect(0.0, 410.0, WIDTH as f32, 115.0, sea);
        canvas.fill_rect(0.0, 520.0, WIDTH as f32, 200.0, sand);

        // Anakena Moai with red pukao topknots
        let stone = if is_night { [75, 78, 88] } else { [135, 130, 125] };
        let pukao = if is_night { [95, 45, 40] } else { [165, 70, 55] };
        for (mx, sc) in [(220.0, 0.9), (320.0, 0.95), (1040.0, 0.9)] {
            draw_moai_silhouette(canvas, mx, 522.0, sc, stone);
            canvas.fill_rounded_rect(
                mx - 18.0 * sc,
                522.0 - 130.0 * sc,
                36.0 * sc,
                18.0 * sc,
                5.0,
                pukao,
                255,
                None,
            );
        }
    } else if tag.contains("road") {
        draw_sky_and_celestial(canvas, is_night, is_dusk);
        let sea = if is_night { [25, 45, 75] } else { [55, 135, 195] };
        let grass = if is_night { [35, 58, 40] } else { [85, 168, 75] };
        canvas.fill_rect(0.0, 420.0, WIDTH as f32, 95.0, sea);
        canvas.fill_rect(0.0, 515.0, WIDTH as f32, 45.0, grass);

        // Distinctive wild horse standing on the grassy coastal roadside
        draw_wild_horse(canvas, 1080.0, 545.0, 0.95, false, horse_coat, horse_mane, t, 1.0);

        // Coastal asphalt road
        canvas.fill_rect(0.0, 560.0, WIDTH as f32, 160.0, [58, 62, 70]);
        for i in 0..10 {
            canvas.fill_rect(40.0 + i as f32 * 130.0, 635.0, 70.0, 8.0, [235, 200, 75]);
        }
    } else if tag.contains("airplane") || tag.contains("plane") {
        canvas.fill_rect(0.0, 0.0, WIDTH as f32, 540.0, [225, 230, 238]);
        canvas.fill_rounded_rect(
            40.0,
            25.0,
            1200.0,
            75.0,
            14.0,
            [200, 208, 220],
            255,
            Some(([150, 160, 175], 3.0)),
        );
        for wx in [220.0, 480.0, 800.0, 1060.0] {
            canvas.fill_rounded_rect(
                wx - 42.0,
                165.0,
                84.0,
                125.0,
                38.0,
                [135, 205, 250],
                255,
                Some(([165, 175, 190], 7.0)),
            );
        }
        canvas.fill_rect(0.0, 540.0, WIDTH as f32, 180.0, [65, 80, 115]);
    } else if tag.contains("airport") {
        canvas.fill_rect(0.0, 0.0, WIDTH as f32, 540.0, [215, 222, 230]);
        canvas.fill_rect(80.0, 70.0, 1120.0, 340.0, [155, 215, 250]);
        canvas.fill_rect(80.0, 340.0, 1120.0, 70.0, [110, 115, 125]);
        for gx in [360.0, 640.0, 920.0] {
            canvas.draw_line(gx, 70.0, gx, 410.0, 8.0, [75, 82, 95]);
        }
        canvas.fill_rounded_rect(510.0, 20.0, 260.0, 38.0, 6.0, [35, 55, 95], 255, None);
        canvas.fill_rect(0.0, 540.0, WIDTH as f32, 180.0, [175, 182, 190]);
    } else if tag.contains("cia") || tag.contains("office") {
        canvas.fill_rect(0.0, 0.0, WIDTH as f32, 540.0, [165, 125, 85]);
        canvas.fill_rect(0.0, 360.0, WIDTH as f32, 180.0, [120, 85, 52]);
        canvas.fill_rounded_rect(
            500.0,
            85.0,
            280.0,
            210.0,
            8.0,
            [180, 220, 245],
            255,
            Some(([65, 45, 30], 8.0)),
        );
        for by in 0..8 {
            canvas.draw_line(
                506.0,
                105.0 + by as f32 * 24.0,
                774.0,
                105.0 + by as f32 * 24.0,
                3.0,
                [235, 235, 230],
            );
        }
        canvas.fill_rect(0.0, 540.0, WIDTH as f32, 180.0, [85, 95, 80]);
    } else if tag.contains("restaurant") || tag.contains("bar") {
        let wall = if tag.contains("bar") {
            [75, 48, 42]
        } else {
            [225, 195, 160]
        };
        let floor = if tag.contains("bar") {
            [55, 38, 32]
        } else {
            [135, 85, 60]
        };
        canvas.fill_rect(0.0, 0.0, WIDTH as f32, 540.0, wall);
        for lx in [340.0, 640.0, 940.0] {
            canvas.draw_line(lx, 0.0, lx, 95.0, 4.0, [40, 40, 45]);
            canvas.fill_circle(lx, 105.0, 22.0, [255, 215, 110], None);
        }
        canvas.fill_rect(0.0, 540.0, WIDTH as f32, 180.0, floor);
    } else if tag == "park" {
        draw_sky_and_celestial(canvas, false, false);
        canvas.fill_rect(0.0, 534.0, WIDTH as f32, 10.0, [70, 150, 65]);
        canvas.fill_rect(0.0, 544.0, WIDTH as f32, 176.0, [95, 185, 85]);
    } else if tag == "night" {
        draw_sky_and_celestial(canvas, true, false);
        canvas.fill_rect(0.0, 534.0, WIDTH as f32, 8.0, [60, 70, 95]);
        canvas.fill_rect(0.0, 542.0, WIDTH as f32, 178.0, [45, 50, 70]);
    } else {
        let wall = if is_night {
            [135, 130, 125]
        } else {
            [238, 226, 200]
        };
        let window_sky = if is_night {
            [25, 35, 65]
        } else {
            [155, 215, 250]
        };
        canvas.fill_rect(0.0, 0.0, WIDTH as f32, 540.0, wall);
        canvas.fill_rect(0.0, 534.0, WIDTH as f32, 8.0, [185, 160, 125]);
        canvas.fill_rect(0.0, 542.0, WIDTH as f32, 178.0, [155, 110, 75]);
        canvas.fill_rounded_rect(
            522.0,
            92.0,
            236.0,
            216.0,
            14.0,
            window_sky,
            255,
            Some(([55, 60, 72], 8.0)),
        );
        canvas.draw_line(640.0, 96.0, 640.0, 304.0, 7.0, [255, 255, 255]);
        canvas.draw_line(526.0, 200.0, 754.0, 200.0, 7.0, [255, 255, 255]);
    }
}

fn draw_speech_bubble(
    canvas: &mut VectorCanvas,
    font: Option<&FontArc>,
    speaker_x: f32,
    pointing_right: bool,
    pulse: i32,
    speaker_name: &str,
    text: &str,
    show_text: bool,
) {
    let outline = ([35, 40, 50], 4.5);
    let fill = [255, 255, 255];

    if show_text {
        if let Some(f) = font {
            let lines = wrap_text(text, 38);
            let box_w = 540.0;
            let line_height = 29.0;
            let box_h = 60.0 + (lines.len() as f32 * line_height);

            let desired_cx = if pointing_right {
                speaker_x + 110.0
            } else {
                speaker_x - 110.0
            };
            let cx = desired_cx.clamp(box_w * 0.5 + 24.0, WIDTH as f32 - box_w * 0.5 - 24.0);
            let left = cx - box_w * 0.5;
            let top = 65.0;

            canvas.fill_rounded_rect(
                left + 6.0,
                top + 8.0,
                box_w,
                box_h,
                24.0,
                [20, 25, 35],
                45,
                None,
            );
            canvas.fill_rounded_rect(left, top, box_w, box_h, 24.0, fill, 255, Some(outline));

            let tail1_x = (speaker_x * 0.65 + cx * 0.35).clamp(left + 30.0, left + box_w - 30.0);
            let tail2_x = (speaker_x * 0.82 + cx * 0.18).clamp(40.0, WIDTH as f32 - 40.0);
            canvas.fill_circle(tail1_x, top + box_h + 14.0, 9.5, fill, Some(outline));
            canvas.fill_circle(tail2_x, top + box_h + 31.0, 6.0, fill, Some(outline));

            canvas.draw_ttf_text(f, left + 22.0, top + 14.0, speaker_name, 22.0, [52, 120, 210]);
            for (idx, line) in lines.iter().enumerate() {
                canvas.draw_ttf_text(
                    f,
                    left + 22.0,
                    top + 45.0 + (idx as f32 * line_height),
                    line,
                    24.0,
                    [25, 28, 35],
                );
            }
            return;
        }
    }

    let word_count = text.split_whitespace().count() as f32;
    let rx = (110.0 + word_count * 8.0).min(200.0);
    let cx = speaker_x.clamp(rx + 30.0, WIDTH as f32 - rx - 30.0);
    let cy = 145.0;

    canvas.fill_ellipse(cx + 5.0, cy + 7.0, rx, 52.0, [20, 25, 35], None);
    canvas.fill_ellipse(cx, cy, rx, 52.0, fill, Some(outline));
    canvas.fill_circle(speaker_x, cy + 54.0, 10.0, fill, Some(outline));
    canvas.fill_circle(speaker_x, cy + 73.0, 6.5, fill, Some(outline));

    let bars = (word_count as i32).clamp(3, 7);
    let start_x = cx - (bars - 1) as f32 * 18.0;
    for i in 0..bars {
        let h = if (pulse + i).rem_euclid(3) == 0 {
            26.0
        } else {
            14.0
        };
        canvas.fill_rounded_rect(
            start_x + i as f32 * 36.0 - 5.0,
            cy - h * 0.5,
            10.0,
            h,
            5.0,
            [65, 130, 225],
            255,
            None,
        );
    }
}

pub fn render_frame(
    frame_idx: usize,
    fps: usize,
    sample: &SampleData,
    font: Option<&FontArc>,
) -> Vec<u8> {
    let mut canvas = VectorCanvas::new(WIDTH, HEIGHT);
    let t = frame_idx as f32 / fps as f32;

    let active_scene = sample
        .scenes
        .iter()
        .find(|s| t >= s.start && t < s.end)
        .or_else(|| sample.scenes.last());

    let bg = active_scene
        .and_then(|s| s.background.as_deref())
        .unwrap_or("room");
    draw_background(&mut canvas, bg, t);

    let show_text = active_scene.and_then(|s| s.show_text).unwrap_or(true);
    let scene_raw_action = active_scene.and_then(|s| s.action.as_deref());
    let scene_default_action = Action::from_str(scene_raw_action);

    let active_line = active_scene.and_then(|s| {
        s.dialogue
            .iter()
            .find(|line| t >= line.start && t < line.end)
    });

    let visible_ids: Vec<String> = match active_scene {
        Some(scene) if !scene.cast.is_empty() => scene.cast.clone(),
        Some(scene) => {
            let mut ids: Vec<String> = Vec::new();
            for line in &scene.dialogue {
                if !ids.iter().any(|id| id.eq_ignore_ascii_case(&line.speaker)) {
                    ids.push(line.speaker.clone());
                }
            }
            if ids.is_empty() {
                sample.cast.keys().cloned().collect()
            } else {
                ids
            }
        }
        None => Vec::new(),
    };

    let count = visible_ids.len();
    let stage_scale = match count {
        0..=2 => 1.0,
        3 => 0.90,
        _ => 0.80,
    };

    let (active_speaker_id, spoken_text, mouth_open) = match active_line {
        Some(line) => {
            let rel_frame = ((t - line.start).max(0.0) * fps as f32) as usize;
            let amp = if let Some(&val) = line.mouth_envelope.get(rel_frame) {
                val
            } else if !line.mouth_envelope.is_empty() {
                0.0
            } else {
                (t * 18.0).sin().abs()
            };
            (Some(line.speaker.as_str()), line.text.as_str(), amp * 16.0)
        }
        None => (None, "", 0.0),
    };

    let active_expression = active_line.and_then(|l| l.expression.as_deref());
    let active_line_action = active_line.and_then(|l| l.action.as_deref());
    let mut active_bubble_info: Option<(f32, bool, String)> = None;

    for (i, char_id) in visible_ids.iter().enumerate() {
        let char_def = sample.cast.get(char_id).or_else(|| {
            sample
                .cast
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(char_id))
                .map(|(_, v)| v)
        });

        let display_name = char_def
            .and_then(|c| c.name.as_deref())
            .unwrap_or(char_id);

        let base_cx = if count <= 1 {
            WIDTH as f32 * 0.5
        } else {
            let margin = 220.0;
            let span = WIDTH as f32 - 2.0 * margin;
            margin + span * (i as f32 / (count - 1) as f32)
        };

        let default_facing_right = base_cx < WIDTH as f32 * 0.52;
        let is_speaking = active_speaker_id
            .map(|sp| sp.eq_ignore_ascii_case(char_id))
            .unwrap_or(false);

        let char_action = if is_speaking {
            active_line_action
                .map(|a| Action::from_str(Some(a)))
                .unwrap_or(scene_default_action)
        } else {
            scene_default_action
        };

        let raw_action = if is_speaking {
            active_line_action.or(scene_raw_action)
        } else {
            scene_raw_action
        };

        let blink = ((frame_idx + i * 37) % 90) < 4;

        draw_character(
            &mut canvas,
            base_cx,
            HEIGHT as f32 - 12.0,
            WIDTH as f32,
            stage_scale,
            default_facing_right,
            char_def,
            char_action,
            raw_action,
            t,
            is_speaking,
            if is_speaking { mouth_open } else { 0.0 },
            blink,
            active_expression,
        );

        if is_speaking {
            let current_x = match char_action {
                Action::Walking => {
                    (base_cx + (t * 1.4).sin() * 90.0).clamp(160.0, WIDTH as f32 - 160.0)
                }
                Action::Running => {
                    (base_cx + (t * 2.6).sin() * 140.0).clamp(160.0, WIDTH as f32 - 160.0)
                }
                _ => base_cx,
            };
            active_bubble_info = Some((current_x, default_facing_right, display_name.to_string()));
        }
    }

    if let Some((speaker_x, pointing_right, speaker_name)) = active_bubble_info {
        let pulse = (t * 6.0) as i32;
        draw_speech_bubble(
            &mut canvas,
            font,
            speaker_x,
            pointing_right,
            pulse,
            &speaker_name,
            spoken_text,
            show_text,
        );
    }

    canvas.into_rgb24()
}
