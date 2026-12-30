mod backgrounds;
mod props;
mod ui;

use crate::canvas::VectorCanvas;
use crate::character::draw_character;
use crate::models::{Action, SampleData};
use ab_glyph::FontArc;
use backgrounds::draw_background;
use ui::{draw_speech_bubble, draw_title_card};

pub const WIDTH: u32 = 1280;
pub const HEIGHT: u32 = 720;
const SCENE_FADE_SECS: f32 = 0.35;

#[derive(Copy, Clone, PartialEq)]
enum CameraShot {
    Wide,
    Medium,
    Closeup,
}

impl CameraShot {
    fn from_opt(s: Option<&str>) -> Self {
        match s.unwrap_or("wide").to_ascii_lowercase().as_str() {
            "medium" | "med" | "mid" => Self::Medium,
            "closeup" | "close" | "cu" => Self::Closeup,
            _ => Self::Wide,
        }
    }

    fn zoom_and_focus_y(self) -> (f32, f32) {
        match self {
            Self::Wide => (1.0, HEIGHT as f32 * 0.5),
            Self::Medium => (1.22, HEIGHT as f32 * 0.44),
            Self::Closeup => (1.48, HEIGHT as f32 * 0.36),
        }
    }
}

fn slot_base_x(index: usize, count: usize) -> f32 {
    if count <= 1 {
        WIDTH as f32 * 0.5
    } else {
        let margin = 220.0;
        let span = WIDTH as f32 - 2.0 * margin;
        margin + span * (index as f32 / (count - 1) as f32)
    }
}

fn live_character_x(base_cx: f32, action: Action, t: f32) -> f32 {
    match action {
        Action::Walking => (base_cx + (t * 1.4).sin() * 90.0).clamp(160.0, WIDTH as f32 - 160.0),
        Action::Running => (base_cx + (t * 2.6).sin() * 140.0).clamp(160.0, WIDTH as f32 - 160.0),
        _ => base_cx,
    }
}

fn apply_camera_transform_sized(
    world_rgb: &[u8],
    out_w: u32,
    out_h: u32,
    zoom: f32,
    focus_x: f32,
    focus_y: f32,
) -> (Vec<u8>, f32) {
    let src_w = WIDTH as f32;
    let src_h = HEIGHT as f32;
    let dst_w = out_w as f32;
    let dst_h = out_h as f32;

    // Fit full stage height into output height, scaling width proportionally for 9:16 vs 16:9
    let base_scale = dst_h / src_h;
    let eff_zoom = base_scale * zoom;

    let half_vw = (dst_w * 0.5) / eff_zoom;
    let half_vh = (dst_h * 0.5) / eff_zoom;

    let cx = focus_x.clamp(half_vw, src_w - half_vw);
    let cy = focus_y.clamp(half_vh, src_h - half_vh);
    let view_left = cx - half_vw;
    let view_top = cy - half_vh;

    let mut out = vec![0u8; (out_w * out_h * 3) as usize];
    let src_stride = (WIDTH * 3) as usize;
    let dst_stride = (out_w * 3) as usize;

    for dy in 0..out_h {
        let sy = (view_top + (dy as f32 + 0.5) / eff_zoom)
            .floor()
            .clamp(0.0, src_h - 1.0) as usize;
        let src_row = sy * src_stride;
        let dst_row = (dy as usize) * dst_stride;

        for dx in 0..out_w {
            let sx = (view_left + (dx as f32 + 0.5) / eff_zoom)
                .floor()
                .clamp(0.0, src_w - 1.0) as usize;
            let s_idx = src_row + sx * 3;
            let d_idx = dst_row + (dx as usize) * 3;
            out[d_idx..d_idx + 3].copy_from_slice(&world_rgb[s_idx..s_idx + 3]);
        }
    }

    let screen_speaker_x = ((focus_x - view_left) * eff_zoom).clamp(80.0, dst_w - 80.0);
    (out, screen_speaker_x)
}

fn scene_fade_alpha(t: f32, scene_start: f32, scene_end: f32) -> u8 {
    let dur = (scene_end - scene_start).max(0.0);
    if dur <= 0.01 {
        return 0;
    }

    let fade_len = SCENE_FADE_SECS.min(dur * 0.45);
    let since_start = (t - scene_start).max(0.0);
    let until_end = (scene_end - t).max(0.0);

    let fade_in_darkness = if since_start < fade_len {
        1.0 - (since_start / fade_len)
    } else {
        0.0
    };

    let fade_out_darkness = if until_end < fade_len {
        1.0 - (until_end / fade_len)
    } else {
        0.0
    };

    (fade_in_darkness.max(fade_out_darkness).clamp(0.0, 1.0) * 255.0).round() as u8
}

#[allow(dead_code)]
pub fn render_frame(
    frame_idx: usize,
    fps: usize,
    sample: &SampleData,
    font: Option<&FontArc>,
) -> Vec<u8> {
    render_frame_sized(frame_idx, fps, sample, font, WIDTH, HEIGHT)
}

