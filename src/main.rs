mod audio;
mod canvas;
mod character;
mod models;
mod scene;


use audio::prepare_timeline_and_audio;
use canvas::load_system_font;
use models::{read_json, Config, SampleData};
use rayon::prelude::*;
use scene::{render_frame, HEIGHT, WIDTH};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const FPS: usize = 30;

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

    println!("Streaming {total_frames} frames ({duration_secs:.2}s) to ffmpeg...");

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
        'stream: for start in (0..total_frames).step_by(chunk_size) {
            let end = (start + chunk_size).min(total_frames);
            let batch: Vec<Vec<u8>> = (start..end)
                .into_par_iter()
                .map(|idx| render_frame(idx, FPS, &sample_data, font.as_ref()))
                .collect();
            for frame in &batch {
                if let Err(e) = stdin.write_all(frame) {
                    if e.kind() == std::io::ErrorKind::BrokenPipe {
                        break 'stream;
                    }
                    panic!("Failed to write frame to ffmpeg: {e}");
                }
            }
        }
    }

    let status = child.wait().expect("Failed waiting on ffmpeg");
    if let Some(wav_path) = audio_wav {
        let _ = fs::remove_file(wav_path);
    }

    if status.success() {
        println!(
            "Created {} ({duration_secs:.2}s, {} scenes)!",
            video_path.display(),
            sample_data.scenes.len()
        );
    } else {
        eprintln!("ffmpeg exited with status: {status}");
    }
}
