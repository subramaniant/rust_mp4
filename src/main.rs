mod audio;
mod canvas;
mod character;
mod models;
mod scene;

use audio::prepare_timeline_and_audio;
use canvas::load_system_font;
use models::{read_json, Config, SampleData};
use rayon::prelude::*;
use scene::{render_frame_sized, HEIGHT, WIDTH};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Instant;

const FPS: usize = 30;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let is_vertical = args
        .iter()
        .any(|a| a == "--vertical" || a == "-v" || a == "--shorts");
    let config_path = args
        .iter()
        .find(|a| !a.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| "config.json".to_string());

    let (out_w, out_h) = if is_vertical {
        (720, 1280)
    } else {
        (WIDTH, HEIGHT)
    };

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

    let mut sample_data: SampleData = match read_json(sample_path) {
        Ok(data) => data,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    };

    let font = load_system_font();
    if font.is_none() {
        println!("Note: No Windows TTF font found; falling back to wave bubble.");
    }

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

    println!(
        "Loaded {} cast members and {} scenes from {sample_path}. Generating audio...",
        sample_data.cast.len(),
        sample_data.scenes.len()
    );
    let (auto_duration, audio_wav) = prepare_timeline_and_audio(&mut sample_data, output_dir, FPS);

    let duration_secs = if auto_duration > 0.0 {
        auto_duration
    } else {
        config
            .settings
            .as_ref()
            .and_then(|s| s.duration)
            .unwrap_or(5) as f32
    };

    let total_frames = (duration_secs * FPS as f32).ceil() as usize;
    let video_path = output_dir.join(video_filename);
    let metadata_path = output_dir.join("metadata.json");

    if let Ok(json) = serde_json::to_string_pretty(&config) {
        let _ = fs::write(&metadata_path, json);
    }

    let mode_label = if is_vertical {
        "9:16 Vertical Shorts"
    } else {
        "16:9 Landscape"
    };
    println!(
        "Streaming {total_frames} frames ({duration_secs:.2}s, {out_w}x{out_h} {mode_label}) to ffmpeg (CPU libx264)..."
    );
    let render_start = Instant::now();

    let size_arg = format!("{out_w}x{out_h}");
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
            "veryfast",
            "-tune",
            "animation",
            "-crf",
            "22",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-b:a",
            "128k",
            "-shortest",
        ]);
    } else {
        ffmpeg_cmd.args([
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-tune",
            "animation",
            "-crf",
            "22",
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
        let chunk_size = 60;
        'stream: for start in (0..total_frames).step_by(chunk_size) {
            let end = (start + chunk_size).min(total_frames);
            let batch: Vec<Vec<u8>> = (start..end)
                .into_par_iter()
                .map(|idx| render_frame_sized(idx, FPS, &sample_data, font.as_ref(), out_w, out_h))
                .collect();
            for frame in &batch {
                if let Err(e) = stdin.write_all(frame) {
                    if e.kind() == std::io::ErrorKind::BrokenPipe {
                        break 'stream;
                    }
                    panic!("Failed to write frame to ffmpeg: {e}");
                }
            }

            let pct = (end * 100) / total_frames.max(1);
            let elapsed = render_start.elapsed().as_secs_f32().max(0.01);
            let render_fps = end as f32 / elapsed;
            print!("\rRendering: {pct}% ({end}/{total_frames} frames @ {render_fps:.1} fps)   ");
            let _ = std::io::stdout().flush();
        }
        println!();
    }

    let status = child.wait().expect("Failed waiting on ffmpeg");
    if let Some(wav_path) = audio_wav {
        let _ = fs::remove_file(wav_path);
    }

    if status.success() {
        println!(
            "Created {} ({duration_secs:.2}s, {out_w}x{out_h}, {} scenes) in {:.1}s!",
            video_path.display(),
            sample_data.scenes.len(),
            render_start.elapsed().as_secs_f32()
        );
    } else {
        eprintln!("ffmpeg exited with status: {status}");
    }
}
