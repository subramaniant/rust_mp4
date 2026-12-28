use font8x8::{UnicodeFonts, BASIC_FONTS};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Debug, Deserialize, Serialize)]
struct Config {
    project: Option<serde_json::Value>,
    output: Option<OutputConfig>,
    input: Option<InputConfig>,
    settings: Option<SettingsConfig>,
    metadata: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, Serialize)]
struct OutputConfig {
    filename: Option<String>,
    format: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct InputConfig {
    source: Option<String>,
    directories: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, Serialize)]
struct SettingsConfig {
    quality: Option<f64>,
    duration: Option<u32>,
    compression: Option<bool>,
}

#[derive(Debug, Deserialize, Clone)]
struct SampleData {
    scene: Option<SceneConfig>,
    dialogue: Vec<DialogueLine>,
}

#[derive(Debug, Deserialize, Clone)]
struct SceneConfig {
    show_text: Option<bool>,
    characters: Option<CharactersConfig>,
}

#[derive(Debug, Deserialize, Clone)]
struct CharactersConfig {
    left: Option<CharacterAppearance>,
    right: Option<CharacterAppearance>,
}

#[derive(Debug, Deserialize, Clone)]
struct CharacterAppearance {
    name: Option<String>,
    shirt_color: Option<[u8; 3]>,
    hair_color: Option<[u8; 3]>,
}

#[derive(Debug, Deserialize, Clone)]
struct DialogueLine {
    speaker: String,
    start: f32,
    end: f32,
    text: String,
    expression: Option<String>,
}

const WIDTH: usize = 1280;
const HEIGHT: usize = 720;
const FPS: usize = 30;

struct Canvas {
    w: usize,
    h: usize,
    pixels: Vec<u8>,
}

impl Canvas {
    fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            pixels: vec![0; w * h * 3],
        }
    }

    #[inline]
    fn set_pixel(&mut self, x: i32, y: i32, color: [u8; 3]) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            let idx = (y as usize * self.w + x as usize) * 3;
            self.pixels[idx] = color[0];
            self.pixels[idx + 1] = color[1];
            self.pixels[idx + 2] = color[2];
        }
    }

    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: [u8; 3]) {
        for py in y.max(0)..(y + h).min(self.h as i32) {
            for px in x.max(0)..(x + w).min(self.w as i32) {
                self.set_pixel(px, py, color);
            }
        }
    }

    fn fill_circle(&mut self, cx: i32, cy: i32, r: i32, color: [u8; 3]) {
        let r2 = r * r;
        for py in (cy - r)..=(cy + r) {
            for px in (cx - r)..=(cx + r) {
                let dx = px - cx;
                let dy = py - cy;
                if dx * dx + dy * dy <= r2 {
                    self.set_pixel(px, py, color);
                }
            }
        }
    }

    fn fill_ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, color: [u8; 3]) {
        let rx2 = (rx * rx) as f32;
        let ry2 = (ry * ry) as f32;
        for py in (cy - ry)..=(cy + ry) {
            for px in (cx - rx)..=(cx + rx) {
                let dx = (px - cx) as f32;
                let dy = (py - cy) as f32;
                if (dx * dx) / rx2 + (dy * dy) / ry2 <= 1.0 {
                    self.set_pixel(px, py, color);
                }
            }
        }
    }

    fn fill_rounded_rect(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, color: [u8; 3]) {
        let r = r.min(w / 2).min(h / 2);
        self.fill_rect(x + r, y, w - 2 * r, h, color);
        self.fill_rect(x, y + r, w, h - 2 * r, color);
        self.fill_circle(x + r, y + r, r, color);
        self.fill_circle(x + w - r - 1, y + r, r, color);
        self.fill_circle(x + r, y + h - r - 1, r, color);
        self.fill_circle(x + w - r - 1, y + h - r - 1, r, color);
    }

    fn draw_text(&mut self, x: i32, y: i32, text: &str, scale: i32, color: [u8; 3]) {
        let mut cursor_x = x;
        for ch in text.chars() {
            let glyph = BASIC_FONTS.get(ch).unwrap_or([0; 8]);
            for (row_idx, row) in glyph.iter().enumerate() {
                for col_idx in 0..8 {
                    if (row >> col_idx) & 1 == 1 {
                        self.fill_rect(
                            cursor_x + (col_idx as i32) * scale,
                            y + (row_idx as i32) * scale,
                            scale,
                            scale,
                            color,
                        );
                    }
                }
            }
            cursor_x += 8 * scale + scale;
        }
    }
}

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

