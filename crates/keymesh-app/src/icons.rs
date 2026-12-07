//! Pure `egui::Painter` monochrome vector icons (1.5px stroke, Lucide-style 24×24 grid).
//!
//! Zero bitmaps, zero texture atlas overhead, ultra-low memory footprint.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use egui::{
    Color32, CornerRadius, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui,
    Vec2, pos2, vec2,
};

use crate::theme::{ThemePalette, radius};

/// Default icon stroke width matching KeyMesh's 1.5px vector icon specification.
pub const DEFAULT_STROKE_WIDTH: f32 = 1.5;

/// Monochrome vector icons used across all KeyMesh screens and widgets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconKind {
    ShieldCheck,
    KeyRound,
    MessageSquareLock,
    LaptopMinimal,
    Laptop,
    Monitor,
    Smartphone,
    Terminal,
    Settings,
    Lock,
    Search,
    Star,
    StarFilled,
    Clock,
    Layers,
    ExternalLink,
    User,
    Copy,
    Eye,
    EyeOff,
    Plus,
    QrCode,
    ScanLine,
    UserPlus,
    Phone,
    PhoneOff,
    PhoneIncoming,
    Mic,
    MicOff,
    Volume2,
    VolumeX,
    Folder,
    Send,
    RefreshCw,
    Pencil,
    ArrowLeft,
    ChevronRight,
    ChevronDown,
    Maximize2,
    Minimize2,
    Power,
    Check,
    X,
    File,
    Paperclip,
    Info,
    Trash,
    // Additional design-system icons (D2/D3)
    Keyboard,
    SlidersHorizontal,
    CheckCircle,
}

impl IconKind {
    /// Complete list of all [`IconKind`] variants (useful for tests & showcases).
    pub const ALL: &'static [Self] = &[
        Self::ShieldCheck,
        Self::KeyRound,
        Self::MessageSquareLock,
        Self::LaptopMinimal,
        Self::Laptop,
        Self::Monitor,
        Self::Smartphone,
        Self::Terminal,
        Self::Settings,
        Self::Lock,
        Self::Search,
        Self::Star,
        Self::StarFilled,
        Self::Clock,
        Self::Layers,
        Self::ExternalLink,
        Self::User,
        Self::Copy,
        Self::Eye,
        Self::EyeOff,
        Self::Plus,
        Self::QrCode,
        Self::ScanLine,
        Self::UserPlus,
        Self::Phone,
        Self::PhoneOff,
        Self::PhoneIncoming,
        Self::Mic,
        Self::MicOff,
        Self::Volume2,
        Self::VolumeX,
        Self::Folder,
        Self::Send,
        Self::RefreshCw,
        Self::Pencil,
        Self::ArrowLeft,
        Self::ChevronRight,
        Self::ChevronDown,
        Self::Maximize2,
        Self::Minimize2,
        Self::Power,
        Self::Check,
        Self::X,
        Self::File,
        Self::Paperclip,
        Self::Info,
        Self::Trash,
        Self::Keyboard,
        Self::SlidersHorizontal,
        Self::CheckCircle,
    ];
}

/// 24×24 normalized canvas mapped into an arbitrary square-inscribed `Rect`.
struct Canvas<'a> {
    painter: &'a Painter,
    origin: Pos2,
    scale: f32,
    stroke: Stroke,
    color: Color32,
}

impl<'a> Canvas<'a> {
    fn new(painter: &'a Painter, rect: Rect, color: Color32, stroke_width: f32) -> Self {
        let side = rect.width().min(rect.height()).max(1.0);
        let origin = pos2(
            rect.center().x - side * 0.5,
            rect.center().y - side * 0.5,
        );
        Self {
            painter,
            origin,
            scale: side / 24.0,
            stroke: Stroke::new(stroke_width, color),
            color,
        }
    }

    #[inline]
    fn p(&self, x: f32, y: f32) -> Pos2 {
        pos2(self.origin.x + x * self.scale, self.origin.y + y * self.scale)
    }

    #[inline]
    fn s(&self, v: f32) -> f32 {
        v * self.scale
    }

