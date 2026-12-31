//! Every aircraft, drawn once at start-up and baked. Ours are bare metal with
//! red tips; theirs are dark with yellow noses, so friend and foe read at a
//! glance over fields, snow or city.

use crate::rng::Rng;
use crate::util::*;
use macroquad::prelude::*;

pub const METAL: u32 = 0xc3c8ca;
pub const RED: u32 = 0xc83a26;

pub struct Aircraft {
    pub bomber: Spr,
    pub bomber_hurt: [Spr; 2],
    pub escort: Spr,
    pub falke: Spr,
    pub ace: Spr,
    pub dorn: Spr,
    pub zwilling: Spr,
    pub bomb: Spr,
}

fn both(f: impl Fn(f32)) {
    f(-1.0);
    f(1.0);
}

fn wing(s: f32, st: &[(f32, f32, f32)], col: Color) {
    let v: Vec<_> = st.iter().map(|(x, a, b)| (x * s, *a, *b)).collect();
    surf(&v, col);
}

fn star(c: Vec2, r: f32) {
    draw_rectangle(c.x - r * 1.75, c.y - r * 0.3, r * 3.5, r * 0.6, WHITE);
    draw_circle(c.x, c.y, r, hex(0x24365c));
    let p: Vec<Vec2> = (0..10).map(|i| c + Vec2::from_angle(-1.5708 + i as f32 * 0.62832) * if i % 2 == 0 { r * 0.92 } else { r * 0.38 }).collect();
    fill_star(c, &p, WHITE);
}

fn cross(c: Vec2, r: f32) {
    for (t, l, col) in [(0.42, 1.0, 0xe9e6da), (0.22, 1.0, 0x17191b)] {
        draw_rectangle(c.x - r * l, c.y - r * t, r * 2.0 * l, r * t * 2.0, hex(col));
        draw_rectangle(c.x - r * t, c.y - r * l, r * t * 2.0, r * 2.0 * l, hex(col));
    }
}

fn mottle(seed: u64, n: usize, hw: f32, y0: f32, y1: f32, col: Color) {
    let mut r = Rng::new(seed);
    for _ in 0..n {
        soft_ellipse(r.range(-hw, hw), r.range(y0, y1), r.range(3.0, 7.0), r.range(2.0, 4.0), col, 3);
    }
}

fn canopy(y0: f32, y1: f32, hw: f32) {
    body(0.0, &[(y0, hw * 0.4), (y0 + 2.0, hw), (y1 - 5.0, hw * 0.9), (y1, hw * 0.3)], hex(0x4a6f86));
    draw_line(0.0, y0 + 1.0, 0.0, y1 - 1.0, 0.7, hex(0x2a2f33));
    let mut y = y0 + 3.0;
    while y < y1 - 2.0 {
        draw_line(-hw, y, hw, y, 0.7, hex(0x2a2f33));
        y += 3.5;
    }
    draw_line(-hw * 0.5, y0 + 2.5, -hw * 0.5, y1 - 5.0, 0.8, alpha(WHITE, 0.55));
}

const BOMBER_WING: [(f32, f32, f32); 6] = [(6.0, -38.0, 16.0), (40.0, -32.0, 13.0), (76.0, -25.5, 9.0), (106.0, -20.0, 5.0), (113.0, -17.0, 2.0), (117.0, -10.0, -4.0)];