fn draw_character(
    canvas: &mut Canvas,
    cx: i32,
    base_y: i32,
    facing_right: bool,
    shirt_color: [u8; 3],
    hair_color: [u8; 3],
    skin_color: [u8; 3],
    mouth_open: i32,
    blink: bool,
    bob_y: i32,
    excited: bool,
) {
    let dir = if facing_right { 1 } else { -1 };
    let outline = [30, 32, 40];

    canvas.fill_circle(cx, base_y - 120 + bob_y, 88, outline);
    canvas.fill_circle(cx, base_y - 120 + bob_y, 82, shirt_color);
    canvas.fill_rect(cx - 88, base_y - 120 + bob_y, 176, 120, outline);
    canvas.fill_rect(cx - 82, base_y - 120 + bob_y, 164, 120, shirt_color);

    canvas.fill_rect(cx - 22, base_y - 235 + bob_y, 44, 45, outline);
    canvas.fill_rect(cx - 17, base_y - 235 + bob_y, 34, 45, skin_color);

    let head_y = base_y - 310 + bob_y;
    canvas.fill_circle(cx, head_y, 86, outline);
    canvas.fill_circle(cx, head_y, 80, skin_color);

    canvas.fill_circle(cx - dir * 8, head_y - 24, 82, outline);
    canvas.fill_circle(cx - dir * 8, head_y - 24, 76, hair_color);
    canvas.fill_circle(cx + dir * 10, head_y + 12, 72, skin_color);

    let eye_x = cx + dir * 32;
    let eye_y = head_y - 12;
    let eye_r = if excited { 17 } else { 15 };
    if blink {
        canvas.fill_rect(eye_x - 14, eye_y - 2, 28, 5, outline);
    } else {
        canvas.fill_circle(eye_x, eye_y, eye_r, outline);
        canvas.fill_circle(eye_x, eye_y, eye_r - 3, [255, 255, 255]);
        canvas.fill_circle(eye_x + dir * 4, eye_y, 6, outline);
        canvas.fill_circle(eye_x + dir * 6, eye_y - 2, 2, [255, 255, 255]);
    }

    let brow_lift = if excited || mouth_open > 4 { -6 } else { 0 };
    canvas.fill_rect(eye_x - 15, eye_y - 26 + brow_lift, 30, 6, outline);

    canvas.fill_circle(cx + dir * 76, head_y + 8, 12, outline);
    canvas.fill_circle(cx + dir * 75, head_y + 8, 9, skin_color);

    let mouth_x = cx + dir * 44;
    let mouth_y = head_y + 38;
    if mouth_open > 2 {
        canvas.fill_ellipse(mouth_x, mouth_y, 18, mouth_open + 3, outline);
        canvas.fill_ellipse(mouth_x, mouth_y, 14, mouth_open, [180, 45, 55]);
        canvas.fill_ellipse(
            mouth_x,
            mouth_y + mouth_open / 2,
            9,
            (mouth_open / 2).max(2),
            [235, 110, 120],
        );
    } else {
        canvas.fill_rect(mouth_x - 16, mouth_y - 2, 32, 5, outline);
        canvas.fill_rect(mouth_x + dir * 12, mouth_y - 5, 5, 5, outline);
    }
}