    #[inline]
    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.p(x, y), vec2(self.s(w), self.s(h)))
    }

    fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32) {
        self.painter
            .line_segment([self.p(x1, y1), self.p(x2, y2)], self.stroke);
    }

    fn polyline(&self, pts: &[(f32, f32)]) {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| self.p(x, y)).collect();
        self.painter.line(v, self.stroke);
    }

    fn closed_path(&self, pts: &[(f32, f32)]) {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| self.p(x, y)).collect();
        self.painter
            .add(Shape::closed_line(v, self.stroke));
    }

    fn circle(&self, cx: f32, cy: f32, r: f32) {
        self.painter
            .circle_stroke(self.p(cx, cy), self.s(r), self.stroke);
    }

    fn dot(&self, cx: f32, cy: f32, r: f32) {
        self.painter
            .circle_filled(self.p(cx, cy), self.s(r).max(1.0), self.color);
    }

    fn round_rect(&self, x: f32, y: f32, w: f32, h: f32, r: f32) {
        let cr = CornerRadius::same((self.s(r)).round().clamp(0.0, 255.0) as u8);
        self.painter.rect_stroke(
            self.rect(x, y, w, h),
            cr,
            self.stroke,
            StrokeKind::Middle,
        );
    }

    fn filled_rect(&self, x: f32, y: f32, w: f32, h: f32, r: f32) {
        let cr = CornerRadius::same((self.s(r)).round().clamp(0.0, 255.0) as u8);
        self.painter
            .rect_filled(self.rect(x, y, w, h), cr, self.color);
    }

    /// Circular arc from `start_rad` to `end_rad` (0 = +x right, +pi/2 = +y down).
    fn arc(&self, cx: f32, cy: f32, r: f32, start_rad: f32, end_rad: f32, steps: usize) {
        let n = steps.max(4);
        let mut pts = Vec::with_capacity(n + 1);
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let a = start_rad + (end_rad - start_rad) * t;
            pts.push(self.p(cx + r * a.cos(), cy + r * a.sin()));
        }
        self.painter.line(pts, self.stroke);
    }
}

/// Paint a 1.5px-stroke monochrome vector icon centered inside `rect`.
pub fn paint_icon(painter: &Painter, rect: Rect, icon: IconKind, color: Color32) {
    paint_icon_with_stroke(painter, rect, icon, color, DEFAULT_STROKE_WIDTH);
}

