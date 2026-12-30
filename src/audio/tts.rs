use super::lipsync::analyze_wav_lip_sync;
use rayon::prelude::*;
use std::path::PathBuf;
use std::process::Command;

pub struct TtsJob {
    pub clip_path: PathBuf,
    pub gender_hint: &'static str,
    pub final_rate: i32,
    pub final_vol: i32,
    pub spoken_str: String,
    pub word_count: usize,
    pub total_pitch: f32,
    pub gain_db: f32,
    pub pause_after: f32,
}

pub struct TtsJobResult {
    pub ok: bool,
    pub clip_path: PathBuf,
    pub spoken_dur: f32,
    pub envelope: Vec<f32>,
    pub total_pitch: f32,
    pub gain_db: f32,
    pub pause_after: f32,
}

pub fn run_parallel_tts(jobs: Vec<TtsJob>, fps: usize) -> Vec<TtsJobResult> {
    jobs.into_par_iter()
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
        .collect()
}