fn draw_bomber(font: &Font) {
    let m = hex(METAL);
    let line = alpha(hex(0x4d565c), 0.55);
    // Tailplane first, then wings, then the fuselage over both.
    both(|s| {
        wing(s, &[(2.0, 60.0, 84.0), (36.0, 67.0, 83.0), (42.0, 69.0, 81.0), (45.0, 73.0, 78.0)], m);
        wing(s, &[(36.0, 67.0, 83.0), (42.0, 69.0, 81.0), (45.0, 73.0, 78.0)], hex(RED));
        draw_line(5.0 * s, 77.0, 36.0 * s, 77.0, 0.7, line);
        wing(s, &BOMBER_WING, m);
        wing(s, &[(98.0, -21.5, 6.0), (106.0, -20.0, 5.0), (113.0, -17.0, 2.0), (117.0, -10.0, -4.0)], hex(RED));
        // Panel joints, ailerons, flaps.
        for x in [24.0, 53.0, 86.0] {
            draw_line(x * s, -34.0 + x * 0.14, x * s, 14.5 - x * 0.08, 0.6, line);
        }
        draw_line(8.0 * s, -20.0, 106.0 * s, -10.0, 0.5, line);
        draw_line(8.0 * s, 6.0, 58.0 * s, 4.5, 0.8, line);
        draw_line(58.0 * s, 4.5, 106.0 * s, 0.0, 1.0, line);
        for (x, y) in [(37.0, -56.0), (71.0, -50.0)] {
            // Exhaust stain runs back over the wing from each engine.
            for i in 0..6 {
                soft_ellipse(x * s + 3.0, y + 48.0 + i as f32 * 3.5, 4.0, 8.0, Color::new(0.12, 0.10, 0.09, 0.10), 3);
            }
            body(x * s, &[(y, 5.5), (y + 3.0, 8.0), (y + 14.0, 8.6), (y + 34.0, 7.0), (y + 52.0, 2.0)], m);
            body(x * s, &[(y, 5.5), (y + 3.0, 8.2), (y + 9.0, 8.7)], hex(0x8d3325));
            draw_line(x * s - 8.6, y + 14.0, x * s + 8.6, y + 14.0, 1.0, alpha(BLACK, 0.4));
            draw_circle(x * s, y + 0.5, 3.6, hex(0x26282a));
        }
    });
    body(0.0, &[(-91.0, 1.5), (-88.0, 5.5), (-80.0, 9.0), (-64.0, 11.2), (-20.0, 12.2), (14.0, 12.0), (44.0, 9.4), (72.0, 6.5), (90.0, 5.0), (94.0, 3.0)], m);
    // Dull green anti-glare panel ahead of the cockpit.
    body(0.0, &[(-79.0, 4.5), (-66.0, 6.5)], hex(0x4b5236));
    // Glazed nose.
    body(0.0, &[(-92.0, 1.0), (-89.0, 5.5), (-82.0, 8.4), (-79.0, 9.0)], hex(0x5d8296));
    draw_line(0.0, -92.0, 0.0, -79.0, 0.7, hex(0x3a4247));
    draw_line(-7.5, -84.0, 7.5, -84.0, 0.7, hex(0x3a4247));
    // Cockpit.
    quad([vec2(-6.0, -66.0), vec2(6.0, -66.0), vec2(8.5, -60.0), vec2(-8.5, -60.0)], hex(0x34536a));
    quad([vec2(-8.5, -59.0), vec2(8.5, -59.0), vec2(7.0, -51.0), vec2(-7.0, -51.0)], hex(0x46697f));
    draw_line(0.0, -66.0, 0.0, -51.0, 1.0, m);
    draw_line(-5.0, -64.5, -6.5, -61.0, 1.0, alpha(WHITE, 0.7));
    draw_line(-6.5, -57.5, -5.8, -53.0, 1.0, alpha(WHITE, 0.6));
    // Top hatch, bomb-bay seam and frames.
    draw_circle(0.0, -39.0, 6.4, hex(0x4e585e));
    draw_circle(0.0, -39.0, 5.2, hex(0x5d8296));
    draw_line(-5.0, -39.0, 5.0, -39.0, 0.8, hex(0x3a4247));
    draw_circle(-1.8, -41.0, 1.4, alpha(WHITE, 0.6));
    for y in [-28.0f32, -8.0, 14.0, 32.0, 50.0] {
        draw_line(-11.0 + y.max(0.0) * 0.07, y, 11.0 - y.max(0.0) * 0.07, y, 0.6, line);
    }
    // Red band and fin.
    body(0.0, &[(52.0, 8.7), (59.0, 7.9)], hex(RED));
    fill_convex(&[vec2(-0.7, 42.0), vec2(0.7, 42.0), vec2(1.7, 66.0), vec2(1.7, 86.0), vec2(0.0, 90.0), vec2(-1.7, 86.0), vec2(-1.7, 66.0)], hex(0xe2e6e7));
    draw_line(1.9, 58.0, 1.9, 87.0, 0.9, alpha(BLACK, 0.35));
    // Tail turret glazing; the guns are drawn live so they can swing.
    draw_circle(0.0, 92.0, 5.2, hex(0x4e585e));
    draw_circle(0.0, 92.5, 4.0, hex(0x5d8296));
    star(vec2(-87.0, -8.0), 8.2);
    draw_text_ex("27", 75.5, 1.0, TextParams { font: Some(font), font_size: 80, font_scale: 0.25, color: hex(0x1f2a35), ..Default::default() });
}

