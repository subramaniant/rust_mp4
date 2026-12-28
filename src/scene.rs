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

fn draw_background(canvas: &mut VectorCanvas, bg: &str) {
    match bg.to_ascii_lowercase().as_str() {
        "park" => {
            canvas.fill_rect(0.0, 0.0, WIDTH as f32, 540.0, [145, 210, 250]);
            canvas.fill_circle(640.0, 130.0, 50.0, [255, 225, 85], Some(([245, 195, 50], 4.0)));
            for (cx, cy, r) in [
                (260.0, 120.0, 36.0),
                (298.0, 114.0, 44.0),
                (336.0, 122.0, 32.0),
            ] {
                canvas.fill_circle(cx, cy, r, [255, 255, 255], None);
            }
            canvas.fill_rect(0.0, 534.0, WIDTH as f32, 10.0, [70, 150, 65]);
            canvas.fill_rect(0.0, 544.0, WIDTH as f32, 176.0, [95, 185, 85]);
        }
        "night" => {
            canvas.fill_rect(0.0, 0.0, WIDTH as f32, 540.0, [25, 32, 60]);
            canvas.fill_circle(640.0, 130.0, 44.0, [245, 240, 195], None);
            for (sx, sy) in [
                (220.0, 90.0),
                (410.0, 140.0),
                (850.0, 100.0),
                (1040.0, 155.0),
                (530.0, 75.0),
            ] {
                canvas.fill_circle(sx, sy, 4.0, [255, 255, 220], None);
            }
            canvas.fill_rect(0.0, 534.0, WIDTH as f32, 8.0, [60, 70, 95]);
            canvas.fill_rect(0.0, 542.0, WIDTH as f32, 178.0, [45, 50, 70]);
        }
        _ => {
            canvas.fill_rect(0.0, 0.0, WIDTH as f32, 540.0, [238, 226, 200]);
            canvas.fill_rect(0.0, 534.0, WIDTH as f32, 8.0, [185, 160, 125]);
            canvas.fill_rect(0.0, 542.0, WIDTH as f32, 178.0, [155, 110, 75]);
            canvas.fill_rounded_rect(
                522.0,
                92.0,
                236.0,
                216.0,
                14.0,
                [155, 215, 250],
                255,
                Some(([55, 60, 72], 8.0)),
            );
            canvas.draw_line(640.0, 96.0, 640.0, 304.0, 7.0, [255, 255, 255]);
            canvas.draw_line(526.0, 200.0, 754.0, 200.0, 7.0, [255, 255, 255]);
        }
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
            let lines = wrap_text(text, 30);
            let box_w = 480.0;
            let line_height = 29.0;
            let box_h = 60.0 + (lines.len() as f32 * line_height);

            let desired_cx = if pointing_right {
                speaker_x + 110.0
            } else {
                speaker_x - 110.0
            };
            let cx = desired_cx.clamp(box_w * 0.5 + 24.0, WIDTH as f32 - box_w * 0.5 - 24.0);
            let left = cx - box_w * 0.5;
            let top = 75.0;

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
    draw_background(&mut canvas, bg);

    let show_text = active_scene.and_then(|s| s.show_text).unwrap_or(true);
    let scene_default_action = Action::from_str(active_scene.and_then(|s| s.action.as_deref()));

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

        let excited = is_speaking
            && active_expression
                .map(|e| e.eq_ignore_ascii_case("excited"))
                .unwrap_or(false);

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
            t,
            is_speaking,
            if is_speaking { mouth_open } else { 0.0 },
            blink,
            excited,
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
