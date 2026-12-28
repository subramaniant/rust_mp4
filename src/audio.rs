use crate::models::{AgeGroup, SampleData};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const LINE_PAUSE_SECS: f32 = 0.35;

pub fn analyze_wav_lip_sync(path: &Path, fps: usize) -> Option<(f32, Vec<f32>)> {
    let bytes = fs::read(path).ok()?;
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }

    let mut pos = 12;
    let mut num_channels: u16 = 1;
    let mut sample_rate: u32 = 22050;
    let mut byte_rate: Option<u32> = None;
    let mut bits_per_sample: u16 = 16;
    let mut pcm_bytes: Option<&[u8]> = None;

    while pos + 8 <= bytes.len() {
        let chunk_id = &bytes[pos..pos + 4];
        let chunk_size = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().ok()?) as usize;
        let chunk_start = pos + 8;

        if chunk_id == b"fmt " && chunk_start + 16 <= bytes.len() {
            num_channels = u16::from_le_bytes(bytes[chunk_start + 2..chunk_start + 4].try_into().ok()?);
            sample_rate = u32::from_le_bytes(bytes[chunk_start + 4..chunk_start + 8].try_into().ok()?);
            byte_rate = Some(u32::from_le_bytes(
                bytes[chunk_start + 8..chunk_start + 12].try_into().ok()?,
            ));
            bits_per_sample =
                u16::from_le_bytes(bytes[chunk_start + 14..chunk_start + 16].try_into().ok()?);
        } else if chunk_id == b"data" {
            let end = (chunk_start + chunk_size).min(bytes.len());
            pcm_bytes = Some(&bytes[chunk_start..end]);
            break;
        }

        pos = chunk_start + chunk_size + (chunk_size % 2);
    }

    let br = byte_rate?;
    let data = pcm_bytes?;
    if br == 0 || sample_rate == 0 || bits_per_sample != 16 {
        return None;
    }

    let duration = data.len() as f32 / br as f32;
    let channels = (num_channels as usize).max(1);

    let mut mono_samples = Vec::with_capacity(data.len() / (2 * channels));
    for frame_bytes in data.chunks_exact(2 * channels) {
        let mut sum = 0.0_f32;
        for ch in 0..channels {
            let s = i16::from_le_bytes([frame_bytes[ch * 2], frame_bytes[ch * 2 + 1]]);
            sum += s as f32 / 32768.0;
        }
        mono_samples.push(sum / channels as f32);
    }

    let samples_per_video_frame = (sample_rate as usize / fps).max(1);
    let mut raw_rms = Vec::with_capacity(mono_samples.len() / samples_per_video_frame + 1);

    for window in mono_samples.chunks(samples_per_video_frame) {
        let mean_sq = window.iter().map(|s| s * s).sum::<f32>() / window.len() as f32;
        raw_rms.push(mean_sq.sqrt());
    }

    if raw_rms.is_empty() {
        return Some((duration, Vec::new()));
    }

    let mut sorted = raw_rms.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let ref_peak = sorted[(sorted.len() * 9) / 10].max(0.01);

    let mut envelope = Vec::with_capacity(raw_rms.len());
    let mut prev = 0.0_f32;
    for r in raw_rms {
        let normalized = ((r / ref_peak) - 0.08).max(0.0) / 0.92;
        let clamped = normalized.clamp(0.0, 1.0);
        let smoothed = prev * 0.35 + clamped * 0.65;
        prev = smoothed;
        envelope.push(smoothed);
    }

    Some((duration, envelope))
}