fn draw_damage(level: usize) {
    let mut r = Rng::new(270 + level as u64);
    let n = [16, 34][level];
    for _ in 0..n {
        let s = if r.chance(0.5) { -1.0 } else { 1.0 };
        let p = if r.chance(0.3) { vec2(r.range(-8.0, 8.0), r.range(-60.0, 60.0)) } else { vec2(s * r.range(14.0, 92.0), r.range(-16.0, 2.0)) };
        draw_circle(p.x, p.y, 1.9, hex(0xe9eef0));
        draw_circle(p.x, p.y, 1.3, hex(0x15181a));
    }
    if level == 1 {
        // Skin torn off to the ribs, and soot from an engine that burned.
        for (c, rx, ry) in [(vec2(-54.0, 0.0), 11.0, 8.0), (vec2(90.0, -14.0), 8.0, 6.0), (vec2(26.0, 77.0), 7.0, 5.0)] {
            soft_ellipse(c.x, c.y, rx * 1.9, ry * 1.8, Color::new(0.06, 0.05, 0.05, 0.6), 4);
            let j = jagged(&mut r, c, rx, ry, 14);
            fill_star(c, &j, hex(0x1b1c1e));
            for k in -2..=2 {
                let x = c.x + k as f32 * rx * 0.36;
                draw_line(x, c.y - ry * 0.7, x, c.y + ry * 0.7, 0.9, hex(0x7e868a));
            }
        }
        for i in 0..9 {
            soft_ellipse(37.0, -48.0 + i as f32 * 8.0, 7.0 + i as f32 * 0.5, 9.0, Color::new(0.04, 0.03, 0.03, 0.42), 4);
        }
    }
}

fn draw_escort() {
    let m = hex(METAL);
    both(|s| {
        wing(s, &[(1.0, 25.0, 34.0), (13.0, 27.0, 34.0), (15.0, 29.0, 32.0)], m);
        wing(s, &[(3.0, -12.0, 9.0), (34.0, -7.0, 5.0), (39.0, -5.0, 3.0), (41.0, -2.0, 0.0)], m);
        for x in [12.0, 18.0] {
            wing(s, &[(x, -10.6 + (x - 12.0) * 0.16, 7.6), (x + 3.0, -10.1 + (x - 12.0) * 0.16, 7.3)], hex(0x23282c));
        }
        wing(s, &[(34.0, -7.0, 5.0), (39.0, -5.0, 3.0), (41.0, -2.0, 0.0)], hex(RED));
        draw_line(23.0 * s, -10.0, 23.0 * s, -13.5, 1.0, hex(0x23282c));
    });
    body(0.0, &[(-37.0, 1.0), (-34.0, 3.4), (-22.0, 4.8), (0.0, 5.0), (16.0, 3.8), (32.0, 2.0), (37.0, 1.0)], m);
    body(0.0, &[(-38.0, 0.6), (-34.5, 3.4), (-29.0, 4.2)], hex(RED));
    body(0.0, &[(20.0, 3.5), (32.0, 2.0), (37.0, 1.0)], hex(RED));
    draw_line(0.0, 21.0, 0.0, 37.0, 1.4, hex(0xf0b8a8));
    draw_rectangle(-2.0, -28.0, 4.0, 14.0, hex(0x4b5236));
    canopy(-12.0, 6.0, 3.4);
    star(vec2(-27.0, -1.0), 4.0);
}