pub fn render_frame_sized(
    frame_idx: usize,
    fps: usize,
    sample: &SampleData,
    font: Option<&FontArc>,
    out_w: u32,
    out_h: u32,
) -> Vec<u8> {
    let t = frame_idx as f32 / fps as f32;

    let active_scene = sample
        .scenes
        .iter()
        .find(|s| t >= s.start && t < s.end)
        .or_else(|| sample.scenes.last());

    // Render full-screen opening/closing title card natively at (out_w x out_h)
    if let Some(scene) = active_scene {
        if let Some(ref title_text) = scene.title {
            let mut card_canvas = VectorCanvas::new(out_w, out_h);
            draw_title_card(&mut card_canvas, font, title_text, scene.subtitle.as_deref());
            let mut card_rgb = card_canvas.into_rgb24();
            let fade_alpha = scene_fade_alpha(t, scene.start, scene.end);
            if fade_alpha > 0 {
                let keep = (255 - fade_alpha as u32) as u32;
                for byte in card_rgb.iter_mut() {
                    *byte = ((*byte as u32 * keep) / 255) as u8;
                }
            }
            return card_rgb;
        }
    }

    let mut world_canvas = VectorCanvas::new(WIDTH, HEIGHT);
    let bg = active_scene
        .and_then(|s| s.background.as_deref())
        .unwrap_or("room");
    draw_background(&mut world_canvas, bg, t);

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

    let active_speaker_x: Option<f32> = active_speaker_id.and_then(|sp_id| {
        visible_ids
            .iter()
            .position(|id| id.eq_ignore_ascii_case(sp_id))
            .map(|idx| {
                let sp_base_x = slot_base_x(idx, count);
                let sp_action = active_line_action
                    .map(|a| Action::from_str(Some(a)))
                    .unwrap_or(scene_default_action);
                live_character_x(sp_base_x, sp_action, t)
            })
    });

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

        let base_cx = slot_base_x(i, count);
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

        let facing_override = if is_speaking {
            active_line
                .and_then(|l| l.facing.as_deref())
                .or_else(|| active_scene.and_then(|s| s.facing.as_deref()))
        } else {
            active_scene.and_then(|s| s.facing.as_deref())
        };

        let facing_right = match facing_override.map(|f| f.to_ascii_lowercase()).as_deref() {
            Some("right") => true,
            Some("left") => false,
            _ if is_speaking => base_cx < WIDTH as f32 * 0.52,
            _ => {
                if let Some(sp_x) = active_speaker_x {
                    let my_x = live_character_x(base_cx, char_action, t);
                    if (sp_x - my_x).abs() > 12.0 {
                        sp_x > my_x
                    } else {
                        base_cx < WIDTH as f32 * 0.52
                    }
                } else {
                    base_cx < WIDTH as f32 * 0.52
                }
            }
        };

        let blink = ((frame_idx + i * 37) % 90) < 4;

        let char_expression = if is_speaking {
            active_expression
        } else if active_speaker_x.is_some() {
            Some("listening")
        } else {
            None
        };

        draw_character(
            &mut world_canvas,
            base_cx,
            HEIGHT as f32 - 12.0,
            WIDTH as f32,
            stage_scale,
            facing_right,
            char_def,
            char_action,
            raw_action,
            t,
            is_speaking,
            if is_speaking { mouth_open } else { 0.0 },
            blink,
            char_expression,
        );

        if is_speaking {
            let current_x = live_character_x(base_cx, char_action, t);
            active_bubble_info = Some((current_x, facing_right, display_name.to_string()));
        }
    }

    if let Some(weather_str) = active_scene.and_then(|s| s.weather.as_deref()) {
        props::draw_weather(&mut world_canvas, weather_str, t);
    }

    let shot_str = active_line
        .and_then(|l| l.shot.as_deref())
        .or_else(|| active_scene.and_then(|s| s.shot.as_deref()));
    let shot = CameraShot::from_opt(shot_str);
    let (target_zoom, target_focus_y) = shot.zoom_and_focus_y();

    let ease = if let Some(line) = active_line {
        let p = ((t - line.start) / 0.35).clamp(0.0, 1.0);
        1.0 - (1.0 - p).powi(3)
    } else {
        1.0
    };

    let zoom = 1.0 + (target_zoom - 1.0) * ease;
    let world_speaker_x = active_bubble_info
        .as_ref()
        .map(|(x, _, _)| *x)
        .unwrap_or(WIDTH as f32 * 0.5);
    let focus_x = WIDTH as f32 * 0.5 + (world_speaker_x - WIDTH as f32 * 0.5) * ease;
    let focus_y = HEIGHT as f32 * 0.5 + (target_focus_y - HEIGHT as f32 * 0.5) * ease;

    let world_rgb = world_canvas.into_rgb24();
    let (mut final_rgb, screen_speaker_x) =
        apply_camera_transform_sized(&world_rgb, out_w, out_h, zoom, focus_x, focus_y);

    if let Some((_, pointing_right, speaker_name)) = active_bubble_info {
        let mut ui_canvas = VectorCanvas::new(out_w, out_h);
        let pulse = (t * 6.0) as i32;
        draw_speech_bubble(
            &mut ui_canvas,
            font,
            screen_speaker_x,
            pointing_right,
            pulse,
            &speaker_name,
            spoken_text,
            show_text,
        );
        let ui_rgba = ui_canvas.pixmap.data();
        for (px_idx, rgba) in ui_rgba.chunks_exact(4).enumerate() {
            let a = rgba[3] as u32;
            if a > 0 {
                let dst = px_idx * 3;
                let inv_a = 255 - a;
                final_rgb[dst] = ((rgba[0] as u32 * 255 + final_rgb[dst] as u32 * inv_a) / 255) as u8;
                final_rgb[dst + 1] =
                    ((rgba[1] as u32 * 255 + final_rgb[dst + 1] as u32 * inv_a) / 255) as u8;
                final_rgb[dst + 2] =
                    ((rgba[2] as u32 * 255 + final_rgb[dst + 2] as u32 * inv_a) / 255) as u8;
            }
        }
    }

    if let Some(scene) = active_scene {
        let fade_alpha = scene_fade_alpha(t, scene.start, scene.end);
        if fade_alpha > 0 {
            let keep = (255 - fade_alpha as u32) as u32;
            for byte in final_rgb.iter_mut() {
                *byte = ((*byte as u32 * keep) / 255) as u8;
            }
        }
    }

    final_rgb
}