/// Paint a monochrome vector icon with an explicit stroke width.
pub fn paint_icon_with_stroke(
    painter: &Painter,
    rect: Rect,
    icon: IconKind,
    color: Color32,
    stroke_width: f32,
) {
    let c = Canvas::new(painter, rect, color, stroke_width);

    match icon {
        IconKind::ShieldCheck => {
            c.closed_path(&[
                (12.0, 2.5),
                (20.0, 5.5),
                (20.0, 11.8),
                (18.5, 16.5),
                (12.0, 21.5),
                (5.5, 16.5),
                (4.0, 11.8),
                (4.0, 5.5),
            ]);
            c.polyline(&[(8.8, 12.2), (11.1, 14.5), (15.6, 9.6)]);
        }

        IconKind::KeyRound => {
            c.circle(8.0, 15.5, 4.2);
            c.dot(7.5, 16.0, 0.9);
            c.line(11.1, 12.4, 20.5, 3.0);
            c.line(17.5, 6.0, 20.0, 8.5);
            c.line(15.2, 8.3, 17.5, 10.6);
        }

        IconKind::MessageSquareLock => {
            // Speech bubble opening on bottom-right for mini lock
            c.polyline(&[
                (12.0, 18.0),
                (7.5, 18.0),
                (3.5, 21.0),
                (3.5, 5.5),
                (4.5, 4.0),
                (19.5, 4.0),
                (20.5, 5.5),
                (20.5, 10.5),
            ]);
            // Mini lock bottom-right
            c.round_rect(14.0, 14.5, 7.0, 5.5, 1.2);
            c.arc(17.5, 14.5, 2.1, PI, TAU, 8);
        }

        IconKind::LaptopMinimal => {
            c.round_rect(3.5, 4.5, 17.0, 12.0, 1.8);
            c.line(2.0, 20.0, 22.0, 20.0);
        }

        IconKind::Laptop => {
            c.round_rect(4.0, 4.0, 16.0, 11.5, 1.6);
            c.closed_path(&[(2.0, 19.5), (4.0, 15.5), (20.0, 15.5), (22.0, 19.5)]);
        }

        IconKind::Monitor => {
            c.round_rect(2.5, 3.5, 19.0, 13.0, 1.8);
            c.line(12.0, 16.5, 12.0, 20.5);
            c.line(8.0, 20.5, 16.0, 20.5);
        }

        IconKind::Smartphone => {
            c.round_rect(6.0, 2.5, 12.0, 19.0, 2.2);
            c.dot(12.0, 18.5, 0.9);
        }

        IconKind::Terminal => {
            c.polyline(&[(4.5, 17.0), (10.5, 11.5), (4.5, 6.0)]);
            c.line(12.0, 18.5, 20.0, 18.5);
        }

        IconKind::Settings => {
            c.circle(12.0, 12.0, 3.2);
            c.circle(12.0, 12.0, 6.8);
            for i in 0..8 {
                let a = i as f32 * (TAU / 8.0);
                let x1 = 12.0 + 6.8 * a.cos();
                let y1 = 12.0 + 6.8 * a.sin();
                let x2 = 12.0 + 9.4 * a.cos();
                let y2 = 12.0 + 9.4 * a.sin();
                c.line(x1, y1, x2, y2);
            }
        }

        IconKind::Lock => {
            c.round_rect(4.5, 11.0, 15.0, 10.0, 2.0);
            c.arc(12.0, 11.0, 4.2, PI, TAU, 12);
            c.line(7.8, 11.0, 7.8, 8.8);
            c.line(16.2, 11.0, 16.2, 8.8);
            c.dot(12.0, 16.0, 1.0);
        }

        IconKind::Search => {
            c.circle(10.8, 10.8, 6.8);
            c.line(15.8, 15.8, 21.0, 21.0);
        }

        IconKind::Star | IconKind::StarFilled => {
            let mut pts = [(0.0_f32, 0.0_f32); 10];
            for (i, slot) in pts.iter_mut().enumerate() {
                let a = -FRAC_PI_2 + i as f32 * (PI / 5.0);
                let r = if i % 2 == 0 { 9.5 } else { 4.1 };
                *slot = (12.0 + r * a.cos(), 12.5 + r * a.sin());
            }
            if icon == IconKind::StarFilled {
                // Draw 5 triangles from center so concave star fills accurately
                let center = c.p(12.0, 12.5);
                for i in 0..10 {
                    let p1 = c.p(pts[i].0, pts[i].1);
                    let p2 = c.p(pts[(i + 1) % 10].0, pts[(i + 1) % 10].1);
                    c.painter
                        .add(Shape::convex_polygon(vec![center, p1, p2], c.color, Stroke::NONE));
                }
            } else {
                c.closed_path(&pts);
            }
        }

        IconKind::Clock => {
            c.circle(12.0, 12.0, 9.2);
            c.polyline(&[(12.0, 6.8), (12.0, 12.0), (16.0, 14.2)]);
        }

        IconKind::Layers => {
            c.closed_path(&[(12.0, 3.0), (21.0, 7.8), (12.0, 12.5), (3.0, 7.8)]);
            c.polyline(&[(3.0, 12.2), (12.0, 16.8), (21.0, 12.2)]);
            c.polyline(&[(3.0, 16.5), (12.0, 21.0), (21.0, 16.5)]);
        }

        IconKind::ExternalLink => {
            c.polyline(&[(15.0, 3.5), (20.5, 3.5), (20.5, 9.0)]);
            c.line(10.5, 13.5, 20.5, 3.5);
            c.polyline(&[
                (18.0, 13.5),
                (18.0, 19.5),
                (17.0, 20.5),
                (4.5, 20.5),
                (3.5, 19.5),
                (3.5, 7.0),
                (4.5, 6.0),
                (10.5, 6.0),
            ]);
        }

        IconKind::User => {
            c.circle(12.0, 8.0, 3.8);
            c.arc(12.0, 21.0, 7.2, PI + 0.15, TAU - 0.15, 14);
        }

        IconKind::Copy => {
            c.round_rect(9.0, 9.0, 11.5, 11.5, 1.8);
            c.polyline(&[
                (6.0, 15.0),
                (4.5, 15.0),
                (3.5, 14.0),
                (3.5, 4.5),
                (4.5, 3.5),
                (14.0, 3.5),
                (15.0, 4.5),
                (15.0, 6.0),
            ]);
        }

        IconKind::Eye => {
            c.arc(12.0, 16.8, 10.6, PI + 0.62, TAU - 0.62, 12);
            c.arc(12.0, 7.2, 10.6, 0.62, PI - 0.62, 12);
            c.circle(12.0, 12.0, 3.0);
        }

        IconKind::EyeOff => {
            c.arc(12.0, 16.8, 10.6, PI + 0.62, TAU - 0.62, 12);
            c.arc(12.0, 7.2, 10.6, 0.62, PI - 0.62, 12);
            c.circle(12.0, 12.0, 2.8);
            c.line(3.5, 3.5, 20.5, 20.5);
        }

        IconKind::Plus => {
            c.line(12.0, 5.0, 12.0, 19.0);
            c.line(5.0, 12.0, 19.0, 12.0);
        }

        IconKind::QrCode => {
            c.round_rect(3.5, 3.5, 6.5, 6.5, 1.0);
            c.round_rect(14.0, 3.5, 6.5, 6.5, 1.0);
            c.round_rect(3.5, 14.0, 6.5, 6.5, 1.0);
            c.filled_rect(5.8, 5.8, 1.9, 1.9, 0.3);
            c.filled_rect(16.3, 5.8, 1.9, 1.9, 0.3);
            c.filled_rect(5.8, 16.3, 1.9, 1.9, 0.3);
            c.filled_rect(14.0, 14.0, 2.5, 2.5, 0.3);
            c.filled_rect(18.0, 14.0, 2.5, 2.5, 0.3);
            c.filled_rect(14.0, 18.0, 2.5, 2.5, 0.3);
            c.filled_rect(18.0, 18.0, 2.5, 2.5, 0.3);
        }

        IconKind::ScanLine => {
            // 4 corner brackets + scan line
            c.polyline(&[(3.5, 8.0), (3.5, 4.5), (4.5, 3.5), (8.0, 3.5)]);
            c.polyline(&[(16.0, 3.5), (19.5, 3.5), (20.5, 4.5), (20.5, 8.0)]);
            c.polyline(&[(20.5, 16.0), (20.5, 19.5), (19.5, 20.5), (16.0, 20.5)]);
            c.polyline(&[(8.0, 20.5), (4.5, 20.5), (3.5, 19.5), (3.5, 16.0)]);
            c.line(6.0, 12.0, 18.0, 12.0);
        }

        IconKind::UserPlus => {
            c.circle(9.5, 8.0, 3.5);
            c.arc(9.5, 20.8, 6.5, PI + 0.18, TAU - 0.18, 12);
            c.line(18.5, 8.5, 18.5, 14.5);
            c.line(15.5, 11.5, 21.5, 11.5);
        }

        IconKind::Phone => {
            c.closed_path(&[
                (5.2, 4.0),
                (8.6, 4.0),
                (10.2, 8.2),
                (8.0, 10.2),
                (10.0, 13.8),
                (13.8, 16.0),
                (15.8, 13.8),
                (20.0, 15.4),
                (20.0, 18.8),
                (18.0, 20.5),
                (12.2, 19.2),
                (7.0, 14.5),
                (4.0, 8.5),
                (4.2, 5.5),
            ]);
        }

        IconKind::PhoneOff => {
            c.polyline(&[
                (10.5, 5.0),
                (8.6, 4.0),
                (5.2, 4.0),
                (4.2, 5.5),
                (4.0, 8.5),
                (7.0, 14.5),
                (12.2, 19.2),
                (18.0, 20.5),
                (20.0, 18.8),
                (20.0, 15.4),
                (17.5, 14.5),
            ]);
            c.line(3.5, 3.5, 20.5, 20.5);
        }

        IconKind::PhoneIncoming => {
            // Phone receiver + incoming arrow top-right
            c.closed_path(&[
                (5.2, 4.5),
                (8.4, 4.5),
                (9.8, 8.5),
                (7.8, 10.3),
                (10.0, 13.8),
                (13.7, 16.2),
                (15.5, 14.2),
                (19.5, 15.6),
                (19.5, 18.8),
                (17.8, 20.3),
                (12.2, 19.0),
                (7.0, 14.5),
                (4.2, 8.8),
            ]);
            c.line(20.5, 3.5, 14.5, 9.5);
            c.polyline(&[(14.5, 5.5), (14.5, 9.5), (18.5, 9.5)]);
        }

        IconKind::Mic => {
            c.round_rect(9.0, 3.0, 6.0, 11.0, 3.0);
            c.arc(12.0, 11.5, 6.2, 0.0, PI, 12);
            c.line(12.0, 17.7, 12.0, 21.0);
            c.line(8.5, 21.0, 15.5, 21.0);
        }

        IconKind::MicOff => {
            c.round_rect(9.0, 3.0, 6.0, 11.0, 3.0);
            c.arc(12.0, 11.5, 6.2, 0.2, PI - 0.15, 10);
            c.line(12.0, 17.7, 12.0, 21.0);
            c.line(8.5, 21.0, 15.5, 21.0);
            c.line(3.5, 3.5, 20.5, 20.5);
        }

        IconKind::Volume2 => {
            c.closed_path(&[
                (3.5, 9.5),
                (7.5, 9.5),
                (12.0, 5.5),
                (12.0, 18.5),
                (7.5, 14.5),
                (3.5, 14.5),
            ]);
            c.arc(13.0, 12.0, 3.8, -0.75, 0.75, 8);
            c.arc(13.0, 12.0, 7.0, -0.78, 0.78, 10);
        }

        IconKind::VolumeX => {
            c.closed_path(&[
                (3.5, 9.5),
                (7.5, 9.5),
                (12.0, 5.5),
                (12.0, 18.5),
                (7.5, 14.5),
                (3.5, 14.5),
            ]);
            c.line(16.0, 9.2, 21.0, 14.8);
            c.line(21.0, 9.2, 16.0, 14.8);
        }

        IconKind::Folder => {
            c.closed_path(&[
                (3.0, 6.0),
                (4.2, 4.8),
                (9.2, 4.8),
                (11.2, 7.2),
                (20.0, 7.2),
                (21.0, 8.2),
                (21.0, 18.5),
                (20.0, 19.5),
                (4.0, 19.5),
                (3.0, 18.5),
            ]);
        }

        IconKind::Send => {
            c.closed_path(&[(20.8, 3.2), (14.2, 20.8), (11.0, 13.0), (3.2, 9.8)]);
            c.line(20.8, 3.2, 11.0, 13.0);
        }

        IconKind::RefreshCw => {
            c.arc(12.0, 12.0, 7.8, -0.25, PI - 0.55, 12);
            c.arc(12.0, 12.0, 7.8, PI - 0.25, TAU - 0.55, 12);
            // Arrow heads
            c.polyline(&[(17.0, 4.2), (19.6, 7.5), (15.8, 8.2)]);
            c.polyline(&[(7.0, 19.8), (4.4, 16.5), (8.2, 15.8)]);
        }

        IconKind::Pencil => {
            c.closed_path(&[
                (16.5, 3.5),
                (20.5, 7.5),
                (8.5, 19.5),
                (3.8, 20.2),
                (4.5, 15.5),
            ]);
            c.line(14.0, 6.0, 18.0, 10.0);
        }

        IconKind::ArrowLeft => {
            c.line(19.5, 12.0, 4.5, 12.0);
            c.polyline(&[(11.0, 5.5), (4.5, 12.0), (11.0, 18.5)]);
        }

        IconKind::ChevronRight => {
            c.polyline(&[(9.0, 5.5), (15.5, 12.0), (9.0, 18.5)]);
        }

        IconKind::ChevronDown => {
            c.polyline(&[(5.5, 9.0), (12.0, 15.5), (18.5, 9.0)]);
        }

        IconKind::Maximize2 => {
            c.polyline(&[(14.5, 4.0), (20.0, 4.0), (20.0, 9.5)]);
            c.line(13.8, 10.2, 20.0, 4.0);
            c.polyline(&[(9.5, 20.0), (4.0, 20.0), (4.0, 14.5)]);
            c.line(10.2, 13.8, 4.0, 20.0);
        }

        IconKind::Minimize2 => {
            c.polyline(&[(14.0, 4.5), (14.0, 10.0), (19.5, 10.0)]);
            c.line(20.0, 4.0, 14.0, 10.0);
            c.polyline(&[(4.5, 14.0), (10.0, 14.0), (10.0, 19.5)]);
            c.line(4.0, 20.0, 10.0, 14.0);
        }

        IconKind::Power => {
            c.line(12.0, 3.0, 12.0, 12.0);
            c.arc(12.0, 12.8, 7.6, -FRAC_PI_2 + 0.55, TAU - FRAC_PI_2 - 0.55, 18);
        }

        IconKind::Check => {
            c.polyline(&[(4.5, 12.5), (9.5, 17.5), (19.5, 6.5)]);
        }

        IconKind::X => {
            c.line(5.5, 5.5, 18.5, 18.5);
            c.line(18.5, 5.5, 5.5, 18.5);
        }

        IconKind::File => {
            c.closed_path(&[
                (5.5, 3.0),
                (14.0, 3.0),
                (18.5, 7.5),
                (18.5, 20.0),
                (17.5, 21.0),
                (6.5, 21.0),
                (5.5, 20.0),
            ]);
            c.polyline(&[(14.0, 3.0), (14.0, 7.5), (18.5, 7.5)]);
        }

        IconKind::Paperclip => {
            c.polyline(&[
                (19.5, 10.5),
                (10.8, 19.2),
                (8.5, 20.0),
                (6.0, 19.2),
                (4.8, 17.0),
                (5.6, 14.4),
                (14.8, 5.2),
                (16.8, 4.6),
                (18.6, 5.6),
                (19.0, 7.6),
                (17.8, 9.2),
                (10.0, 17.0),
                (8.6, 17.0),
                (8.4, 15.6),
                (15.2, 8.8),
            ]);
        }

        IconKind::Info => {
            c.circle(12.0, 12.0, 9.2);
            c.line(12.0, 11.2, 12.0, 16.5);
            c.dot(12.0, 8.0, 0.9);
        }

        IconKind::Trash => {
            c.line(3.5, 6.0, 20.5, 6.0);
            c.polyline(&[(8.5, 6.0), (9.2, 3.5), (14.8, 3.5), (15.5, 6.0)]);
            c.polyline(&[(5.5, 6.0), (6.5, 19.8), (7.5, 20.8), (16.5, 20.8), (17.5, 19.8), (18.5, 6.0)]);
            c.line(10.0, 10.2, 10.0, 16.8);
            c.line(14.0, 10.2, 14.0, 16.8);
        }

        IconKind::Keyboard => {
            c.round_rect(2.5, 5.5, 19.0, 13.0, 2.0);
            for &x in &[6.0, 9.5, 13.0, 16.5] {
                c.dot(x, 9.5, 0.7);
            }
            for &x in &[7.2, 11.0, 14.8, 17.5] {
                c.dot(x, 12.5, 0.7);
            }
            c.line(7.5, 15.5, 16.5, 15.5);
        }

        IconKind::SlidersHorizontal => {
            c.line(3.5, 6.0, 9.0, 6.0);
            c.line(13.0, 6.0, 20.5, 6.0);
            c.circle(11.0, 6.0, 2.0);
            c.line(3.5, 12.0, 15.0, 12.0);
            c.line(19.0, 12.0, 20.5, 12.0);
            c.circle(17.0, 12.0, 2.0);
            c.line(3.5, 18.0, 6.0, 18.0);
            c.line(10.0, 18.0, 20.5, 18.0);
            c.circle(8.0, 18.0, 2.0);
        }

        IconKind::CheckCircle => {
            c.circle(12.0, 12.0, 9.2);
            c.polyline(&[(8.2, 12.2), (10.8, 14.8), (16.0, 9.4)]);
        }
    }
}

