use rayon::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct ClipItem {
    pub path: PathBuf,
    pub delay_ms: u32,
    pub pitch_factor: f32,
    pub gain_db: f32,
}

pub struct AmbientSpan {
    pub start: f32,
    pub end: f32,
    pub background: String,
}

fn ambient_filter_for_bg(bg: &str, dur: f32) -> String {
    let tag = bg.to_ascii_lowercase();
    let d = dur.max(0.1);
    let fade_out_start = (d - 0.35).max(0.0);

    if tag.contains("train") || tag.contains("tram") || tag.contains("subway") {
        // Rhythmic Eurail/tram track clatter + cabin rumble
        format!(
            "anoisesrc=color=brown:sample_rate=22050:duration={d:.2},\
             lowpass=f=260,tremolo=f=2.8:d=0.45,volume=-20dB,\
             afade=t=in:st=0:d=0.35,afade=t=out:st={fade_out_start:.2}:d=0.35"
        )
    } else if tag.contains("beach") || tag.contains("road") || tag.contains("moai") || tag.contains("quarry") {
        // Rolling ocean waves + coastal wind (pink noise with slow wave-cycle tremolo)
        format!(
            "anoisesrc=color=pink:sample_rate=22050:duration={d:.2},\
             lowpass=f=480,tremolo=f=0.14:d=0.65,volume=-21dB,\
             afade=t=in:st=0:d=0.35,afade=t=out:st={fade_out_start:.2}:d=0.35"
        )
    } else if tag.contains("airplane") || tag.contains("plane") {
        // Deep steady aircraft cabin drone
        format!(
            "anoisesrc=color=brown:sample_rate=22050:duration={d:.2},\
             lowpass=f=190,volume=-20dB,\
             afade=t=in:st=0:d=0.35,afade=t=out:st={fade_out_start:.2}:d=0.35"
        )
    } else if tag.contains("bar") || tag.contains("restaurant") || tag.contains("airport") {
        // Warm indoor public-space murmur / room bed
        format!(
            "anoisesrc=color=pink:sample_rate=22050:duration={d:.2},\
             highpass=f=220,lowpass=f=1100,tremolo=f=0.45:d=0.25,volume=-25dB,\
             afade=t=in:st=0:d=0.35,afade=t=out:st={fade_out_start:.2}:d=0.35"
        )
    } else if tag.contains("park") || tag == "night" {
        // Light outdoor breeze
        format!(
            "anoisesrc=color=pink:sample_rate=22050:duration={d:.2},\
             lowpass=f=600,tremolo=f=0.22:d=0.40,volume=-25dB,\
             afade=t=in:st=0:d=0.35,afade=t=out:st={fade_out_start:.2}:d=0.35"
        )
    } else {
        // Subtle interior room tone / HVAC hum
        format!(
            "anoisesrc=color=brown:sample_rate=22050:duration={d:.2},\
             lowpass=f=240,volume=-28dB,\
             afade=t=in:st=0:d=0.35,afade=t=out:st={fade_out_start:.2}:d=0.35"
        )
    }
}

fn build_ambient_track(
    spans: &[AmbientSpan],
    output_dir: &Path,
    total_duration: f32,
) -> Option<PathBuf> {
    let valid_spans: Vec<&AmbientSpan> = spans
        .iter()
        .filter(|s| s.end > s.start + 0.05)
        .collect();
    if valid_spans.is_empty() {
        return None;
    }

    let mut filter_parts = Vec::with_capacity(valid_spans.len() + 1);
    let mut mix_inputs = Vec::with_capacity(valid_spans.len());

    for (idx, span) in valid_spans.iter().enumerate() {
        let dur = span.end - span.start;
        let delay_ms = (span.start * 1000.0) as u32;
        let src_filter = ambient_filter_for_bg(&span.background, dur);
        filter_parts.push(format!("{src_filter},adelay={delay_ms}|{delay_ms}[amb{idx}]"));
        mix_inputs.push(format!("[amb{idx}]"));
    }

    let filter_complex = format!(
        "{};{}amix=inputs={}:normalize=0,apad[out]",
        filter_parts.join(";"),
        mix_inputs.join(""),
        valid_spans.len()
    );

    let ambient_wav = output_dir.join("ambient_bed.wav");
    let dur_str = format!("{total_duration:.2}");
    let ok = Command::new("ffmpeg")
        .args([
            "-y",
            "-filter_complex",
            &filter_complex,
            "-map",
            "[out]",
            "-t",
            &dur_str,
        ])
        .arg(&ambient_wav)
        .status()
        .map(|s| s.success() && ambient_wav.exists())
        .unwrap_or(false);

    if ok {
        Some(ambient_wav)
    } else {
        None
    }
}

