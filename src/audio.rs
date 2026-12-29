use crate::models::{AgeGroup, SampleData};
use rayon::prelude::*;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct ExpressionAudioStyle {
    rate_offset: i32,
    tts_volume: i32,
    pitch_factor: f32,
    gain_db: f32,
    pause_after: f32,
}

fn expression_audio_style(expression: Option<&str>) -> ExpressionAudioStyle {
    match expression
        .unwrap_or("neutral")
        .to_ascii_lowercase()
        .as_str()
    {
        "angry" => ExpressionAudioStyle {
            rate_offset: 2,
            tts_volume: 100,
            pitch_factor: 0.94,
            gain_db: 2.5,
            pause_after: 0.25,
        },
        "sad" => ExpressionAudioStyle {
            rate_offset: -2,
            tts_volume: 82,
            pitch_factor: 0.91,
            gain_db: -2.0,
            pause_after: 0.60,
        },
        "surprised" => ExpressionAudioStyle {
            rate_offset: 2,
            tts_volume: 98,
            pitch_factor: 1.13,
            gain_db: 1.5,
            pause_after: 0.35,
        },
        "happy" => ExpressionAudioStyle {
            rate_offset: 1,
            tts_volume: 95,
            pitch_factor: 1.05,
            gain_db: 0.5,
            pause_after: 0.30,
        },
        "excited" => ExpressionAudioStyle {
            rate_offset: 3,
            tts_volume: 100,
            pitch_factor: 1.10,
            gain_db: 2.0,
            pause_after: 0.20,
        },
        _ => ExpressionAudioStyle {
            rate_offset: 0,
            tts_volume: 92,
            pitch_factor: 1.00,
            gain_db: 0.0,
            pause_after: 0.35,
        },
    }
}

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
            num_channels =
                u16::from_le_bytes(bytes[chunk_start + 2..chunk_start + 4].try_into().ok()?);
            sample_rate =
                u32::from_le_bytes(bytes[chunk_start + 4..chunk_start + 8].try_into().ok()?);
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

struct TtsJob {
    clip_path: PathBuf,
    gender_hint: &'static str,
    final_rate: i32,
    final_vol: i32,
    spoken_str: String,
    word_count: usize,
    total_pitch: f32,
    gain_db: f32,
    pause_after: f32,
}

struct TtsJobResult {
    ok: bool,
    clip_path: PathBuf,
    spoken_dur: f32,
    envelope: Vec<f32>,
    total_pitch: f32,
    gain_db: f32,
    pause_after: f32,
}