fn draw_speech_bubble(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    point_left: bool,
    pulse: i32,
    speaker_name: &str,
    text: &str,
    show_text: bool,
) {
    let outline = [35, 40, 50];
    let fill = [255, 255, 255];
    let dir = if point_left { -1 } else { 1 };

    if show_text {
        let lines = wrap_text(text, 26);
        let box_w = 500;
        let box_h = 54 + (lines.len() as i32 * 26);
        let left = cx - box_w / 2;
        let top = cy - box_h / 2;

        canvas.fill_rounded_rect(left - 4, top - 4, box_w + 8, box_h + 8, 22, outline);
        canvas.fill_rounded_rect(left, top, box_w, box_h, 18, fill);

        canvas.fill_circle(cx + dir * 120, top + box_h + 14, 12, outline);
        canvas.fill_circle(cx + dir * 120, top + box_h + 14, 8, fill);
        canvas.fill_circle(cx + dir * 142, top + box_h + 32, 8, outline);
        canvas.fill_circle(cx + dir * 142, top + box_h + 32, 5, fill);

        canvas.draw_text(left + 22, top + 14, speaker_name, 2, [52, 120, 210]);
        for (idx, line) in lines.iter().enumerate() {
            canvas.draw_text(
                left + 22,
                top + 42 + (idx as i32 * 26),
                line,
                2,
                [25, 28, 35],
            );
        }
    } else {
        let word_count = text.split_whitespace().count() as i32;
        let width = (110 + word_count * 8).min(210);
        canvas.fill_ellipse(cx, cy, width, 58, outline);
        canvas.fill_ellipse(cx, cy, width - 6, 52, fill);

        canvas.fill_circle(cx + dir * 85, cy + 56, 14, outline);
        canvas.fill_circle(cx + dir * 85, cy + 56, 10, fill);
        canvas.fill_circle(cx + dir * 108, cy + 76, 9, outline);
        canvas.fill_circle(cx + dir * 108, cy + 76, 6, fill);

        let bars = word_count.clamp(3, 7);
        let start_x = cx - (bars - 1) * 18;
        for i in 0..bars {
            let h = if (pulse + i).rem_euclid(3) == 0 { 26 } else { 14 };
            canvas.fill_rect(start_x + i * 36 - 5, cy - h / 2, 10, h, [65, 130, 225]);
        }
    }
}