fn draw_falke(g: Color, nose: Color) {
    both(|s| {
        wing(s, &[(1.0, 25.0, 33.0), (13.0, 27.0, 33.0), (15.0, 29.0, 31.0)], g);
        wing(s, &[(3.0, -13.0, 7.0), (30.0, -7.0, 4.0), (37.0, -4.5, 2.5), (39.5, -2.0, 0.0)], g);
    });
    mottle(5, 24, 32.0, -6.0, 3.0, Color::new(0.16, 0.22, 0.19, 0.5));
    body(0.0, &[(-36.0, 1.0), (-32.0, 3.4), (-20.0, 4.6), (0.0, 4.4), (16.0, 3.2), (34.0, 1.4)], g);
    body(0.0, &[(-37.0, 0.6), (-33.0, 3.4), (-25.0, 4.4)], nose);
    draw_line(0.0, 20.0, 0.0, 35.0, 1.4, hex(0x98a5a8));
    canopy(-9.0, 4.0, 3.0);
    both(|s| cross(vec2(25.0 * s, -1.5), 4.4));
}

fn draw_dorn() {
    let g = hex(0x4c5843);
    both(|s| {
        wing(s, &[(1.0, 24.0, 35.0), (14.0, 27.0, 34.0), (17.0, 29.0, 32.0)], g);
        wing(s, &[(4.0, -15.0, 8.0), (36.0, -9.0, 4.0), (41.0, -6.0, 1.0)], g);
        draw_line(17.0 * s, -12.0, 17.0 * s, -19.0, 1.4, hex(0x1d1f20));
    });
    mottle(9, 20, 34.0, -8.0, 4.0, Color::new(0.30, 0.24, 0.15, 0.5));
    body(0.0, &[(-33.0, 5.2), (-30.0, 6.8), (-18.0, 7.0), (0.0, 5.4), (18.0, 3.8), (36.0, 1.6)], g);
    body(0.0, &[(-34.0, 5.0), (-31.0, 6.8), (-25.0, 7.2)], hex(0xe3b02c));
    draw_circle(0.0, -33.0, 4.0, hex(0x202224));
    draw_line(0.0, 21.0, 0.0, 36.0, 1.6, hex(0x8b9a78));
    canopy(-13.0, 3.0, 3.6);
    both(|s| cross(vec2(28.0 * s, -2.0), 4.8));
}

fn draw_zwilling() {
    let g = hex(0x545c62);
    both(|s| {
        wing(s, &[(1.0, 38.0, 51.0), (22.0, 40.0, 50.0), (25.0, 42.0, 48.0)], g);
        wing(s, &[(4.0, -18.0, 11.0), (28.0, -16.0, 9.0), (58.0, -7.0, 5.0), (63.0, -3.0, 2.0)], g);
        draw_rectangle(24.0 * s - 1.3, 35.0, 2.6, 21.0, hex(0x8d999e));
        body(24.0 * s, &[(-40.0, 1.0), (-36.0, 4.6), (-22.0, 6.4), (2.0, 5.0), (18.0, 1.6)], g);
        body(24.0 * s, &[(-41.0, 0.6), (-36.5, 4.4), (-32.0, 5.4)], hex(0xe3b02c));
        draw_line(2.4 * s, -40.0, 2.4 * s, -47.0, 1.1, hex(0x1d1f20));
    });
    mottle(13, 32, 54.0, -10.0, 6.0, Color::new(0.14, 0.17, 0.2, 0.5));
    body(0.0, &[(-43.0, 1.5), (-39.0, 5.0), (-20.0, 6.8), (6.0, 5.8), (30.0, 3.4), (50.0, 1.8)], g);
    canopy(-24.0, 6.0, 4.4);
    draw_line(0.0, 6.0, 0.0, 16.0, 1.2, hex(0x1d1f20));
    both(|s| cross(vec2(44.0 * s, -1.5), 5.4));
}

fn draw_bomb() {
    let c = hex(0x4f5b3c);
    both(|s| draw_triangle(vec2(0.0, 5.0), vec2(5.4 * s, 10.0), vec2(5.4 * s, 16.0), hex(0x343c29)));
    draw_rectangle(-5.4, 11.0, 10.8, 5.0, hex(0x3b442e));
    body(0.0, &[(-15.0, 0.8), (-12.0, 3.4), (-6.0, 4.9), (2.0, 4.7), (10.0, 2.0), (14.0, 1.0)], c);
    body(0.0, &[(-8.0, 4.4), (-6.0, 4.9)], hex(0xe3b02c));
}

