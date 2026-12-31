//! Lettering, instruments and panels.

use crate::aircraft::Aircraft;
use crate::util::*;
use macroquad::prelude::*;

pub const CREAM: u32 = 0xf3ead6;
pub const NAVY: u32 = 0x111c26;
pub const SIGNAL: u32 = 0xe2502f;
pub const BRASS: u32 = 0xe3b75c;

pub struct Ui {
    pub b: Font,
    pub c: Font,
}

impl Ui {
    pub fn text(&self, s: &str, x: f32, y: f32, size: f32, col: Color) {
        self.put(&self.b, s, x, y, size, col, 0.0);
    }
    pub fn cond(&self, s: &str, x: f32, y: f32, size: f32, col: Color) {
        self.put(&self.c, s, x, y, size, col, 0.0);
    }
    pub fn mid(&self, s: &str, x: f32, y: f32, size: f32, col: Color) {
        self.put(&self.b, s, x, y, size, col, 0.5);
    }
    pub fn right(&self, s: &str, x: f32, y: f32, size: f32, col: Color) {
        self.put(&self.b, s, x, y, size, col, 1.0);
    }
    fn put(&self, f: &Font, s: &str, x: f32, y: f32, size: f32, col: Color, align: f32) {
        // Rasterised at double size: the scene is drawn at 2x and scaled down.
        let px = (size * 2.0) as u16;
        let w = if align > 0.0 { measure_text(s, Some(f), px, 0.5).width } else { 0.0 };
        draw_text_ex(s, x - w * align, y, TextParams { font: Some(f), font_size: px, font_scale: 0.5, color: col, ..Default::default() });
    }
    pub fn width(&self, s: &str, size: f32) -> f32 {
        measure_text(s, Some(&self.b), (size * 2.0) as u16, 0.5).width
    }

    pub fn key(&self, x: f32, y: f32, label: &str) -> f32 {
        let w = (self.width(label, 13.0) + 14.0).max(24.0);
        rrect(x, y - 16.0, w, 24.0, 4.0, hex(0x9d927a));
        rrect(x, y - 17.0, w, 22.0, 4.0, hex(CREAM));
        self.mid(label, x + w / 2.0, y - 1.0, 13.0, hex(NAVY));
        w
    }

    fn dial(&self, c: Vec2, r: f32) {
        draw_poly(c.x + 2.0, c.y + 4.0, 72, r + 5.0, 0.0, alpha(BLACK, 0.35));
        draw_poly(c.x, c.y, 72, r + 5.0, 0.0, hex(0x2b3238));
        draw_poly(c.x, c.y, 72, r + 3.0, 0.0, hex(0x7b8489));
        draw_poly(c.x, c.y, 72, r + 0.5, 0.0, hex(0x0b1014));
        draw_poly(c.x, c.y, 72, r - 1.0, 0.0, hex(0x151d23));
    }

    fn needle(c: Vec2, a: f32, len: f32, w: f32, col: Color) {
        let d = vec2(a.sin(), -a.cos());
        let n = d.perp() * w;
        fill_convex(&[c - d * len * 0.18 - n, c + d * len, c - d * len * 0.18 + n], col);
    }