fn render_frame(frame_idx: usize, sample: &SampleData) -> Vec<u8> {
    let mut canvas = Canvas::new(WIDTH, HEIGHT);
    let t = frame_idx as f32 / FPS as f32;

    canvas.fill_rect(0, 0, WIDTH as i32, 540, [238, 226, 200]);
    canvas.fill_rect(0, 534, WIDTH as i32, 8, [185, 160, 125]);
    canvas.fill_rect(0, 542, WIDTH as i32, 178, [155, 110, 75]);

    canvas.fill_rect(520, 90, 240, 220, [50, 55, 65]);
    canvas.fill_rect(530, 100, 220, 200, [155, 215, 250]);
    canvas.fill_rect(636, 100, 8, 200, [255, 255, 255]);
    canvas.fill_rect(530, 196, 220, 8, [255, 255, 255]);

    let show_text = sample
        .scene
        .as_ref()
        .and_then(|s| s.show_text)
        .unwrap_or(true);

    let active_line = sample
        .dialogue
        .iter()
        .find(|line| t >= line.start && t < line.end);

    let left_cfg = sample
        .scene
        .as_ref()
        .and_then(|s| s.characters.as_ref())
        .and_then(|c| c.left.as_ref());
    let right_cfg = sample
        .scene
        .as_ref()
        .and_then(|s| s.characters.as_ref())
        .and_then(|c| c.right.as_ref());

    let left_name = left_cfg.and_then(|c| c.name.as_deref()).unwrap_or("Person A");
    let right_name = right_cfg.and_then(|c| c.name.as_deref()).unwrap_or("Person B");
    let left_shirt = left_cfg.and_then(|c| c.shirt_color).unwrap_or([52, 120, 210]);
    let left_hair = left_cfg.and_then(|c| c.hair_color).unwrap_or([55, 40, 35]);
    let right_shirt = right_cfg.and_then(|c| c.shirt_color).unwrap_or([220, 85, 75]);
    let right_hair = right_cfg.and_then(|c| c.hair_color).unwrap_or([140, 65, 35]);

    let mouth_wave = ((t * 18.0).sin().abs() * 14.0) as i32;
    let bob = ((t * 6.0).sin() * 4.0) as i32;

    let (left_talking, right_talking, excited, spoken_text) = match active_line {
        Some(line) => {
            let is_left = line.speaker.eq_ignore_ascii_case("left");
            let is_excited = line
                .expression
                .as_deref()
                .map(|e| e.eq_ignore_ascii_case("excited"))
                .unwrap_or(false);
            (is_left, !is_left, is_excited, line.text.as_str())
        }
        None => (false, false, false, ""),
    };

    draw_character(
        &mut canvas,
        360,
        HEIGHT as i32,
        true,
        left_shirt,
        left_hair,
        [245, 200, 165],
        if left_talking { mouth_wave } else { 0 },
        (frame_idx % 90) < 4,
        if left_talking { bob } else { 0 },
        left_talking && excited,
    );

    draw_character(
        &mut canvas,
        920,
        HEIGHT as i32,
        false,
        right_shirt,
        right_hair,
        [232, 182, 145],
        if right_talking { mouth_wave } else { 0 },
        (frame_idx + 45) % 90 < 4,
        if right_talking { bob } else { 0 },
        right_talking && excited,
    );

    let pulse = (t * 6.0) as i32;
    if left_talking {
        draw_speech_bubble(&mut canvas, 470, 175, true, pulse, left_name, spoken_text, show_text);
    } else if right_talking {
        draw_speech_bubble(&mut canvas, 810, 175, false, pulse, right_name, spoken_text, show_text);
    }

    canvas.pixels
}

/// Generates a WAV voice track synced to dialogue start/end timestamps using Windows SpeechSynthesizer
fn build_dialogue_audio(sample: &SampleData, output_dir: &Path, total_duration: usize) -> Option<std::path::PathBuf> {
    let mut clip_paths = Vec::new();
    let mut filter_parts = Vec::new();
    let mut mix_inputs = Vec::new();

    for (i, line) in sample.dialogue.iter().enumerate() {
        let clip_path = output_dir.join(format!("line_{i}.wav"));
        let safe_text = line.text.replace('\'', "''");
        let is_left = line.speaker.eq_ignore_ascii_case("left");
        let rate = if is_left { 1 } else { 2 };
        let gender_hint = if is_left { "Male" } else { "Female" };

        let ps_script = format!(
            "Add-Type -AssemblyName System.Speech; \
             $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; \
             try {{ $s.SelectVoiceByHints('{gender_hint}') }} catch {{}}; \
             $s.Rate = {rate}; \
             $s.SetOutputToWaveFile('{}'); \
             $s.Speak('{}'); \
             $s.Dispose()",
            clip_path.display(),
            safe_text
        );

        let ok = Command::new("powershell")
            .args(["-NoProfile", "-Command", &ps_script])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);

        if ok && clip_path.exists() {
            let delay_ms = (line.start * 1000.0) as u32;
            let idx = clip_paths.len();
            filter_parts.push(format!("[{idx}:a]adelay={delay_ms}|{delay_ms}[a{idx}]"));
            mix_inputs.push(format!("[a{idx}]"));
            clip_paths.push(clip_path);
        }
    }

    if clip_paths.is_empty() {
        return None;
    }

    let final_wav = output_dir.join("dialogue_mix.wav");
    let filter_complex = format!(
        "{};{}amix=inputs={}:normalize=0[out]",
        filter_parts.join(";"),
        mix_inputs.join(""),
        clip_paths.len()
    );

    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-y");
    for path in &clip_paths {
        cmd.arg("-i").arg(path);
    }
    let dur_str = total_duration.to_string();
    let status = cmd
        .args([
            "-filter_complex",
            &filter_complex,
            "-map",
            "[out]",
            "-t",
            &dur_str,
        ])
        .arg(&final_wav)
        .status();

    for path in &clip_paths {
        let _ = fs::remove_file(path);
    }

    match status {
        Ok(s) if s.success() && final_wav.exists() => Some(final_wav),
        _ => None,
    }
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &str) -> Result<T, String> {
    let file = File::open(path).map_err(|e| format!("Failed to open {path}: {e}"))?;
    let reader = BufReader::new(file);
    serde_json::from_reader(reader).map_err(|e| format!("Invalid JSON in {path}: {e}"))
}