impl Aircraft {
    pub fn new(font: &Font) -> Self {
        Aircraft {
            bomber: bake(250.0, 210.0, 5.0, || draw_bomber(font)),
            bomber_hurt: [bake(250.0, 210.0, 4.0, || draw_damage(0)), bake(250.0, 210.0, 4.0, || draw_damage(1))],
            escort: bake(90.0, 90.0, 6.0, draw_escort),
            falke: bake(90.0, 90.0, 6.0, || draw_falke(hex(0x5b676c), hex(0xe3b02c))),
            ace: bake(90.0, 90.0, 6.0, || {
                draw_falke(hex(0x34383d), hex(0xd8281c));
                body(0.0, &[(20.0, 2.9), (34.0, 1.4)], hex(0xd8281c));
            }),
            dorn: bake(90.0, 90.0, 6.0, draw_dorn),
            zwilling: bake(136.0, 120.0, 6.0, draw_zwilling),
            bomb: bake(16.0, 36.0, 8.0, draw_bomb),
        }
    }

    /// The bomber always points up the screen. `bank` (-1..1) tips the wings
    /// in a turn; the world does the turning.
    pub fn draw_bomber(&self, p: Vec2, scale: f32, bank: f32, hurt: usize, t: f32, front_aim: f32, gun_aim: f32) {
        let squash = 1.0 - 0.1 * bank.abs();
        xf2(p, 0.0, vec2(scale * squash, scale), || {
            // Guns: twin nose barrels, and the tail pair which swings.
            for x in [-2.2, 2.2] {
                xf(vec2(0.0, -84.0), front_aim, 1.0, || draw_line(x, -3.0, x, -15.0, 1.3, hex(0x1d2022)));
                xf(vec2(0.0, 92.0), gun_aim, 1.0, || draw_line(x, 2.0, x, 15.0, 1.4, hex(0x1d2022)));
            }
            self.bomber.draw(Vec2::ZERO, 0.0, 1.0, WHITE);
            if hurt > 0 {
                self.bomber_hurt[0].draw(Vec2::ZERO, 0.0, 1.0, WHITE);
            }
            if hurt > 1 {
                self.bomber_hurt[1].draw(Vec2::ZERO, 0.0, 1.0, WHITE);
            }
            // The low wing falls into shade.
            if bank.abs() > 0.02 {
                let s = bank.signum();
                let pts: Vec<Vec2> = BOMBER_WING.iter().map(|w| vec2(w.0 * s, w.1)).chain(BOMBER_WING.iter().rev().map(|w| vec2(w.0 * s, w.2))).collect();
                fill_convex(&pts, Color::new(0.05, 0.08, 0.14, 0.3 * bank.abs()));
            }
            for (i, (x, y)) in [(-71.0, -51.5), (-37.0, -57.5), (37.0, -57.5), (71.0, -51.5)].iter().enumerate() {
                let stopped = hurt > 1 && i == 2;
                prop(vec2(*x, *y), 19.0, if stopped { 0.6 } else { t * 31.0 + i as f32 }, !stopped);
            }
        });
    }

    pub fn draw_fighter(&self, s: &Spr, p: Vec2, angle: f32, scale: f32, t: f32) {
        s.draw(p, angle, scale, WHITE);
        xf(p, angle, scale, || {
            if s.w > 100.0 {
                prop(vec2(-24.0, -41.0), 12.0, t * 37.0, true);
                prop(vec2(24.0, -41.0), 12.0, t * 37.0 + 1.0, true);
            } else {
                prop(vec2(0.0, -36.5), 12.5, t * 37.0, true);
            }
        });
    }
}

/// Seen from above a propeller is edge-on: a thin blurred bar with a spinner.
fn prop(c: Vec2, r: f32, a: f32, spinning: bool) {
    if spinning {
        draw_ellipse(c.x, c.y, r, 2.6, 0.0, Color::new(0.85, 0.88, 0.9, 0.20));
        draw_ellipse(c.x, c.y, r, 1.2, 0.0, Color::new(0.12, 0.13, 0.14, 0.30));
    }
    for k in 0..3 {
        let l = (a + k as f32 * 2.0944).sin() * r;
        draw_line(c.x, c.y, c.x + l, c.y, 1.7, Color::new(0.1, 0.1, 0.11, if spinning { 0.5 } else { 1.0 }));
    }
    draw_circle(c.x, c.y, 2.3, hex(0x3a3e41));
}