fn tanglish_tts_text(text: &str) -> String {
    // Keeps on-screen bubble text unchanged while helping English TTS pronounce common Tanglish words naturally
    let replacements = [
        ("vanakkam", "vah-nuk-kum"),
        ("epdi", "ep-dee"),
        ("eppadi", "ep-pah-dee"),
        ("irukinga", "ee-roo-keen-gah"),
        ("irukka", "ee-rook-kah"),
        ("nalla", "nul-lah"),
        ("romba", "rom-bah"),
        ("nandri", "nun-dree"),
        ("inga", "een-gah"),
        ("anga", "un-gah"),
        ("enna", "en-nah"),
        ("amma", "um-mah"),
        ("appa", "up-pah"),
        ("thambi", "thum-bee"),
        ("anna", "un-nah"),
        ("akka", "uk-kah"),
        ("machan", "much-aan"),
        ("da", "dah"),
        ("di", "dee"),
    ];

    text.split_whitespace()
        .map(|word| {
            let trimmed = word.trim_matches(|c: char| !c.is_alphanumeric());
            let lower = trimmed.to_ascii_lowercase();
            if let Some((_, phonetic)) = replacements.iter().find(|(k, _)| *k == lower) {
                word.replacen(trimmed, phonetic, 1)
            } else {
                word.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn prepare_timeline_and_audio(
    sample: &mut SampleData,
    output_dir: &Path,
    fps: usize,
) -> (f32, Option<PathBuf>) {
    let mut cursor = 0.0_f32;
    let mut clip_paths = Vec::new();
    let mut filter_parts = Vec::new();
    let mut mix_inputs = Vec::new();
    let mut clip_counter = 0usize;

    let mut speaker_index: HashMap<String, usize> = HashMap::new();
    for key in sample.cast.keys() {
        let next_idx = speaker_index.len();
        speaker_index.insert(key.to_ascii_lowercase(), next_idx);
    }

    for scene in &mut sample.scenes {
        let scene_start = if scene.start > 0.0 { scene.start } else { cursor };
        cursor = scene_start;

        for line in &mut scene.dialogue {
            let clip_path = output_dir.join(format!("line_{clip_counter}.wav"));
            clip_counter += 1;

            let sp_key = line.speaker.to_ascii_lowercase();
            let next_idx = speaker_index.len();
            let idx_num = *speaker_index.entry(sp_key).or_insert(next_idx);

            let char_def = sample.cast.get(&line.speaker).or_else(|| {
                sample
                    .cast
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case(&line.speaker))
                    .map(|(_, v)| v)
            });

            let age = AgeGroup::from_str(char_def.and_then(|c| c.age.as_deref()));
            let char_voice = char_def.and_then(|c| c.voice.as_deref());

            let gender_hint = match char_voice {
                Some(v) if v.eq_ignore_ascii_case("female") => "Female",
                Some(v) if v.eq_ignore_ascii_case("male") => "Male",
                _ => {
                    if idx_num % 2 == 0 {
                        "Male"
                    } else {
                        "Female"
                    }
                }
            };

            let rate = match age {
                AgeGroup::Baby | AgeGroup::Kid => 3,
                AgeGroup::Teen => 2,
                AgeGroup::Adult => (idx_num % 2) as i32,
                AgeGroup::Old => -2,
            };

          
            let spoken_str = tanglish_tts_text(&line.text).replace('\'', "''");
            let ps_script = format!(
                "Add-Type -AssemblyName System.Speech; \
                 $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; \
                 $inVoice = $s.GetInstalledVoices() | Where-Object {{ $_.Enabled -and $_.VoiceInfo.Culture.Name -eq 'en-IN' }} | Select-Object -First 1; \
                 if ($inVoice) {{ $s.SelectVoice($inVoice.VoiceInfo.Name) }} else {{ try {{ $s.SelectVoiceByHints('{gender_hint}') }} catch {{}} }}; \
                 $s.Rate = {rate}; \
                 $s.SetOutputToWaveFile('{}'); \
                 $s.Speak('{}'); \
                 $s.Dispose()",
                clip_path.display(),
                spoken_str
            );

            let ok = Command::new("powershell")
                .args(["-NoProfile", "-Command", &ps_script])
                .status()
                .map(|s| s.success())
                .unwrap_or(false);

            let (spoken_dur, envelope) = if ok && clip_path.exists() {
                analyze_wav_lip_sync(&clip_path, fps).unwrap_or((2.0, Vec::new()))
            } else {
                let est = (line.text.split_whitespace().count() as f32 * 0.42).max(1.2);
                (est, Vec::new())
            };

            let line_start = if line.start > 0.0 { line.start } else { cursor };
            let line_end = if line.end > line_start {
                line.end
            } else {
                line_start + spoken_dur
            };

            line.start = line_start;
            line.end = line_end;
            line.mouth_envelope = envelope;
            cursor = line_end + LINE_PAUSE_SECS;

            if ok && clip_path.exists() {
                let delay_ms = (line_start * 1000.0) as u32;
                let idx = clip_paths.len();
                filter_parts.push(format!("[{idx}:a]adelay={delay_ms}|{delay_ms}[a{idx}]"));
                mix_inputs.push(format!("[a{idx}]"));
                clip_paths.push(clip_path);
            }
        }

        scene.start = scene_start;
        if scene.end <= scene_start {
            scene.end = if scene.dialogue.is_empty() {
                scene_start + 2.0
            } else {
                cursor
            };
        } else {
            cursor = scene.end;
        }
    }

    let total_duration = cursor;
    if clip_paths.is_empty() {
        return (total_duration, None);
    }

    let final_wav = output_dir.join("dialogue_mix.wav");
    let filter_complex = format!(
        "{};{}amix=inputs={}:normalize=0,apad[out]",
        filter_parts.join(";"),
        mix_inputs.join(""),
        clip_paths.len()
    );

    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-y");
    for path in &clip_paths {
        cmd.arg("-i").arg(path);
    }
    let dur_str = format!("{total_duration:.2}");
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

    let wav_opt = match status {
        Ok(s) if s.success() && final_wav.exists() => Some(final_wav),
        _ => None,
    };

    (total_duration, wav_opt)
}