fn main() {
    let config_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "config.json".to_string());

    let config: Config = match read_json(&config_path) {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    };

    let sample_path = config
        .input
        .as_ref()
        .and_then(|i| i.source.as_deref())
        .unwrap_or("sample_data.json");

    let sample_data: SampleData = match read_json(sample_path) {
        Ok(data) => data,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    };

    let output_dir = Path::new("output");
    if let Err(e) = fs::create_dir_all(output_dir) {
        eprintln!("Failed to create output directory: {e}");
        std::process::exit(1);
    }

    let video_filename = config
        .output
        .as_ref()
        .and_then(|o| o.filename.as_deref())
        .unwrap_or("output.mp4");
    let duration = config
        .settings
        .as_ref()
        .and_then(|s| s.duration)
        .unwrap_or(5) as usize;

    let video_path = output_dir.join(video_filename);
    let metadata_path = output_dir.join("metadata.json");

    if let Ok(json) = serde_json::to_string_pretty(&config) {
        let _ = fs::write(&metadata_path, json);
    }

    println!("Generating dialogue voice track from {sample_path}...");
    let audio_wav = build_dialogue_audio(&sample_data, output_dir, duration);

    let total_frames = duration * FPS;
    println!("Streaming {total_frames} frames with audio to ffmpeg...");

    let size_arg = format!("{WIDTH}x{HEIGHT}");
    let fps_arg = FPS.to_string();
    let mut ffmpeg_cmd = Command::new("ffmpeg");
    ffmpeg_cmd.args([
        "-y",
        "-f",
        "rawvideo",
        "-pixel_format",
        "rgb24",
        "-video_size",
        &size_arg,
        "-framerate",
        &fps_arg,
        "-i",
        "-",
    ]);

    if let Some(ref wav_path) = audio_wav {
        ffmpeg_cmd.arg("-i").arg(wav_path);
        ffmpeg_cmd.args([
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-b:a",
            "128k",
            "-shortest",
        ]);
    } else {
        println!("Warning: TTS audio unavailable; encoding video only.");
        ffmpeg_cmd.args([
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            "-pix_fmt",
            "yuv420p",
        ]);
    }

    let mut child = ffmpeg_cmd
        .arg(&video_path)
        .stdin(Stdio::piped())
        .spawn()
        .expect("Failed to start ffmpeg");

    {
        let mut stdin = child.stdin.take().expect("Failed to open ffmpeg stdin");
        let chunk_size = 15;
        for start in (0..total_frames).step_by(chunk_size) {
            let end = (start + chunk_size).min(total_frames);
            let batch: Vec<Vec<u8>> = (start..end)
                .into_par_iter()
                .map(|idx| render_frame(idx, &sample_data))
                .collect();
            for frame in &batch {
                stdin
                    .write_all(frame)
                    .expect("Failed to write frame to ffmpeg");
            }
        }
    }

    let status = child.wait().expect("Failed waiting on ffmpeg");
    if let Some(wav_path) = audio_wav {
        let _ = fs::remove_file(wav_path);
    }

    if status.success() {
        println!("Created {} with dialogue audio!", video_path.display());
    } else {
        eprintln!("ffmpeg exited with status: {status}");
    }
}