fn mix_batch(batch: &[ClipItem], out_wav: &Path, total_duration: f32) -> bool {
    let mut filter_parts = Vec::with_capacity(batch.len() + 1);
    let mut mix_inputs = Vec::with_capacity(batch.len());

    for (idx, item) in batch.iter().enumerate() {
        let base_sr = 22050.0_f32;
        let shifted_sr = (base_sr * item.pitch_factor).round() as u32;
        let tempo_comp = (1.0 / item.pitch_factor).clamp(0.5, 2.0);

        filter_parts.push(format!(
            "[{idx}:a]asetrate={shifted_sr},aresample=22050,atempo={tempo_comp:.4},volume={:.1}dB,adelay={}|{}[a{idx}]",
            item.gain_db, item.delay_ms, item.delay_ms
        ));
        mix_inputs.push(format!("[a{idx}]"));
    }

    let filter_complex = format!(
        "{};{}amix=inputs={}:normalize=0,apad[out]",
        filter_parts.join(";"),
        mix_inputs.join(""),
        batch.len()
    );

    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-y");
    for item in batch {
        cmd.arg("-i").arg(&item.path);
    }
    let dur_str = format!("{total_duration:.2}");
    cmd.args([
        "-filter_complex",
        &filter_complex,
        "-map",
        "[out]",
        "-t",
        &dur_str,
    ])
    .arg(out_wav)
    .status()
    .map(|s| s.success() && out_wav.exists())
    .unwrap_or(false)
}

pub fn mix_dialogue_clips(
    clips: &[ClipItem],
    ambient_spans: &[AmbientSpan],
    output_dir: &Path,
    total_duration: f32,
) -> Option<PathBuf> {
    let ambient_wav = build_ambient_track(ambient_spans, output_dir, total_duration);

    if clips.is_empty() {
        return ambient_wav;
    }

    let dialogue_wav = output_dir.join("dialogue_only.wav");
    let batch_size = 30;
    let batch_wavs: Vec<PathBuf> = clips
        .par_chunks(batch_size)
        .enumerate()
        .filter_map(|(batch_idx, chunk)| {
            let batch_out = output_dir.join(format!("mix_batch_{batch_idx}.wav"));
            if mix_batch(chunk, &batch_out, total_duration) {
                Some(batch_out)
            } else {
                None
            }
        })
        .collect();

    for item in clips {
        let _ = fs::remove_file(&item.path);
    }

    let dialogue_ready = if batch_wavs.is_empty() {
        false
    } else if batch_wavs.len() == 1 {
        let _ = fs::rename(&batch_wavs[0], &dialogue_wav);
        dialogue_wav.exists()
    } else {
        let mut merge_cmd = Command::new("ffmpeg");
        merge_cmd.arg("-y");
        for b in &batch_wavs {
            merge_cmd.arg("-i").arg(b);
        }
        let inputs_str: String = (0..batch_wavs.len()).map(|i| format!("[{i}:a]")).collect();
        let merge_filter = format!(
            "{}amix=inputs={}:normalize=0[out]",
            inputs_str,
            batch_wavs.len()
        );
        let ok = merge_cmd
            .args(["-filter_complex", &merge_filter, "-map", "[out]"])
            .arg(&dialogue_wav)
            .status()
            .map(|s| s.success() && dialogue_wav.exists())
            .unwrap_or(false);

        for b in &batch_wavs {
            let _ = fs::remove_file(b);
        }
        ok
    };

    if !dialogue_ready {
        return ambient_wav;
    }

    let final_wav = output_dir.join("dialogue_mix.wav");
    if let Some(ref amb_path) = ambient_wav {
        let dur_str = format!("{total_duration:.2}");
        let ok = Command::new("ffmpeg")
            .arg("-y")
            .arg("-i")
            .arg(&dialogue_wav)
            .arg("-i")
            .arg(amb_path)
            .args([
                "-filter_complex",
                "[0:a][1:a]amix=inputs=2:normalize=0[out]",
                "-map",
                "[out]",
                "-t",
                &dur_str,
            ])
            .arg(&final_wav)
            .status()
            .map(|s| s.success() && final_wav.exists())
            .unwrap_or(false);

        let _ = fs::remove_file(&dialogue_wav);
        let _ = fs::remove_file(amb_path);

        if ok {
            return Some(final_wav);
        }
    }

    let _ = fs::rename(&dialogue_wav, &final_wav);
    if final_wav.exists() {
        Some(final_wav)
    } else {
        None
    }
}