    /// The card turns under a fixed aircraft, like the ground does. The red
    /// arrow is the bearing to the target.
    pub fn compass(&self, c: Vec2, r: f32, heading: f32, target: f32) {
        self.dial(c, r);
        for i in 0..36 {
            let a = i as f32 * 0.174533 - heading;
            let d = vec2(a.sin(), -a.cos());
            let l = if i % 9 == 0 { 11.0 } else if i % 3 == 0 { 8.0 } else { 4.0 };
            let (p, q) = (c + d * (r - 4.0), c + d * (r - 4.0 - l));
            draw_line(p.x, p.y, q.x, q.y, if i % 3 == 0 { 1.8 } else { 1.0 }, alpha(hex(CREAM), if i % 3 == 0 { 0.9 } else { 0.5 }));
        }
        for (i, s) in ["N", "E", "S", "W"].iter().enumerate() {
            let a = i as f32 * 1.570796 - heading;
            let p = c + vec2(a.sin(), -a.cos()) * (r - 25.0);
            self.mid(s, p.x, p.y + 6.0, 17.0, hex(if i == 0 { BRASS } else { CREAM }));
        }
        let a = target - heading;
        let d = vec2(a.sin(), -a.cos());
        let n = d.perp();
        let tip = c + d * (r - 7.0);
        fill_convex(&[tip, tip - d * 20.0 + n * 10.0, tip - d * 20.0 - n * 10.0], hex(SIGNAL));
        let (p, q) = (c + d * 15.0, tip - d * 19.0);
        draw_line(p.x, p.y, q.x, q.y, 5.0, hex(SIGNAL));
        // Fixed aircraft symbol and lubber line.
        draw_line(c.x, c.y - 10.0, c.x, c.y + 11.0, 3.0, hex(CREAM));
        draw_line(c.x - 12.0, c.y - 1.0, c.x + 12.0, c.y - 1.0, 3.0, hex(CREAM));
        draw_line(c.x - 5.0, c.y + 10.0, c.x + 5.0, c.y + 10.0, 2.0, hex(CREAM));
        draw_triangle(vec2(c.x - 6.0, c.y - r - 7.0), vec2(c.x + 6.0, c.y - r - 7.0), vec2(c.x, c.y - r + 5.0), hex(BRASS));
    }

    fn airspeed(&self, c: Vec2, r: f32, mph: f32) {
        self.dial(c, r);
        let ang = |v: f32| lerp(-2.3, 2.3, (v / 300.0).clamp(0.0, 1.0));
        for i in 0..=6 {
            let a = ang(i as f32 * 50.0);
            let d = vec2(a.sin(), -a.cos());
            let (p, q) = (c + d * (r - 2.0), c + d * (r - 6.0));
            draw_line(p.x, p.y, q.x, q.y, 1.3, alpha(if i < 2 { hex(SIGNAL) } else { hex(CREAM) }, 0.9));
        }
        Self::needle(c, ang(mph), r - 5.0, 1.6, hex(CREAM));
        draw_circle(c.x, c.y, 2.4, hex(0x7b8489));
    }

    /// A thin gauge with its name in front.
    fn gauge(&self, x: f32, y: f32, w: f32, label: &str, v: f32, col: Color) {
        self.cond(label, x, y, 12.0, hex(CREAM));
        rrect(x + 52.0, y - 7.0, w - 52.0, 6.0, 2.0, hex(0x070b0e));
        rrect(x + 52.5, y - 6.5, (w - 53.0) * v.clamp(0.02, 1.0), 5.0, 1.5, col);
    }

    pub fn plate(&self, x: f32, y: f32, w: f32, h: f32) {
        rrect(x, y, w, h, 5.0, alpha(hex(NAVY), 0.74));
    }
}

