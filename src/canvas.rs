use ab_glyph::{Font, FontArc, PxScale, ScaleFont};
use std::fs;
use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform,
};

pub fn load_system_font() -> Option<FontArc> {
    let candidates = [
        r"C:\Windows\Fonts\comic.ttf",
        r"C:\Windows\Fonts\arial.ttf",
        r"C:\Windows\Fonts\segoeui.ttf",
    ];
    for path in candidates {
        if let Ok(bytes) = fs::read(path) {
            if let Ok(font) = FontArc::try_from_vec(bytes) {
                return Some(font);
            }
        }
    }
    None
}

pub struct VectorCanvas {
    pub pixmap: Pixmap,
}

impl VectorCanvas {
    pub fn new(w: u32, h: u32) -> Self {
        Self {
            pixmap: Pixmap::new(w, h).expect("Failed to allocate pixmap"),
        }
    }

    pub fn make_paint(color: [u8; 3], alpha: u8) -> Paint<'static> {
        let mut paint = Paint::default();
        paint.set_color(Color::from_rgba8(color[0], color[1], color[2], alpha));
        paint.anti_alias = true;
        paint
    }

    pub fn make_stroke(width: f32) -> Stroke {
        Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        }
    }

    pub fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [u8; 3]) {
        if let Some(rect) = Rect::from_xywh(x, y, w, h) {
            let paint = Self::make_paint(color, 255);
            self.pixmap
                .fill_rect(rect, &paint, Transform::identity(), None);
        }
    }

    pub fn fill_circle(
        &mut self,
        cx: f32,
        cy: f32,
        r: f32,
        fill: [u8; 3],
        outline: Option<([u8; 3], f32)>,
    ) {
        if let Some(path) = PathBuilder::from_circle(cx, cy, r) {
            let paint = Self::make_paint(fill, 255);
            self.pixmap
                .fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
            if let Some((stroke_col, stroke_w)) = outline {
                let stroke_paint = Self::make_paint(stroke_col, 255);
                let stroke = Self::make_stroke(stroke_w);
                self.pixmap
                    .stroke_path(&path, &stroke_paint, &stroke, Transform::identity(), None);
            }
        }
    }

    pub fn fill_ellipse(
        &mut self,
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        fill: [u8; 3],
        outline: Option<([u8; 3], f32)>,
    ) {
        if let Some(rect) = Rect::from_xywh(cx - rx, cy - ry, rx * 2.0, ry * 2.0) {
            if let Some(path) = PathBuilder::from_oval(rect) {
                let paint = Self::make_paint(fill, 255);
                self.pixmap
                    .fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
                if let Some((stroke_col, stroke_w)) = outline {
                    let stroke_paint = Self::make_paint(stroke_col, 255);
                    let stroke = Self::make_stroke(stroke_w);
                    self.pixmap
                        .stroke_path(&path, &stroke_paint, &stroke, Transform::identity(), None);
                }
            }
        }
    }

    pub fn fill_rounded_rect(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        fill: [u8; 3],
        alpha: u8,
        outline: Option<([u8; 3], f32)>,
    ) {
        let r = r.min(w * 0.5).min(h * 0.5);
        let mut pb = PathBuilder::new();
        pb.move_to(x + r, y);
        pb.line_to(x + w - r, y);
        pb.quad_to(x + w, y, x + w, y + r);
        pb.line_to(x + w, y + h - r);
        pb.quad_to(x + w, y + h, x + w - r, y + h);
        pb.line_to(x + r, y + h);
        pb.quad_to(x, y + h, x, y + h - r);
        pb.line_to(x, y + r);
        pb.quad_to(x, y, x + r, y);
        pb.close();

        if let Some(path) = pb.finish() {
            let paint = Self::make_paint(fill, alpha);
            self.pixmap
                .fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
            if let Some((stroke_col, stroke_w)) = outline {
                let stroke_paint = Self::make_paint(stroke_col, 255);
                let stroke = Self::make_stroke(stroke_w);
                self.pixmap
                    .stroke_path(&path, &stroke_paint, &stroke, Transform::identity(), None);
            }
        }
    }

    pub fn fill_triangle(
        &mut self,
        p1: (f32, f32),
        p2: (f32, f32),
        p3: (f32, f32),
        fill: [u8; 3],
        outline: Option<([u8; 3], f32)>,
    ) {
        let mut pb = PathBuilder::new();
        pb.move_to(p1.0, p1.1);
        pb.line_to(p2.0, p2.1);
        pb.line_to(p3.0, p3.1);
        pb.close();
        if let Some(path) = pb.finish() {
            let paint = Self::make_paint(fill, 255);
            self.pixmap
                .fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
            if let Some((stroke_col, stroke_w)) = outline {
                let stroke_paint = Self::make_paint(stroke_col, 255);
                let stroke = Self::make_stroke(stroke_w);
                self.pixmap
                    .stroke_path(&path, &stroke_paint, &stroke, Transform::identity(), None);
            }
        }
    }

        pub fn fill_trapezoid(
        &mut self,
        top_center: (f32, f32),
        top_width: f32,
        bottom_width: f32,
        height: f32,
        fill_color: [u8; 3],
        outline: Option<([u8; 3], f32)>,
    ) {
        let (cx, top_y) = top_center;
        let bot_y = top_y + height;
        let half_top = top_width * 0.5;
        let half_bot = bottom_width * 0.5;

        let mut pb = PathBuilder::new();
        pb.move_to(cx - half_top, top_y);
        pb.line_to(cx + half_top, top_y);
        pb.line_to(cx + half_bot, bot_y);
        pb.line_to(cx - half_bot, bot_y);
        pb.close();

        if let Some(path) = pb.finish() {
            let paint = Self::make_paint(fill_color, 255);
            self.pixmap
                .fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
            if let Some((stroke_col, stroke_w)) = outline {
                let stroke_paint = Self::make_paint(stroke_col, 255);
                let stroke = Self::make_stroke(stroke_w);
                self.pixmap
                    .stroke_path(&path, &stroke_paint, &stroke, Transform::identity(), None);
            }
        }
    }


    pub fn draw_line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, width: f32, color: [u8; 3]) {
        let mut pb = PathBuilder::new();
        pb.move_to(x1, y1);
        pb.line_to(x2, y2);
        if let Some(path) = pb.finish() {
            let paint = Self::make_paint(color, 255);
            let stroke = Self::make_stroke(width);
            self.pixmap
                .stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }

    pub fn draw_capsule(
        &mut self,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        thickness: f32,
        fill: [u8; 3],
        outline_col: [u8; 3],
        outline_w: f32,
    ) {
        self.draw_line(x1, y1, x2, y2, thickness + outline_w * 2.0, outline_col);
        self.draw_line(x1, y1, x2, y2, thickness, fill);
    }

    pub fn draw_ttf_text(
        &mut self,
        font: &FontArc,
        x: f32,
        y: f32,
        text: &str,
        px_size: f32,
        color: [u8; 3],
    ) {
        let scale = PxScale::from(px_size);
        let scaled_font = font.as_scaled(scale);
        let mut caret_x = x;
        let baseline_y = y + scaled_font.ascent();
        let mut prev_glyph = None;

        let w = self.pixmap.width() as i32;
        let h = self.pixmap.height() as i32;
        let data = self.pixmap.data_mut();

        for ch in text.chars() {
            let glyph_id = scaled_font.glyph_id(ch);
            if let Some(prev) = prev_glyph {
                caret_x += scaled_font.kern(prev, glyph_id);
            }
            prev_glyph = Some(glyph_id);

            let glyph = glyph_id.with_scale_and_position(scale, ab_glyph::point(caret_x, baseline_y));
            if let Some(outlined) = font.outline_glyph(glyph) {
                let bounds = outlined.px_bounds();
                outlined.draw(|gx, gy, coverage| {
                    let px = bounds.min.x as i32 + gx as i32;
                    let py = bounds.min.y as i32 + gy as i32;
                    if px >= 0 && py >= 0 && px < w && py < h && coverage > 0.01 {
                        let idx = ((py * w + px) * 4) as usize;
                        let a = coverage.clamp(0.0, 1.0);
                        let inv_a = 1.0 - a;
                        data[idx] = (color[0] as f32 * a + data[idx] as f32 * inv_a) as u8;
                        data[idx + 1] = (color[1] as f32 * a + data[idx + 1] as f32 * inv_a) as u8;
                        data[idx + 2] = (color[2] as f32 * a + data[idx + 2] as f32 * inv_a) as u8;
                    }
                });
            }
            caret_x += scaled_font.h_advance(glyph_id);
        }
    }

    pub fn into_rgb24(self) -> Vec<u8> {
        let rgba = self.pixmap.data();
        let mut rgb = Vec::with_capacity((self.pixmap.width() * self.pixmap.height() * 3) as usize);
        for chunk in rgba.chunks_exact(4) {
            rgb.push(chunk[0]);
            rgb.push(chunk[1]);
            rgb.push(chunk[2]);
        }
        rgb
    }
}