/// Compact square monochrome icon button (`32×32`, 6px radius, 1px subtle border).
pub fn icon_button(ui: &mut Ui, palette: &ThemePalette, icon: IconKind, tooltip: &str) -> Response {
    icon_button_sized(ui, palette, icon, 32.0, 16.0, tooltip)
}

/// Square monochrome icon button with explicit outer size and glyph size.
pub fn icon_button_sized(
    ui: &mut Ui,
    palette: &ThemePalette,
    icon: IconKind,
    button_size: f32,
    icon_size: f32,
    tooltip: &str,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(button_size), Sense::click());
    if ui.is_rect_visible(rect) {
        let (bg, border, fg) = if response.is_pointer_button_down_on() {
            (palette.surface_active, palette.primary, palette.text_primary)
        } else if response.hovered() {
            (palette.surface_hover, palette.border_strong, palette.text_primary)
        } else {
            (palette.surface, palette.border_subtle, palette.text_secondary)
        };
        let painter = ui.painter();
        painter.rect(
            rect,
            radius::sm(),
            bg,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(icon_size));
        paint_icon(painter, icon_rect, icon, fg);
    }
    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Context;

    #[test]
    fn all_icons_paint_without_panicking() {
        let ctx = Context::default();
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let painter = ui.painter();
                for (i, &icon) in IconKind::ALL.iter().enumerate() {
                    let r = Rect::from_min_size(pos2((i as f32) * 24.0, 0.0), vec2(20.0, 20.0));
                    paint_icon(painter, r, icon, Color32::WHITE);
                }
            });
        });
    }
}
