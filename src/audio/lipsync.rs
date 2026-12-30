use std::fs;
use std::path::Path;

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