/// Letters cut like a stencil: straight strokes, clipped corners, and the
/// bridges a real stencil needs. Returns the advance.
pub fn stencil(s: &str, x: f32, y: f32, h: f32, col: Color) -> f32 {
    let (w, t, g) = (h * 0.62, h * 0.2, h * 0.045);
    let k = t * 0.95;
    let mut cx = x;
    for ch in s.chars() {
        let r = |a: f32, b: f32, c: f32, d: f32| draw_rectangle(cx + a, y + b, c, d, col);
        let p = |v: &[(f32, f32)]| fill_convex(&v.iter().map(|q| vec2(cx + q.0, y + q.1)).collect::<Vec<_>>(), col);
        // Right-hand bowl between two heights, joined to a stem on the left.
        let bowl = |a: f32, b: f32| {
            p(&[(t + g, a), (w - k, a), (w, a + k), (w - t, a + t), (t + g, a + t)]);
            p(&[(w, a + k), (w, b - k), (w - t, b - t), (w - t, a + t)]);
            p(&[(w, b - k), (w - k, b), (t + g, b), (t + g, b - t), (w - t, b - t)]);
        };
        let mut adv = w;
        match ch {
            'B' => {
                r(0.0, 0.0, t, h);
                bowl(0.0, h * 0.52);
                bowl(h * 0.48, h);
            }
            'R' => {
                r(0.0, 0.0, t, h);
                bowl(0.0, h * 0.58);
                p(&[(t + g * 2.0, h * 0.62), (t * 2.1 + g, h * 0.62), (w + t * 0.12, h), (w - t * 1.05, h)]);
            }
            'O' => {
                let m = w / 2.0;
                for f in [false, true] {
                    let q = |v: &[(f32, f32)]| p(&v.iter().map(|a| (if f { w - a.0 } else { a.0 }, a.1)).collect::<Vec<_>>());
                    q(&[(m - g / 2.0, 0.0), (k, 0.0), (0.0, k), (t, t), (m - g / 2.0, t)]);
                    q(&[(0.0, k), (0.0, h - k), (t, h - t), (t, t)]);
                    q(&[(0.0, h - k), (k, h), (m - g / 2.0, h), (m - g / 2.0, h - t), (t, h - t)]);
                }
            }
            'M' => {
                adv = w * 1.3;
                r(0.0, 0.0, t, h);
                r(adv - t, 0.0, t, h);
                let m = adv / 2.0;
                p(&[(t + g, 0.0), (t + g, t * 1.5), (m, h * 0.72), (m, h * 0.38)]);
                p(&[(adv - t - g, 0.0), (adv - t - g, t * 1.5), (m, h * 0.72), (m, h * 0.38)]);
            }
            'E' => {
                adv = w * 0.88;
                r(0.0, 0.0, t, h);
                for (a, l) in [(0.0, adv), (h / 2.0 - t / 2.0, adv * 0.88), (h - t, adv)] {
                    r(t + g, a, l - t - g, t);
                }
            }
            '2' => {
                p(&[(0.0, k), (k, 0.0), (w - k, 0.0), (w, k), (w - t, t), (t, t), (t, h * 0.3), (0.0, h * 0.3)][0..6]);
                p(&[(0.0, k), (t, t), (t, h * 0.3), (0.0, h * 0.3)]);
                p(&[(w, k), (w, h * 0.42), (w - t, h * 0.38), (w - t, t)]);
                p(&[(w, h * 0.42 + g), (t * 1.2, h - t - g), (0.0, h - t - g), (0.0, h - t * 1.5), (w - t, h * 0.38 + g)]);
                r(0.0, h - t, w, t);
            }
            '7' => {
                r(0.0, 0.0, w, t);
                p(&[(w - t * 1.12, t + g), (w, t + g), (w, t * 1.4), (t * 1.75, h), (t * 0.55, h)]);
            }
            _ => adv = w * 0.4,
        }
        cx += adv + h * 0.13;
    }
    cx - x
}

pub struct Hud {
    pub heading: f32,
    pub bearing: f32,
    pub mph: f32,
    pub front: u32,
    pub rear: u32,
    pub bombs: usize,
    pub fuel: f32,
    pub hull: f32,
    /// Damage to the target, 0..1 of what is needed.
    pub target: f32,
    pub miles: f32,
    /// How much of the way there we have come, 0..1.
    pub way: f32,
    /// Seconds until a train gets away, if it can.
    pub tunnel: Option<f32>,
}