struct ClipItem {
    path: PathBuf,
    delay_ms: u32,
    pitch_factor: f32,
    gain_db: f32,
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

pub fn prepare_timeline_and_audio(
    sample: &mut SampleData,
    output_dir: &Path,
    fps: usize,
) -> (f32, Option<PathBuf>) {
    let mut speaker_index: HashMap<String, usize> = HashMap::new();
    for key in sample.cast.keys() {
        let next_idx = speaker_index.len();
        speaker_index.insert(key.to_ascii_lowercase(), next_idx);
    }

    // Pass 1: Build all TTS jobs up front
    let mut jobs: Vec<TtsJob> = Vec::new();
    for scene in &sample.scenes {
        for line in &scene.dialogue {
            let clip_idx = jobs.len();
            let clip_path = output_dir.join(format!("line_{clip_idx}.wav"));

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
            let style = expression_audio_style(line.expression.as_deref());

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

            let base_rate = match age {
                AgeGroup::Baby | AgeGroup::Kid => 3,
                AgeGroup::Teen => 2,
                AgeGroup::Adult => (idx_num % 2) as i32,
                AgeGroup::Old => -2,
            };
            let final_rate = (base_rate + style.rate_offset).clamp(-10, 10);
            let final_vol = style.tts_volume.clamp(10, 100);

            let char_pitch_nudge = match age {
                AgeGroup::Baby => 1.12,
                AgeGroup::Kid => 1.07,
                AgeGroup::Old => 0.96,
                _ => 1.0 + ((idx_num % 3) as f32 - 1.0) * 0.02,
            };
            let total_pitch = style.pitch_factor * char_pitch_nudge;

            jobs.push(TtsJob {
                clip_path,
                gender_hint,
                final_rate,
                final_vol,
                spoken_str: tanglish_tts_text(&line.text).replace('\'', "''"),
                word_count: line.text.split_whitespace().count(),
                total_pitch,
                gain_db: style.gain_db,
                pause_after: style.pause_after,
            });
        }
    }

    // Run TTS synthesis & WAV lip-sync analysis in parallel across all CPU cores
    let results: Vec<TtsJobResult> = jobs
        .into_par_iter()
        .map(|job| {
            let ps_script = format!(
                "Add-Type -AssemblyName System.Speech; \
                 $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; \
                 $voices = $s.GetInstalledVoices() | Where-Object {{ $_.Enabled }}; \
                 $genderMatches = $voices | Where-Object {{ $_.VoiceInfo.Gender -eq '{}' }}; \
                 $chosen = $genderMatches | Where-Object {{ $_.VoiceInfo.Culture.Name -like 'en-*' }} | Select-Object -First 1; \
                 if (-not $chosen) {{ $chosen = $genderMatches | Select-Object -First 1 }}; \
                 if ($chosen) {{ $s.SelectVoice($chosen.VoiceInfo.Name) }} else {{ try {{ $s.SelectVoiceByHints('{}') }} catch {{}} }}; \
                 $s.Rate = {}; \
                 $s.Volume = {}; \
                 $s.SetOutputToWaveFile('{}'); \
                 $s.Speak('{}'); \
                 $s.Dispose()",
                job.gender_hint,
                job.gender_hint,
                job.final_rate,
                job.final_vol,
                job.clip_path.display(),
                job.spoken_str
            );

            let ok = Command::new("powershell")
                .args(["-NoProfile", "-Command", &ps_script])
                .status()
                .map(|s| s.success())
                .unwrap_or(false);

            let (spoken_dur, envelope) = if ok && job.clip_path.exists() {
                analyze_wav_lip_sync(&job.clip_path, fps).unwrap_or((2.0, Vec::new()))
            } else {
                let est = (job.word_count as f32 * 0.42).max(1.2);
                (est, Vec::new())
            };

            TtsJobResult {
                ok: ok && job.clip_path.exists(),
                clip_path: job.clip_path,
                spoken_dur,
                envelope,
                total_pitch: job.total_pitch,
                gain_db: job.gain_db,
                pause_after: job.pause_after,
            }
        })
        .collect();

    // Pass 2: Assemble sequential timeline & collect FFmpeg mix items
    let mut cursor = 0.0_f32;
    let mut clips: Vec<ClipItem> = Vec::with_capacity(results.len());
    let mut res_iter = results.into_iter();

    for scene in &mut sample.scenes {
        let scene_start = if scene.start > 0.0 { scene.start } else { cursor };
        cursor = scene_start;

        for line in &mut scene.dialogue {
            let res = res_iter.next().expect("Mismatch between dialogue lines and TTS results");

            let line_start = if line.start > 0.0 { line.start } else { cursor };
            let line_end = if line.end > line_start {
                line.end
            } else {
                line_start + res.spoken_dur
            };

            line.start = line_start;
            line.end = line_end;
            line.mouth_envelope = res.envelope;
            cursor = line_end + res.pause_after;

            if res.ok {
                clips.push(ClipItem {
                    path: res.clip_path,
                    delay_ms: (line_start * 1000.0) as u32,
                    pitch_factor: res.total_pitch,
                    gain_db: res.gain_db,
                });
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
    if clips.is_empty() {
        return (total_duration, None);
    }

    // Mix batches in parallel as well!
    let final_wav = output_dir.join("dialogue_mix.wav");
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

    for item in &clips {
        let _ = fs::remove_file(&item.path);
    }

    let wav_opt = if batch_wavs.is_empty() {
        None
    } else if batch_wavs.len() == 1 {
        let _ = fs::rename(&batch_wavs[0], &final_wav);
        if final_wav.exists() {
            Some(final_wav)
        } else {
            None
        }
    } else {
        let mut merge_cmd = Command::new("ffmpeg");
        merge_cmd.arg("-y");
        for b in &batch_wavs {
            merge_cmd.arg("-i").arg(b);
        }
        let inputs_str: String = (0..batch_wavs.len()).map(|i| format!("[{i}:a]")).collect();
        let merge_filter = format!("{}amix=inputs={}:normalize=0[out]", inputs_str, batch_wavs.len());
        let ok = merge_cmd
            .args(["-filter_complex", &merge_filter, "-map", "[out]"])
            .arg(&final_wav)
            .status()
            .map(|s| s.success() && final_wav.exists())
            .unwrap_or(false);

        for b in &batch_wavs {
            let _ = fs::remove_file(b);
        }
        if ok {
            Some(final_wav)
        } else {
            None
        }
    };

    (total_duration, wav_opt)
}
