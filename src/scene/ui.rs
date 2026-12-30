use crate::canvas::VectorCanvas;
use ab_glyph::FontArc;

pub fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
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

pub fn draw_title_card(
    canvas: &mut VectorCanvas,
    font: Option<&FontArc>,
    title: &str,
    subtitle: Option<&str>,
) {
    let w = canvas.pixmap.width() as f32;
    let h = canvas.pixmap.height() as f32;
    let is_vertical = h > w;

    canvas.fill_rect(0.0, 0.0, w, h, [18, 22, 32]);
    let pad_x = if is_vertical { 36.0 } else { 56.0 };
    let pad_y = if is_vertical { 64.0 } else { 48.0 };
    canvas.fill_rounded_rect(
        pad_x,
        pad_y,
        w - pad_x * 2.0,
        h - pad_y * 2.0,
        18.0,
        [24, 29, 42],
        255,
        Some(([215, 180, 105], 3.0)),
    );

    if let Some(f) = font {
        let title_size = if is_vertical { 44.0 } else { 54.0 };
        let title_lines = wrap_text(title, if is_vertical { 20 } else { 32 });
        let line_step = title_size * 1.25;
        let block_h = title_lines.len() as f32 * line_step;
        let start_y = h * 0.44 - block_h * 0.5;

        for (idx, line) in title_lines.iter().enumerate() {
            let est_w = (line.chars().count() as f32 * title_size * 0.52).min(w - pad_x * 2.0 - 32.0);
            let tx = ((w - est_w) * 0.5).max(pad_x + 16.0);
            canvas.draw_ttf_text(
                f,
                tx,
                start_y + idx as f32 * line_step,
                line,
                title_size,
                [250, 245, 232],
            );
        }

        let rule_y = start_y + block_h + 18.0;
        canvas.fill_rect(w * 0.5 - 110.0, rule_y, 220.0, 3.0, [215, 180, 105]);

        if let Some(sub) = subtitle {
            let sub_size = if is_vertical { 24.0 } else { 28.0 };
            let sub_lines = wrap_text(sub, if is_vertical { 30 } else { 48 });
            for (idx, sline) in sub_lines.iter().enumerate() {
                let est_sub_w =
                    (sline.chars().count() as f32 * sub_size * 0.50).min(w - pad_x * 2.0 - 32.0);
                let sx = ((w - est_sub_w) * 0.5).max(pad_x + 16.0);
                canvas.draw_ttf_text(
                    f,
                    sx,
                    rule_y + 24.0 + idx as f32 * (sub_size * 1.25),
                    sline,
                    sub_size,
                    [195, 202, 218],
                );
            }
        }
    } else {
        canvas.fill_rect(w * 0.5 - 120.0, h * 0.5, 240.0, 4.0, [215, 180, 105]);
    }
}

pub fn draw_speech_bubble(
    canvas: &mut VectorCanvas,
    font: Option<&FontArc>,
    speaker_x: f32,
    pointing_right: bool,
    pulse: i32,
    speaker_name: &str,
    text: &str,
    show_text: bool,
) {
    let w = canvas.pixmap.width() as f32;
    let h = canvas.pixmap.height() as f32;
    let is_vertical = h > w;

    let outline = ([35, 40, 50], 4.5);
    let fill = [255, 255, 255];

    if show_text {
        if let Some(f) = font {
            let max_chars = if is_vertical { 30 } else { 38 };
            let lines = wrap_text(text, max_chars);
            let box_w = if is_vertical { (w - 48.0).min(640.0) } else { 540.0 };
            let line_height = if is_vertical { 32.0 } else { 29.0 };
            let box_h = 64.0 + (lines.len() as f32 * line_height);

            let desired_cx = if is_vertical {
                w * 0.5
            } else if pointing_right {
                speaker_x + 110.0
            } else {
                speaker_x - 110.0
            };
            let cx = desired_cx.clamp(box_w * 0.5 + 24.0, w - box_w * 0.5 - 24.0);
            let left = cx - box_w * 0.5;
            // Place bubble in upper-safe zone on Shorts (below YouTube top UI, well above character head)
            let top = if is_vertical { 150.0 } else { 65.0 };

            canvas.fill_rounded_rect(
                left + 6.0,
                top + 8.0,
                box_w,
                box_h,
                24.0,
                [20, 25, 35],
                45,
                None,
            );
            canvas.fill_rounded_rect(left, top, box_w, box_h, 24.0, fill, 255, Some(outline));

            let tail1_x = (speaker_x * 0.65 + cx * 0.35).clamp(left + 30.0, left + box_w - 30.0);
            let tail2_x = (speaker_x * 0.82 + cx * 0.18).clamp(40.0, w - 40.0);
            canvas.fill_circle(tail1_x, top + box_h + 14.0, 9.5, fill, Some(outline));
            canvas.fill_circle(tail2_x, top + box_h + 31.0, 6.0, fill, Some(outline));

            canvas.draw_ttf_text(f, left + 22.0, top + 14.0, speaker_name, 22.0, [52, 120, 210]);
            for (idx, line) in lines.iter().enumerate() {
                canvas.draw_ttf_text(
                    f,
                    left + 22.0,
                    top + 46.0 + (idx as f32 * line_height),
                    line,
                    if is_vertical { 26.0 } else { 24.0 },
                    [25, 28, 35],
                );
            }
            return;
        }
    }

    let word_count = text.split_whitespace().count() as f32;
    let rx = (110.0 + word_count * 8.0).min(200.0);
    let cx = speaker_x.clamp(rx + 30.0, w - rx - 30.0);
    let cy = if is_vertical { 210.0 } else { 145.0 };

    canvas.fill_ellipse(cx + 5.0, cy + 7.0, rx, 52.0, [20, 25, 35], None);
    canvas.fill_ellipse(cx, cy, rx, 52.0, fill, Some(outline));
    canvas.fill_circle(speaker_x, cy + 54.0, 10.0, fill, Some(outline));
    canvas.fill_circle(speaker_x, cy + 73.0, 6.5, fill, Some(outline));

    let bars = (word_count as i32).clamp(3, 7);
    let start_x = cx - (bars - 1) as f32 * 18.0;
    for i in 0..bars {
        let h_bar = if (pulse + i).rem_euclid(3) == 0 {
            26.0
        } else {
            14.0
        };
        canvas.fill_rounded_rect(
            start_x + i as f32 * 36.0 - 5.0,
            cy - h_bar * 0.5,
            10.0,
            h_bar,
            5.0,
            [65, 130, 225],
            255,
            None,
        );
    }
}