impl Ui {
    /// Kept small and in the corners: the view is what matters.
    pub fn hud(&self, art: &Aircraft, d: &Hud) {
        // Top left: how far to go, and the damage done once there is some.
        let hit = d.target > 0.0;
        let rows = 1 + hit as i32 + d.tunnel.is_some() as i32;
        self.plate(8.0, 8.0, 176.0, 6.0 + 16.0 * rows as f32);
        self.gauge(16.0, 23.0, 118.0, "Target", d.way, hex(BRASS));
        self.right(&format!("{:.1} mi", d.miles), 178.0, 23.0, 11.0, hex(CREAM));
        if hit {
            self.gauge(16.0, 39.0, 118.0, "Damage", d.target, hex(SIGNAL));
            self.right(&format!("{:.0}%", d.target * 100.0), 178.0, 39.0, 11.0, hex(CREAM));
        }
        if let Some(s) = d.tunnel {
            let y = 7.0 + 16.0 * rows as f32;
            let c = hex(if s < 75.0 { SIGNAL } else { CREAM });
            self.cond("Train reaches tunnel in", 16.0, y, 11.0, hex(CREAM));
            self.right(&format!("{}:{:02}", s as u32 / 60, s as u32 % 60), 178.0, y, 11.0, c);
        }

        xf(vec2(1229.0, 667.0), 0.0, 0.5, || self.compass(Vec2::ZERO, 82.0, d.heading, d.bearing));

        self.plate(8.0, 674.0, 184.0, 38.0);
        self.airspeed(vec2(28.0, 693.0), 13.0, d.mph);
        self.text(&format!("{:.0}", d.mph), 47.0, 692.0, 12.0, hex(CREAM));
        self.cond("mph", 47.0, 705.0, 11.0, alpha(hex(CREAM), 0.8));
        self.gauge(76.0, 690.0, 108.0, "Fuel", d.fuel, if d.fuel < 0.18 { hex(SIGNAL) } else { hex(BRASS) });
        self.gauge(76.0, 706.0, 108.0, "Airframe", d.hull, if d.hull < 0.35 { hex(SIGNAL) } else { hex(0x8fb56b) });

        // Bottom middle: guns and bombs on one line.
        let slots = d.bombs.max(5);
        let w = 176.0 + slots as f32 * 11.0;
        let x = 640.0 - w / 2.0;
        self.plate(x, 690.0, w, 22.0);
        let low = |n: u32| hex(if n < 60 { SIGNAL } else { CREAM });
        xf(vec2(x + 7.0, 707.0), 0.0, 0.62, || {
            self.key(0.0, 0.0, "SPACE");
            self.key(133.0, 0.0, "R");
            self.key(235.0, 0.0, "B");
        });
        self.text(&d.front.to_string(), x + 47.0, 706.0, 12.0, low(d.front));
        self.text(&d.rear.to_string(), x + 109.0, 706.0, 12.0, low(d.rear));
        for i in 0..slots {
            art.bomb.draw(vec2(x + 176.0 + i as f32 * 11.0, 701.0), 0.0, 0.52, if i < d.bombs { WHITE } else { Color::new(0.0, 0.0, 0.0, 0.55) });
        }
    }

    /// Supply crates, dropped by parachute.
    pub fn crate_icon(&self, p: Vec2, s: f32, kind: usize) {
        xf(p, 0.0, s, || {
            draw_circle(9.0, 14.0, 23.0, Color::new(0.0, 0.0, 0.05, 0.25));
            for i in 0..10 {
                let (a, b) = (i as f32 * 0.6283, (i + 1) as f32 * 0.6283);
                let c = if i % 2 == 0 { hex(CREAM) } else { hex([0x5d9a5a, 0xd9a53a, 0xc9462e, 0x3f6fa8][kind]) };
                draw_triangle(Vec2::ZERO, Vec2::from_angle(a) * 25.0, Vec2::from_angle(b) * 25.0, c);
            }
            rrect(-13.0, -13.0, 26.0, 26.0, 3.0, hex(0x4a3420));
            rrect(-11.5, -11.5, 23.0, 23.0, 2.0, hex(0xb98d55));
            match kind {
                0 => {
                    draw_rectangle(-7.5, -2.5, 15.0, 5.0, hex(0x2f5f34));
                    draw_rectangle(-2.5, -7.5, 5.0, 15.0, hex(0x2f5f34));
                }
                1 => {
                    for x in [-6.0, 0.0, 6.0] {
                        body(x, &[(-8.0, 0.5), (-5.0, 1.8), (-2.0, 2.2), (7.0, 2.2)], hex(0x7a4c16));
                    }
                }
                3 => {
                    body(0.0, &[(-9.0, 0.6), (-6.0, 3.2), (-1.0, 4.4), (4.0, 3.0), (8.0, 1.0)], hex(0x2f3a24));
                    draw_rectangle(-4.5, 5.0, 9.0, 3.6, hex(0x2f3a24));
                }
                _ => {
                    rrect(-6.0, -6.0, 12.0, 14.0, 2.0, hex(0x9c2a18));
                    draw_rectangle(-4.0, -8.5, 5.0, 3.0, hex(0x9c2a18));
                    draw_line(-4.0, -3.5, 4.0, 5.5, 1.4, hex(0xe9b9a4));
                    draw_line(4.0, -3.5, -4.0, 5.5, 1.4, hex(0xe9b9a4));
                }
            }
        });
    }
}
