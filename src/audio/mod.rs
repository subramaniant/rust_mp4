mod lipsync;
mod mixer;
mod style;
mod tts;

use crate::models::{AgeGroup, SampleData};
use mixer::{mix_dialogue_clips, AmbientSpan, ClipItem};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use style::{expression_audio_style, tanglish_tts_text};
use tts::{run_parallel_tts, TtsJob};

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

    // Pass 1: Collect TTS jobs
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

    // Run parallel TTS & lip-sync analysis
    let results = run_parallel_tts(jobs, fps);

    // Pass 2: Build timeline, collect mix items & scene ambient spans
    let mut cursor = 0.0_f32;
    let mut clips: Vec<ClipItem> = Vec::with_capacity(results.len());
    let mut ambient_spans: Vec<AmbientSpan> = Vec::with_capacity(sample.scenes.len());
    let mut res_iter = results.into_iter();

    for scene in &mut sample.scenes {
        let scene_start = if scene.start > 0.0 { scene.start } else { cursor };
        cursor = scene_start;

        for line in &mut scene.dialogue {
            let res = res_iter
                .next()
                .expect("Mismatch between dialogue lines and TTS results");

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

        ambient_spans.push(AmbientSpan {
            start: scene.start,
            end: scene.end,
            background: scene
                .background
                .clone()
                .unwrap_or_else(|| "room".to_string()),
        });
    }

    let total_duration = cursor;
    let wav_opt = mix_dialogue_clips(&clips, &ambient_spans, output_dir, total_duration);
    (total_duration, wav_opt)
}
