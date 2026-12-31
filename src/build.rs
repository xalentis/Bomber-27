//! Buildings and target set pieces, drawn into ground tiles. Coordinates are
//! local to the piece; roofs and shadows always follow the one world sun.

use crate::fx::crater;
use crate::rng::Rng;
use crate::util::*;
use macroquad::prelude::*;

/// A pitched roof with its ridge along the long side.
pub fn gable(x: f32, y: f32, w: f32, h: f32, tall: f32, col: Color) {
    cast(&rect_pts(x, y, w, h), tall);
    let along_x = w >= h;
    let (a, b, na) = if along_x {
        (rect_pts(x, y, w, h / 2.0), rect_pts(x, y + h / 2.0, w, h / 2.0), vec2(0.0, -1.0))
    } else {
        (rect_pts(x, y, w / 2.0, h), rect_pts(x + w / 2.0, y, w / 2.0, h), vec2(-1.0, 0.0))
    };
    quad(a, shade(col, lit(na)));
    quad(b, shade(col, lit(-na)));
    let dark = Color::new(0.0, 0.0, 0.0, 0.12);
    if along_x {
        for i in 1..(h / 3.0) as i32 {
            draw_line(x, y + i as f32 * 3.0, x + w, y + i as f32 * 3.0, 0.5, dark);
        }
        draw_line(x, y + h / 2.0, x + w, y + h / 2.0, 1.0, shade(col, 1.35));
    } else {
        for i in 1..(w / 3.0) as i32 {
            draw_line(x + i as f32 * 3.0, y, x + i as f32 * 3.0, y + h, 0.5, dark);
        }
        draw_line(x + w / 2.0, y, x + w / 2.0, y + h, 1.0, shade(col, 1.35));
    }
}

/// Four-sided roof, for towers and grand houses.
pub fn hip(x: f32, y: f32, w: f32, h: f32, tall: f32, col: Color) {
    let p = rect_pts(x, y, w, h);
    cast(&p, tall);
    let m = w.min(h) / 2.0;
    let (a, b) = if w >= h { (vec2(x + m, y + m), vec2(x + w - m, y + m)) } else { (vec2(x + m, y + m), vec2(x + m, y + h - m)) };
    let f = |n: Vec2| shade(col, lit(n));
    if w >= h {
        quad([p[0], p[1], b, a], f(vec2(0.0, -1.0)));
        quad([a, b, p[2], p[3]], f(vec2(0.0, 1.0)));
        draw_triangle(p[1], p[2], b, f(vec2(1.0, 0.0)));
        draw_triangle(p[0], a, p[3], f(vec2(-1.0, 0.0)));
    } else {
        draw_triangle(p[0], p[1], a, f(vec2(0.0, -1.0)));
        draw_triangle(p[3], b, p[2], f(vec2(0.0, 1.0)));
        quad([p[1], p[2], b, a], f(vec2(1.0, 0.0)));
        quad([p[0], a, b, p[3]], f(vec2(-1.0, 0.0)));
    }
    draw_line(a.x, a.y, b.x, b.y, 0.9, shade(col, 1.35));
}

pub fn flat(x: f32, y: f32, w: f32, h: f32, tall: f32, col: Color) {
    cast(&rect_pts(x, y, w, h), tall);
    draw_rectangle(x, y, w, h, shade(col, 1.18));
    draw_rectangle(x + 1.5, y + 1.5, w - 3.0, h - 3.0, col);
}

/// Bombed out: broken walls round a floor of rubble.
pub fn ruin(x: f32, y: f32, w: f32, h: f32, col: Color, seed: u64) {
    let mut r = Rng::new(seed);
    soft_ellipse(x + w / 2.0, y + h / 2.0, w * 0.8, h * 0.8, Color::new(0.06, 0.05, 0.05, 0.6), 6);
    draw_rectangle(x, y, w, h, hex(0x37322d));
    for _ in 0..(w * h / 26.0) as i32 {
        let c = *r.pick(&[hex(0x6b6058), hex(0x4b443e), hex(0x857668), hex(0x241f1c), shade(col, 0.8)]);
        draw_poly(r.range(x, x + w), r.range(y, y + h), 4, r.range(1.0, 3.2), r.range(0.0, 90.0), c);
    }
    for _ in 0..(w.max(h) / 9.0) as i32 {
        let p = vec2(r.range(x, x + w), r.range(y, y + h));
        let q = p + Vec2::from_angle(r.range(0.0, 3.14)) * r.range(5.0, 12.0);
        draw_line(p.x, p.y, q.x, q.y, 1.4, hex(0x1a1613));
    }
    let wall = hex(0xa39483);
    let mut t = 0.0;
    while t < 1.0 {
        let d = r.range(0.06, 0.16);
        if r.chance(0.66) {
            let e = (t + d).min(1.0);
            draw_line(x + w * t, y, x + w * e, y, 2.0, wall);
            draw_line(x, y + h * (1.0 - t), x, y + h * (1.0 - e), 2.0, wall);
        }
        if r.chance(0.5) {
            let e = (t + d).min(1.0);
            draw_line(x + w * t, y + h, x + w * e, y + h, 2.0, wall);
            draw_line(x + w, y + h * t, x + w, y + h * e, 2.0, wall);
        }
        t += d;
    }
}

pub const TILES: [u32; 5] = [0xa8583c, 0xb4664a, 0x96503a, 0xa06a50, 0x8a4a3a];
pub const SLATES: [u32; 4] = [0x5f6a74, 0x6d7278, 0x565d68, 0x7a7670];

pub fn chimney_pot(x: f32, y: f32) {
    cast(&rect_pts(x, y, 2.6, 2.6), 3.0);
    draw_rectangle(x, y, 2.6, 2.6, hex(0xc9b7a0));
}

pub fn house(r: &mut Rng, x: f32, y: f32, w: f32, h: f32) {
    let c = hex(*r.pick(&TILES));
    if r.chance(0.3) {
        let s = if r.chance(0.5) { -1.0 } else { 1.0 };
        gable(x + w * 0.3 + s * w * 0.15, y + h * 0.4, w * 0.4, h * 0.85, 6.0, shade(c, 0.95));
    }
    gable(x, y, w, h, 8.0, c);
    chimney_pot(x + w * r.range(0.2, 0.75), y + h * 0.42);
}

pub fn church(x: f32, y: f32, k: f32) {
    let c = hex(0x68737a);
    gable(x, y, 62.0 * k, 24.0 * k, 16.0 * k, c);
    gable(x + 34.0 * k, y - 10.0 * k, 16.0 * k, 44.0 * k, 15.0 * k, c);
    hip(x - 16.0 * k, y + 2.0 * k, 20.0 * k, 20.0 * k, 40.0 * k, hex(0x5c8073));
    draw_circle(x - 6.0 * k, y + 12.0 * k, 1.5 * k, hex(0xe8c34e));
}

fn chimney(x: f32, y: f32, r: f32, tall: f32) {
    let o = sun_local() * tall;
    let p = circle_pts(vec2(x, y), r, 14);
    let tip = circle_pts(vec2(x, y) + o, r * 0.7, 14);
    fill_convex(&hull(&[p, tip].concat()), Color::new(0.05, 0.07, 0.12, 0.36));
    draw_circle(x, y, r, hex(0x9a5a44));
    draw_circle(x, y, r * 0.78, hex(0xc98a6a));
    draw_circle(x, y, r * 0.55, hex(0x1d1816));
}

pub fn tank(x: f32, y: f32, r: f32, wreck: bool) {
    if wreck {
        crater(vec2(x, y), r * 0.8, (x * 7.0) as i64 as u64);
        draw_circle_lines(x, y, r, 2.0, hex(0x4b4643));
        return;
    }
    cast(&circle_pts(vec2(x, y), r, 24), 13.0);
    draw_circle(x, y, r, hex(0xa9aca6));
    draw_circle(x, y, r - 1.6, hex(0xd2d3cb));
    draw_circle(x - 1.0, y - 1.0, r * 0.4, hex(0xe4e4dc));
    for i in 0..8 {
        let v = Vec2::from_angle(i as f32 * 0.785) * r;
        draw_line(x, y, x + v.x, y + v.y, 0.5, Color::new(0.0, 0.0, 0.0, 0.18));
    }
}

fn sawtooth(x: f32, y: f32, w: f32, h: f32) {
    cast(&rect_pts(x, y, w, h), 15.0);
    let n = (w / 15.0) as i32;
    let s = w / n as f32;
    for i in 0..n {
        let a = x + i as f32 * s;
        draw_rectangle(a, y, s * 0.68, h, shade(hex(0x7a6a62), lit(vec2(-1.0, 0.0))));
        draw_rectangle(a + s * 0.68, y, s * 0.32, h, hex(0x8fb0ba));
        for j in 0..(h / 8.0) as i32 {
            draw_line(a + s * 0.68, y + j as f32 * 8.0, a + s, y + j as f32 * 8.0, 0.6, hex(0x3d4a50));
        }
        draw_line(a + s * 0.68, y, a + s * 0.68, y + h, 1.0, hex(0xb5a79c));
    }
    draw_rectangle_lines(x, y, w, h, 2.0, hex(0x4f443f));
}

/// `state`: 0 intact, 1 damaged, 2 destroyed.
pub fn factory(state: u8) {
    draw_rectangle(-190.0, -135.0, 380.0, 270.0, hex(0x857f74));
    draw_rectangle(-184.0, -129.0, 368.0, 258.0, hex(0x968f82));
    for (x, y, w, h) in [(-30.0, -129.0, 16.0, 258.0), (-184.0, 34.0, 368.0, 16.0)] {
        draw_rectangle(x, y, w, h, hex(0x6d6a64));
    }
    let gone = |at: u8| state >= at;
    let bld = |x: f32, y: f32, w: f32, h: f32, at: u8, f: &dyn Fn()| {
        if gone(at) { ruin(x, y, w, h, hex(0x8a5a48), (x * 3.0 + y) as i64 as u64) } else { f() }
    };
    bld(-172.0, -116.0, 130.0, 62.0, 2, &|| sawtooth(-172.0, -116.0, 130.0, 62.0));
    bld(-172.0, -40.0, 130.0, 62.0, 1, &|| sawtooth(-172.0, -40.0, 130.0, 62.0));
    bld(0.0, -112.0, 74.0, 44.0, 2, &|| gable(0.0, -112.0, 74.0, 44.0, 20.0, hex(0x6f5a50)));
    bld(92.0, -112.0, 80.0, 28.0, 2, &|| gable(92.0, -112.0, 80.0, 28.0, 12.0, hex(0x96503a)));
    bld(0.0, -52.0, 50.0, 72.0, 2, &|| {
        flat(0.0, -52.0, 50.0, 72.0, 26.0, hex(0x8f8a80));
        for i in 0..3 {
            flat(8.0, -44.0 + i as f32 * 21.0, 34.0, 13.0, 4.0, hex(0x6d7278));
        }
    });
    bld(-172.0, 64.0, 126.0, 34.0, 2, &|| gable(-172.0, 64.0, 126.0, 34.0, 13.0, hex(0x7c4a3a)));
    bld(0.0, 64.0, 60.0, 50.0, 1, &|| flat(0.0, 64.0, 60.0, 50.0, 12.0, hex(0x9c968a)));
    for (i, (x, y)) in [(70.0, -40.0), (70.0, -14.0), (70.0, 12.0)].iter().enumerate() {
        if gone(2) || (state == 1 && i == 1) {
            ruin(x - 7.0, y - 7.0, 14.0, 34.0, hex(0x9a5a44), i as u64 + 4);
        } else {
            chimney(*x, *y, 8.0, 62.0);
        }
    }
    for (i, (x, y)) in [(114.0, -44.0), (154.0, -44.0), (114.0, -4.0), (154.0, -4.0)].iter().enumerate() {
        tank(*x, *y, 16.0, gone(2) || (state == 1 && i == 2));
    }
    // Pipework, coal and stacked castings.
    draw_line(50.0, -20.0, 98.0, -20.0, 2.4, hex(0xb9b3a4));
    let mut r = Rng::new(3);
    for _ in 0..90 {
        draw_circle(128.0 + r.gauss() * 34.0, 90.0 + r.gauss() * 20.0, r.range(2.0, 5.0), *r.pick(&[hex(0x26262a), hex(0x34343a), hex(0x1b1b1f)]));
    }
    for i in 0..state as i32 * 7 {
        crater(vec2(r.range(-170.0, 170.0), r.range(-115.0, 115.0)), r.range(7.0, 14.0), i as u64 + 40);
    }
}

pub fn wagon(kind: usize, wreck: bool) {
    let c = hex([0x7c4634, 0x4d5a4a, 0x5d5a58, 0x8a6a42][kind % 4]);
    if wreck {
        ruin(-24.0, -7.5, 48.0, 15.0, c, kind as u64 + 9);
        return;
    }
    cast(&rect_pts(-24.0, -7.5, 48.0, 15.0), 8.0);
    draw_rectangle(-26.0, -2.0, 52.0, 4.0, hex(0x1f1f21));
    match kind % 4 {
        0 | 1 => gable(-24.0, -7.5, 48.0, 15.0, 0.0, c),
        2 => {
            // Open wagon of coal.
            draw_rectangle(-24.0, -7.5, 48.0, 15.0, c);
            draw_rectangle(-22.0, -5.5, 44.0, 11.0, hex(0x1b1b1f));
            let mut r = Rng::new(5);
            for _ in 0..40 {
                draw_circle(r.range(-20.0, 20.0), r.range(-4.5, 4.5), r.range(1.0, 2.2), hex(*r.pick(&[0x2c2c31, 0x3b3b42, 0x131316])));
            }
        }
        _ => {
            // Tank wagon.
            xf(Vec2::ZERO, 1.5708, 1.0, || body(0.0, &[(-24.0, 5.0), (-22.0, 7.0), (22.0, 7.0), (24.0, 5.0)], hex(0x9aa0a0)));
            draw_circle(0.0, 0.0, 3.2, hex(0x5d6464));
        }
    }
}

/// Steam locomotive with tender, facing +x.
pub fn loco() {
    cast(&rect_pts(-52.0, -8.0, 88.0, 16.0), 9.0);
    draw_rectangle(-52.0, -7.5, 30.0, 15.0, hex(0x2a2d30));
    draw_rectangle(-50.0, -5.5, 24.0, 11.0, hex(0x141417));
    draw_rectangle(-20.0, -8.5, 56.0, 17.0, hex(0x202326));
    xf(Vec2::ZERO, 1.5708, 1.0, || body(0.0, &[(-37.0, 4.0), (-35.0, 6.0), (6.0, 6.4)], hex(0x3c4247)));
    gable(-20.0, -8.5, 16.0, 17.0, 0.0, hex(0x31363a));
    draw_rectangle(36.0, -8.0, 3.0, 16.0, hex(0xa83022));
    draw_circle(28.0, 0.0, 3.6, hex(0x0e0e10));
    draw_circle_lines(28.0, 0.0, 3.6, 1.0, hex(0x6d7378));
    draw_circle(15.0, 0.0, 2.8, hex(0xb08a3c));
    draw_circle(5.0, 0.0, 2.4, hex(0x555c61));
}

pub fn track(a: Vec2, b: Vec2) {
    let d = (b - a).normalize();
    let q = d.perp();
    let n = ((b - a).length() / 6.0) as i32;
    for i in 0..n {
        let p = a + d * (i as f32 * 6.0);
        draw_line(p.x - q.x * 7.5, p.y - q.y * 7.5, p.x + q.x * 7.5, p.y + q.y * 7.5, 2.4, hex(0x54463a));
    }
    for s in [-4.5, 4.5] {
        draw_line(a.x + q.x * s, a.y + q.y * s, b.x + q.x * s, b.y + q.y * s, 1.4, hex(0xb9bcbd));
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    Wagon(usize),
    /// Pitched roof: height and colour.
    Roof(f32, u32),
    /// Rows of north-facing glass, as on an assembly hall.
    Saw,
    Flat(f32, u32),
    Chimney,
    Tank,
}

/// Something in the target worth bombing.
pub struct Item {
    pub pos: Vec2,
    pub half: Vec2,
    pub value: f32,
    pub look: Look,
    /// Bombs it takes.
    pub tough: usize,
}

/// What stands in the yard. Drawing and damage both work from this list.
pub fn yard_items() -> Vec<Item> {
    let mut v = vec![];
    for (x, y, w, h, tall, c) in [(-200.0, -138.0, 150.0, 40.0, 16.0, 0x6d5a50), (-24.0, -132.0, 70.0, 30.0, 12.0, 0xa8583c), (70.0, -138.0, 130.0, 40.0, 16.0, 0x5f6a74), (-190.0, 100.0, 110.0, 34.0, 13.0, 0x96503a), (-50.0, 104.0, 24.0, 16.0, 16.0, 0x4f6a5c)] {
        let half = vec2(w, h) / 2.0;
        v.push(Item { pos: vec2(x, y) + half, half, value: if w > 60.0 { 2.0 } else { 1.0 }, look: Look::Roof(tall, c), tough: 1 });
    }
    let mut r = Rng::new(17);
    for (row, y) in [-66.0, -44.0, -22.0, 22.0, 44.0, 66.0].iter().enumerate() {
        let mut x = -150.0 + r.range(0.0, 60.0);
        let kind = r.range_i(0, 3) as usize;
        while x < 170.0 {
            if r.chance(0.86) {
                v.push(Item { pos: vec2(x, *y), half: vec2(24.0, 7.5), value: 1.0, look: Look::Wagon(kind + (row + x as i32 as usize) % 2 * 2), tough: 1 });
            }
            x += 55.0;
        }
    }
    v
}

/// Do bombs at `hits` (coordinates within the target) wreck this item?
pub fn wrecked(i: &Item, hits: &[Vec2]) -> bool {
    ruined(i, hits) >= 1.0
}

/// How far gone it is, 0..1.
pub fn ruined(i: &Item, hits: &[Vec2]) -> f32 {
    // Wagons and tanks set each other off.
    let reach = if matches!(i.look, Look::Wagon(_) | Look::Tank) { 66.0 } else if i.tough > 1 { HALL } else { 34.0 };
    hits.iter().filter(|h| ((**h - i.pos).abs() - i.half).max(Vec2::ZERO).length() < reach).count().min(i.tough) as f32 / i.tough as f32
}

/// How near a bomb must fall to hurt a big hall.
const HALL: f32 = 48.0;

/// The Krellheim engine works.
pub fn works_items() -> Vec<Item> {
    let mut v = vec![];
    let mut put = |x: f32, y: f32, w: f32, h: f32, value: f32, look, tough| {
        let half = vec2(w, h) / 2.0;
        v.push(Item { pos: vec2(x, y) + half, half, value, look, tough });
    };
    // Two great assembly halls, close enough for one bomb to hurt both.
    put(-372.0, -222.0, 224.0, 104.0, 4.0, Look::Saw, 2);
    put(-372.0, -86.0, 224.0, 104.0, 4.0, Look::Saw, 2);
    // Foundry, power house and its stacks, rolling mill, stores, offices.
    put(-104.0, -222.0, 150.0, 82.0, 3.0, Look::Roof(22.0, 0x6f5a50), 1);
    put(-84.0, -72.0, 112.0, 92.0, 4.0, Look::Flat(26.0, 0x8f8a80), 2);
    for y in [-66.0, -36.0, -6.0] {
        put(48.0, y, 20.0, 20.0, 0.5, Look::Chimney, 1);
    }
    put(-104.0, 86.0, 170.0, 74.0, 3.0, Look::Roof(18.0, 0x7c4a3a), 1);
    put(-372.0, 82.0, 214.0, 62.0, 2.0, Look::Roof(14.0, 0x5f6a74), 1);
    put(118.0, 92.0, 104.0, 60.0, 1.0, Look::Roof(16.0, 0x96503a), 1);
    // Engine test cells.
    for i in 0..4 {
        put(92.0 + i as f32 * 72.0, -218.0, 52.0, 58.0, 1.0, Look::Flat(12.0, 0x9c968a), 1);
    }
    for (x, y) in [(150.0, -100.0), (200.0, -100.0), (250.0, -100.0), (150.0, -50.0), (200.0, -50.0), (250.0, -50.0)] {
        put(x, y, 40.0, 40.0, 1.0, Look::Tank, 1);
    }
    for i in 0..6 {
        put(-190.0 + i as f32 * 58.0, 217.5, 48.0, 15.0, 0.5, Look::Wagon([1, 0, 2, 2, 1, 0][i]), 1);
    }
    v
}

pub fn works(hits: &[Vec2]) {
    draw_rectangle(-404.0, -248.0, 808.0, 500.0, hex(0x857f74));
    draw_rectangle(-398.0, -242.0, 796.0, 488.0, hex(0x968f82));
    let mut r = Rng::new(71);
    for _ in 0..70 {
        soft_ellipse(r.range(-380.0, 380.0), r.range(-225.0, 235.0), r.range(12.0, 46.0), r.range(9.0, 26.0), Color::new(0.12, 0.10, 0.09, 0.14), 4);
    }
    // Works roads, with worn kerbs.
    for (x, y, w, h) in [(-134.0, -242.0, 20.0, 488.0), (72.0, -242.0, 14.0, 440.0), (-398.0, 34.0, 796.0, 24.0), (-398.0, 172.0, 796.0, 20.0)] {
        draw_rectangle(x, y, w, h, hex(0x6d6a64));
    }
    track(vec2(-404.0, 225.0), vec2(404.0, 225.0));
    // Coal heap, and castings stacked in rows.
    for _ in 0..240 {
        draw_circle(320.0 + r.gauss() * 26.0, 118.0 + r.gauss() * 17.0, r.range(2.0, 5.5), *r.pick(&[hex(0x26262a), hex(0x34343a), hex(0x1b1b1f)]));
    }
    for i in 0..24 {
        flat(312.0 + (i % 6) as f32 * 13.0, -96.0 + (i / 6) as f32 * 20.0, 9.0, 13.0, 3.0, hex([0x7a7f83, 0x8a6a42, 0x5d6468][i % 3]));
    }
    // Pipework from the power house to the tanks.
    for y in [-28.0, -22.0] {
        draw_line(28.0, y, 150.0, y, 2.4, hex(0xb9b3a4));
    }
    for (i, h) in hits.iter().enumerate() {
        crater(*h, 19.0, 160 + i as u64);
    }
    for (n, i) in works_items().iter().enumerate() {
        let (p, s) = (i.pos - i.half, i.half * 2.0);
        if wrecked(i, hits) {
            match i.look {
                Look::Wagon(k) => xf(i.pos, hash2(n as i64, 1, 1) - 0.5, 1.0, || wagon(k, true)),
                Look::Tank => tank(i.pos.x, i.pos.y, 20.0, true),
                Look::Chimney => {
                    // Down in a line of brick.
                    ruin(p.x, p.y, 20.0, 20.0, hex(0x9a5a44), n as u64);
                    ruin(p.x + 18.0, p.y + 6.0, 62.0, 9.0, hex(0x9a5a44), n as u64 + 50);
                }
                Look::Roof(_, c) | Look::Flat(_, c) => ruin(p.x, p.y, s.x, s.y, hex(c), n as u64),
                Look::Saw => ruin(p.x, p.y, s.x, s.y, hex(0x8a5a48), n as u64),
            }
            continue;
        }
        match i.look {
            Look::Wagon(k) => xf(i.pos, 0.0, 1.0, || wagon(k, false)),
            Look::Tank => tank(i.pos.x, i.pos.y, 20.0, false),
            Look::Chimney => chimney(i.pos.x, i.pos.y, 10.0, 80.0),
            Look::Roof(tall, c) => gable(p.x, p.y, s.x, s.y, tall, hex(c)),
            Look::Saw => sawtooth(p.x, p.y, s.x, s.y),
            Look::Flat(tall, c) => {
                flat(p.x, p.y, s.x, s.y, tall, hex(c));
                for k in 0..(s.x / 30.0) as i32 {
                    flat(p.x + 8.0 + k as f32 * 30.0, p.y + 9.0, 17.0, s.y - 18.0, 4.0, hex(0x6d7278));
                }
            }
        }
        // Holed, but still working.
        for h in hits.iter().filter(|h| ((**h - i.pos).abs() - i.half).max(Vec2::ZERO).length() < HALL) {
            let q = h.clamp(p + 24.0, p + s - 24.0);
            ruin(q.x - 22.0, q.y - 20.0, 44.0, 40.0, hex(0x5a4a40), n as u64 + 90);
        }
    }
}

/// Trailer with a drum of smoke mixture.
pub fn smoker(wreck: bool) {
    if wreck {
        soft_ellipse(0.0, 0.0, 26.0, 20.0, Color::new(0.05, 0.04, 0.04, 0.7), 5);
        ruin(-12.0, -9.0, 24.0, 18.0, hex(0x5f6b4a), 21);
        return;
    }
    draw_circle(0.0, 0.0, 25.0, hex(0x8b7d5c));
    cast(&rect_pts(-17.0, -10.0, 34.0, 20.0), 8.0);
    draw_rectangle(-17.0, -10.0, 34.0, 20.0, hex(0x3f4638));
    for y in [-5.0, 5.0] {
        xf(vec2(0.0, y), 1.5708, 1.0, || body(0.0, &[(-15.0, 3.0), (-13.0, 4.4), (13.0, 4.4), (15.0, 3.0)], hex(0xc8c4b4)));
    }
    draw_rectangle(-3.0, -10.0, 6.0, 20.0, hex(0xd8402c));
}

/// River barge under way along +x, loaded with coal.
pub fn barge(wreck: bool) {
    let shape = [vec2(-38.0, -9.0), vec2(26.0, -10.0), vec2(40.0, 0.0), vec2(26.0, 10.0), vec2(-38.0, 9.0)];
    if wreck {
        fill_convex(&shape, Color::new(0.06, 0.07, 0.08, 0.75));
        soft_ellipse(0.0, 0.0, 52.0, 22.0, Color::new(0.10, 0.08, 0.12, 0.6), 5);
        ruin(-22.0, -6.0, 34.0, 12.0, hex(0x5a3a30), 33);
        return;
    }
    for s in [-1.0, 1.0] {
        draw_line(36.0, 4.0 * s, -66.0, 19.0 * s, 2.0, Color::new(0.9, 0.96, 1.0, 0.35));
    }
    cast(&shape, 5.0);
    fill_convex(&shape, hex(0x5a3a30));
    draw_rectangle(-14.0, -7.0, 38.0, 14.0, hex(0x1b1b1f));
    let mut r = Rng::new(6);
    for _ in 0..30 {
        draw_circle(r.range(-11.0, 21.0), r.range(-5.0, 5.0), r.range(1.2, 2.6), hex(*r.pick(&[0x2c2c31, 0x3b3b42, 0x131316])));
    }
    gable(-34.0, -6.5, 16.0, 13.0, 6.0, hex(0xb9ae94));
}

/// Goods yard, tracks along x, with the main line through y = 0. `state` is
/// for the design sheet; the game passes 0 and the places bombs landed.
pub fn rail_yard(state: u8, hits: &[Vec2]) {
    let g = hex(0x8b8175);
    fill_convex(&[vec2(-330.0, -12.0), vec2(-230.0, -84.0), vec2(230.0, -84.0), vec2(330.0, -12.0), vec2(330.0, 12.0), vec2(230.0, 86.0), vec2(-230.0, 86.0), vec2(-330.0, 12.0)], g);
    let mut r = Rng::new(18);
    for _ in 0..420 {
        let p = vec2(r.range(-240.0, 240.0), r.range(-82.0, 84.0));
        draw_circle(p.x, p.y, r.range(0.8, 2.0), shade(g, r.range(0.78, 1.16)));
    }
    for y in [-66.0, -44.0, -22.0, 0.0, 22.0, 44.0, 66.0f32] {
        let l = 330.0 - y.abs() * 1.35;
        track(vec2(-l + 20.0, y), vec2(l - 20.0, y));
        if y != 0.0 {
            for s in [-1.0, 1.0] {
                track(vec2(s * 330.0, 0.0), vec2(s * (l - 20.0), y));
            }
        }
    }
    // Turntable and water tower.
    cast(&circle_pts(vec2(110.0, 124.0), 32.0, 30), 1.0);
    draw_circle(110.0, 124.0, 32.0, hex(0x5a554e));
    draw_circle(110.0, 124.0, 28.0, hex(0x6f685e));
    xf(vec2(110.0, 124.0), 0.5, 1.0, || {
        draw_rectangle(-29.0, -8.0, 58.0, 16.0, hex(0x43474a));
        track(vec2(-29.0, 0.0), vec2(29.0, 0.0));
    });
    tank(30.0, 118.0, 12.0, state > 1 || hits.iter().any(|h| (*h - vec2(30.0, 118.0)).length() < 45.0));
    let mut craters: Vec<(Vec2, f32)> = hits.iter().map(|h| (*h, 19.0)).collect();
    for _ in 0..[0, 9, 26][state as usize] {
        craters.push((vec2(r.range(-230.0, 230.0), r.range(-80.0, 80.0)), r.range(8.0, 16.0)));
    }
    for (i, (p, size)) in craters.iter().enumerate() {
        crater(*p, *size, 60 + i as u64);
        // Rails bent up at the lip of the hole.
        let a = r.range(-0.7, 0.7);
        for s in [-1.0, 1.0] {
            let q = *p + vec2(s * (size + 1.0), 0.0);
            let e = q + Vec2::from_angle(a * s) * vec2(-s * 14.0, 14.0);
            draw_line(q.x, q.y, e.x, e.y, 1.6, hex(0xc9cccd));
        }
    }
    for (n, i) in yard_items().iter().enumerate() {
        let hit = wrecked(i, hits) || match state { 0 => false, 1 => r.chance(0.28), _ => r.chance(0.86) };
        let (p, h) = (i.pos, i.half);
        if let Look::Wagon(kind) = i.look {
            let tip = if hit { hash2(n as i64, 1, 1) - 0.5 } else { 0.0 };
            xf(vec2(p.x, p.y + tip * 9.0), tip, 1.0, || wagon(kind, hit));
        } else if let Look::Roof(tall, c) = i.look {
            if hit {
                ruin(p.x - h.x, p.y - h.y, h.x * 2.0, h.y * 2.0, hex(c), n as u64);
            } else {
                gable(p.x - h.x, p.y - h.y, h.x * 2.0, h.y * 2.0, tall, hex(c));
            }
        }
    }
}

/// The Eisental dam is drawn this much bigger than the design sheet's.
pub const DAM: f32 = 1.7;

/// How near the dam is to giving way, 1 being broken. Bombs must hit the
/// wall. The middle is weakest; the ends, or the water close behind, count
/// half. Four in the middle do it.
pub fn breach(hits: &[Vec2]) -> f32 {
    hits.iter().map(|h| dam_hit(*h)).fold(0.0, |a, v| a + v) / 4.0
}

fn dam_hit(h: Vec2) -> f32 {
    let v = h / DAM - vec2(0.0, 330.0);
    let (a, r) = (v.x.atan2(-v.y).abs(), v.length());
    if a > 0.64 || !(254.0..376.0).contains(&r) {
        0.0
    } else if a < 0.2 && r < 352.0 {
        1.0
    } else {
        0.5
    }
}

/// The dam as the bombs have left it.
pub fn high_dam(hits: &[Vec2]) {
    let gone = breach(hits) >= 1.0;
    xf(Vec2::ZERO, 0.0, DAM, || dam(if gone { 2 } else { 0 }));
    let mut g = Rng::new(12);
    for (i, h) in hits.iter().enumerate().filter(|(_, h)| dam_hit(**h) > 0.0 && !(gone && h.x.abs() < 120.0)) {
        // Cracks run out from every hole.
        for k in 0..6 {
            let (mut p, mut a) = (*h, k as f32 * 1.05 + g.range(-0.3, 0.3));
            for n in 0..5 {
                let q = p + Vec2::from_angle(a) * g.range(8.0, 15.0);
                if dam_hit(q) > 0.0 {
                    draw_line(p.x, p.y, q.x, q.y, 3.0 - n as f32 * 0.5, hex(0x2b2a28));
                }
                p = q;
                a += g.gauss() * 0.4;
            }
        }
        crater(*h, 21.0, i as u64 + 240);
    }
}

/// Armed launch, facing +x. Its flak gun is drawn separately.
pub fn gunboat(wreck: bool) {
    let shape = [vec2(-36.0, -10.0), vec2(18.0, -11.0), vec2(42.0, 0.0), vec2(18.0, 11.0), vec2(-36.0, 10.0)];
    if wreck {
        fill_convex(&shape, Color::new(0.06, 0.07, 0.08, 0.75));
        soft_ellipse(0.0, 0.0, 54.0, 24.0, Color::new(0.10, 0.08, 0.12, 0.6), 5);
        ruin(-20.0, -7.0, 34.0, 14.0, hex(0x59636b), 35);
        return;
    }
    for s in [-1.0, 1.0] {
        draw_line(38.0, 4.0 * s, -84.0, 25.0 * s, 2.2, Color::new(0.9, 0.96, 1.0, 0.45));
    }
    cast(&shape, 6.0);
    fill_convex(&shape, hex(0x59636b));
    fill_convex(&shape.map(|p| p * vec2(0.88, 0.72)), hex(0x8a7a5c));
    flat(-31.0, -6.0, 16.0, 12.0, 8.0, hex(0x7f8a91));
    draw_circle(0.0, 0.0, 9.0, hex(0x3d444a));
    draw_circle_lines(0.0, 0.0, 9.0, 1.4, hex(0x8b959b));
}

/// Curved gravity dam. Water is held on the -y side; the river leaves at +y.
pub fn dam(state: u8) {
    let c = vec2(0.0, 330.0);
    let pt = |a: f32, rad: f32| c + vec2(a.sin(), -a.cos()) * rad;
    let span = 0.62f32;
    let n = 44;
    let arc = |r0: f32, r1: f32, a0: f32, a1: f32, col: Color| {
        for i in 0..n {
            let (p, q) = (lerp(a0, a1, i as f32 / n as f32), lerp(a0, a1, (i + 1) as f32 / n as f32));
            quad([pt(p, r0), pt(q, r0), pt(q, r1), pt(p, r1)], col);
        }
    };
    // Deep shade at the foot, the sloping face, then the roadway on top.
    arc(262.0, 238.0, -span * 0.8, span * 0.8, Color::new(0.05, 0.08, 0.12, 0.45));
    for i in 0..8 {
        let r = 324.0 - i as f32 * 8.0;
        arc(r, r - 8.0, -span, span, shade(hex(0xb5b0a2), 1.0 - i as f32 * 0.045));
    }
    for i in 0..30 {
        let a = lerp(-span, span, i as f32 / 29.0);
        let (p, q) = (pt(a, 324.0), pt(a, 262.0));
        draw_line(p.x, p.y, q.x, q.y, 1.0, Color::new(0.0, 0.0, 0.0, 0.16));
    }
    if state < 2 {
        // Spillway sluices.
        for i in -2..=2 {
            let a = i as f32 * 0.062;
            for k in 0..9 {
                let (p, q) = (pt(a + (k as f32 - 4.0) * 0.0045, 322.0), pt(a + (k as f32 - 4.0) * 0.0058, 246.0));
                draw_line(p.x, p.y, q.x, q.y, 1.2, alpha(WHITE, 0.32 + 0.09 * (k % 4) as f32));
            }
        }
        for i in 0..40 {
            let p = vec2(hash2(i, 1, 5) * 130.0 - 65.0, 88.0 + hash2(i, 2, 5) * 26.0);
            soft_ellipse(p.x, p.y, 13.0, 8.0, alpha(WHITE, 0.35), 3);
        }
    }
    arc(342.0, 322.0, -span, span, hex(0x8d887c));
    arc(340.0, 325.0, -span, span, hex(0xd0cbbc));
    arc(337.0, 328.0, -span, span, hex(0x77746c));
    for a in [-0.24, 0.24] {
        let p = pt(a, 332.0);
        xf(p, a, 1.0, || hip(-12.0, -12.0, 24.0, 24.0, 20.0, hex(0x5c8073)));
    }
    // Power house below the wall.
    if state < 2 {
        flat(96.0, 96.0, 74.0, 30.0, 16.0, hex(0x9c968a));
        gable(104.0, 100.0, 58.0, 20.0, 5.0, hex(0x5f6a74));
    } else {
        ruin(96.0, 96.0, 74.0, 30.0, hex(0x5f6a74), 8);
    }
    if state == 1 {
        for (a, r) in [(-0.13f32, 330.0f32), (0.09, 312.0), (0.4, 326.0)] {
            crater(pt(a, r), 13.0, (r + a * 100.0) as u64);
        }
        let mut g = Rng::new(4);
        for a in [-0.13f32, 0.09, 0.02] {
            let (mut p, mut rad) = (a, 322.0);
            while rad > 262.0 {
                let q = p + g.gauss() * 0.03;
                let (s, e) = (pt(p, rad), pt(q, rad - 9.0));
                draw_line(s.x, s.y, e.x, e.y, 2.2, hex(0x2b2a28));
                p = q;
                rad -= 9.0;
            }
        }
    }
    if state == 2 {
        // The breach, and the lake going through it.
        let mut g = Rng::new(9);
        let edge = |s: f32, g: &mut Rng| -> Vec<Vec2> { (0..9).map(|i| pt(s * (0.15 + g.range(-0.025, 0.035)), 352.0 - i as f32 * 14.0)).collect() };
        let (l, r) = (edge(-1.0, &mut g), edge(1.0, &mut g));
        for i in 0..8 {
            let k = i as f32 / 8.0;
            quad([l[i], r[i], r[i + 1], l[i + 1]], mix(hex(0x3d7893), hex(0xd4e6ea), k));
        }
        for i in 0..150 {
            let y = g.range(-20.0, 330.0);
            let w = 46.0 + (y.max(0.0)).sqrt() * 4.0;
            let x = g.gauss() * w;
            draw_line(x, y, x * 1.05, y + g.range(10.0, 30.0), g.range(1.0, 3.6), alpha(WHITE, g.range(0.25, 0.75)));
            if i % 3 == 0 {
                soft_ellipse(x, y + 60.0, 20.0, 12.0, alpha(WHITE, 0.3), 3);
            }
        }
        for v in [&l, &r] {
            for p in v {
                draw_poly(p.x, p.y, 5, g.range(4.0, 8.0), g.range(0.0, 90.0), hex(0x8d887c));
                draw_poly(p.x + 2.0, p.y + 3.0, 4, g.range(2.0, 5.0), g.range(0.0, 90.0), hex(0x5d5a53));
            }
        }
    }
}

/// Enemy airstrip: worn grass, a dirt runway, tents and a hut.
pub fn strip() {
    rrect(-145.0, -325.0, 290.0, 650.0, 40.0, hex(0x8d9a56));
    rrect(-34.0, -310.0, 68.0, 620.0, 8.0, hex(0xa58f66));
    rrect(-24.0, -305.0, 48.0, 610.0, 6.0, hex(0xb09a70));
    for i in 0..26 {
        let y = -290.0 + i as f32 * 23.0;
        soft_ellipse(hash2(i, 1, 2) * 40.0 - 20.0, y, 14.0, 20.0, Color::new(0.35, 0.26, 0.14, 0.16), 3);
    }
    for (x, y) in [(105.0, -270.0), (105.0, 0.0), (105.0, 260.0)] {
        gable(x - 15.0, y - 22.0, 30.0, 44.0, 9.0, hex(0x5f6b4a));
    }
    gable(-128.0, 270.0, 52.0, 24.0, 10.0, hex(0x6d5a50));
}

/// Concrete pad inside an earth bank.
pub fn depot() {
    rrect(-92.0, -72.0, 184.0, 144.0, 16.0, hex(0x7d7048));
    rrect(-84.0, -64.0, 168.0, 128.0, 12.0, hex(0x9a8d62));
    rrect(-76.0, -56.0, 152.0, 112.0, 8.0, hex(0x9c968a));
    for x in [-38.0, 0.0, 38.0] {
        draw_line(x, -56.0, x, 56.0, 0.8, Color::new(0.0, 0.0, 0.0, 0.2));
    }
}

/// Army lorry, facing +x.
pub fn truck(wreck: bool) {
    if wreck {
        soft_ellipse(0.0, 0.0, 26.0, 18.0, Color::new(0.05, 0.04, 0.04, 0.7), 5);
        ruin(-15.0, -7.0, 28.0, 14.0, hex(0x3a3a34), 77);
        return;
    }
    cast(&rect_pts(-17.0, -7.0, 34.0, 14.0), 7.0);
    draw_rectangle(-18.0, -6.0, 36.0, 12.0, hex(0x23251f));
    gable(-18.0, -7.5, 23.0, 15.0, 0.0, hex(0x6f7452));
    for x in [-12.0, -6.0, 0.0] {
        draw_line(x, -7.5, x, 7.5, 0.8, Color::new(0.0, 0.0, 0.0, 0.25));
    }
    draw_rectangle(6.0, -6.5, 7.0, 13.0, hex(0x4f563e));
    draw_rectangle(11.0, -5.5, 2.5, 11.0, hex(0x5d8296));
    draw_rectangle(13.5, -5.0, 5.5, 10.0, hex(0x59614a));
}

/// Barrage balloon, nose up the page.
pub fn balloon() {
    for s in [-1.0, 1.0] {
        fill_convex(&[vec2(6.0 * s, 16.0), vec2(20.0 * s, 28.0), vec2(20.0 * s, 38.0), vec2(5.0 * s, 32.0)], hex(0x8d979c));
    }
    body(0.0, &[(-36.0, 3.0), (-32.0, 9.0), (-20.0, 14.5), (-4.0, 16.0), (12.0, 13.0), (26.0, 7.0), (36.0, 2.0)], hex(0xb4bcc0));
    for y in [-22.0, -6.0, 10.0] {
        draw_line(-14.0, y, 14.0, y, 0.7, Color::new(0.0, 0.0, 0.0, 0.18));
    }
    draw_rectangle(-1.5, 14.0, 3.0, 24.0, hex(0xdadfe1));
}

pub fn sandbags(rad: f32) {
    cast(&circle_pts(Vec2::ZERO, rad + 3.0, 20), 4.0);
    draw_circle(0.0, 0.0, rad + 3.0, hex(0x8d7c58));
    draw_circle(0.0, 0.0, rad - 3.0, hex(0x6b5c42));
    for ring in 0..2 {
        for i in 0..20 {
            let a = (i as f32 + ring as f32 * 0.5) / 20.0 * 6.2832;
            let p = Vec2::from_angle(a) * (rad - 1.5 + ring as f32 * 3.6);
            xf(p, a + 1.5708, 1.0, || {
                rrect(-3.4, -1.9, 6.8, 3.8, 1.6, hex(0x5f5238));
                rrect(-3.0, -1.7, 6.0, 3.0, 1.4, hex(0xb8a578));
            });
        }
    }
}

/// The gun on its cruciform mount; barrel points up at angle 0.
pub fn flak_gun() {
    for a in [0.785, 2.356] {
        let v = Vec2::from_angle(a) * 13.0;
        draw_line(-v.x, -v.y, v.x, v.y, 3.0, hex(0x3b4038));
    }
    cast(&rect_pts(-1.5, -30.0, 3.0, 30.0), 6.0);
    draw_circle(0.0, 0.0, 6.5, hex(0x4d5548));
    quad([vec2(-9.0, -3.0), vec2(9.0, -3.0), vec2(7.0, 1.0), vec2(-7.0, 1.0)], hex(0x68725f));
    body(0.0, &[(-33.0, 1.7), (-29.0, 1.8), (-28.9, 1.2), (-12.0, 1.5), (-11.9, 2.4), (6.0, 2.6)], hex(0x778069));
    draw_rectangle(-3.2, 5.0, 6.4, 5.0, hex(0x3b4038));
}

pub fn flak_wreck() {
    crater(Vec2::ZERO, 17.0, 31);
    xf(vec2(6.0, 4.0), 1.1, 1.0, || {
        draw_line(-12.0, 0.0, 10.0, 3.0, 3.0, hex(0x25282a));
        body(0.0, &[(-20.0, 1.4), (-6.0, 1.7), (4.0, 2.2)], hex(0x3a3d3a));
    });
}

/// Airfield: runway along y with the take-off end at the bottom.
pub fn airfield(font: &Font) {
    let con = hex(0xa9a598);
    rrect(-262.0, -664.0, 560.0, 1328.0, 90.0, hex(0x86a058));
    for i in 0..14 {
        draw_rectangle(-250.0 + i as f32 * 38.0, -580.0, 19.0, 1160.0, Color::new(1.0, 1.0, 0.8, 0.05));
    }
    // Perimeter track and taxiways.
    for (x, y, w, h) in [(96.0, -470.0, 24.0, 960.0), (-48.0, -470.0, 168.0, 24.0), (-48.0, 466.0, 168.0, 24.0), (40.0, 40.0, 80.0, 22.0)] {
        draw_rectangle(x, y, w, h, shade(con, 0.86));
    }
    draw_rectangle(-46.0, -640.0, 92.0, 1280.0, shade(con, 0.8));
    draw_rectangle(-42.0, -636.0, 84.0, 1272.0, con);
    for i in 0..32 {
        draw_line(-42.0, -636.0 + i as f32 * 40.0, 42.0, -636.0 + i as f32 * 40.0, 0.8, alpha(BLACK, 0.13));
    }
    draw_line(0.0, -636.0, 0.0, 636.0, 0.8, alpha(BLACK, 0.13));
    // Tyre marks, centre line, threshold bars, number.
    for i in 0..18 {
        let x = hash2(i, 3, 3) * 40.0 - 20.0;
        draw_rectangle(x, 300.0 + hash2(i, 4, 3) * 130.0, 3.0, 120.0, Color::new(0.1, 0.1, 0.1, 0.10));
    }
    for i in 0..22 {
        draw_rectangle(-1.6, -520.0 + i as f32 * 48.0, 3.2, 26.0, alpha(WHITE, 0.8));
    }
    for i in 0..6 {
        draw_rectangle(-36.0 + i as f32 * 13.0, 590.0, 7.0, 36.0, alpha(WHITE, 0.85));
        draw_rectangle(-36.0 + i as f32 * 13.0, -626.0, 7.0, 36.0, alpha(WHITE, 0.85));
    }
    draw_text_ex("27", -24.0, 580.0, TextParams { font: Some(font), font_size: 120, font_scale: 0.4, color: alpha(WHITE, 0.85), ..Default::default() });
    // Hangars with curved iron roofs.
    for y in [-330.0, -210.0] {
        cast(&rect_pts(150.0, y, 120.0, 92.0), 24.0);
        for i in 0..18 {
            let t = (i as f32 + 0.5) / 18.0 * 2.0 - 1.0;
            draw_rectangle(150.0, y + i as f32 * 92.0 / 18.0, 120.0, 5.3, shade(hex(0x6f7d63), lit(vec2(0.0, t * 1.4)) * 1.05));
        }
        for i in 1..8 {
            draw_line(150.0 + i as f32 * 15.0, y, 150.0 + i as f32 * 15.0, y + 92.0, 0.7, alpha(BLACK, 0.25));
        }
        draw_rectangle(120.0, y + 6.0, 30.0, 80.0, shade(con, 0.92));
    }
    // Control tower, huts.
    flat(152.0, -84.0, 44.0, 36.0, 26.0, hex(0xd8d4c6));
    flat(160.0, -78.0, 28.0, 24.0, 8.0, hex(0x5d8296));
    for i in 0..6 {
        let (x, y) = (150.0 + (i % 2) as f32 * 58.0, 90.0 + (i / 2) as f32 * 36.0);
        gable(x, y, 46.0, 18.0, 7.0, hex(0x7d8468));
    }
    // Dispersal pans.
    for y in [-400.0, -200.0, 0.0, 200.0, 380.0] {
        draw_rectangle(-120.0, y - 8.0, 80.0, 16.0, shade(con, 0.86));
        draw_circle(-170.0, y, 62.0, shade(con, 0.8));
        draw_circle(-170.0, y, 59.0, shade(con, 0.93));
    }
    // Windsock.
    draw_circle_lines(72.0, 300.0, 15.0, 2.0, WHITE);
    fill_convex(&[vec2(72.0, 297.0), vec2(96.0, 291.0), vec2(97.0, 296.0), vec2(72.0, 303.0)], hex(0xe0662a));
}

/// A stone portal with the hill heaped over it. The line runs in along +x.
pub fn tunnel() {
    let mut r = Rng::new(14);
    let mut heap = vec![];
    for i in 0..46 {
        let k = i as f32 / 46.0;
        heap.push((vec2(r.range(14.0, 34.0), r.range(-36.0, 36.0)), lerp(11.0, 3.5, k), k));
    }
    draw_rectangle(-26.0, -13.0, 30.0, 26.0, Color::new(0.0, 0.0, 0.0, 0.35));
    draw_rectangle(-8.0, -12.0, 24.0, 24.0, hex(0x0b0b0d));
    for (p, s, k) in heap {
        draw_circle(p.x, p.y, s, shade(hex(0x8b867c), lerp(0.7, 1.15, k)));
    }
    cast(&rect_pts(0.0, -34.0, 12.0, 68.0), 10.0);
    draw_rectangle(0.0, -34.0, 12.0, 68.0, hex(0xa79f8e));
    draw_rectangle(0.0, -34.0, 3.0, 68.0, hex(0xc9c1ae));
    for i in 0..9 {
        let y = -34.0 + i as f32 * 8.5;
        draw_line(0.0, y, 12.0, y, 0.8, hex(0x7d7667));
    }
}

/// One vehicle of the armoured train, facing +x. The flak gun on a flak car
/// is drawn separately, since it turns.
pub fn armoured(c: crate::game::Car, wreck: bool) {
    use crate::game::Car::*;
    let steel = hex(0x59636b);
    if wreck {
        soft_ellipse(0.0, 0.0, 34.0, 18.0, Color::new(0.04, 0.03, 0.03, 0.7), 5);
        ruin(-24.0, -8.5, 48.0, 17.0, hex(0x40454a), c as u64 + 40);
        return;
    }
    let (x, w) = if c == Engine { (-46.0, 78.0) } else { (-25.0, 50.0) };
    cast(&rect_pts(x, -9.0, w, 18.0), 10.0);
    draw_rectangle(x - 2.0, -2.0, w + 4.0, 4.0, hex(0x1f1f21));
    // Sloping plates down both sides, lit as they face.
    for s in [-1.0, 1.0] {
        quad([vec2(x, 9.5 * s), vec2(x + w, 9.5 * s), vec2(x + w - 3.0, 5.0 * s), vec2(x + 3.0, 5.0 * s)], shade(steel, lit(vec2(0.0, s)) * 0.95));
    }
    draw_rectangle(x + 3.0, -5.0, w - 6.0, 10.0, shade(steel, 1.12));
    for i in 1..(w / 10.0) as i32 {
        let q = x + i as f32 * 10.0;
        draw_line(q, -9.5, q, 9.5, 0.8, Color::new(0.0, 0.0, 0.0, 0.3));
    }
    match c {
        Engine => {
            draw_rectangle(x + 3.0, -6.0, 18.0, 12.0, hex(0x17181a));
            draw_circle(22.0, 0.0, 4.4, hex(0x0e0e10));
            draw_circle_lines(22.0, 0.0, 4.4, 1.2, hex(0x9aa3a8));
            quad([vec2(32.0, -9.5), vec2(41.0, -2.0), vec2(41.0, 2.0), vec2(32.0, 9.5)], hex(0x474f55));
            draw_rectangle(-22.0, -5.0, 3.0, 10.0, hex(0xa83022));
        }
        Flak => {
            draw_circle(0.0, 0.0, 9.0, hex(0x3d444a));
            draw_circle_lines(0.0, 0.0, 9.0, 1.4, hex(0x8b959b));
        }
        Armour => {
            for x in [-13.0, 13.0] {
                draw_line(x, 0.0, x + 13.0 * x.signum(), 0.0, 2.2, hex(0x22262a));
                draw_circle(x, 0.0, 6.0, hex(0x3f474d));
                draw_circle(x - 1.0, -1.2, 3.6, hex(0x79838a));
            }
        }
        Shells => {
            // Yellow bands and a red diamond: hit this one.
            draw_rectangle(-17.0, -9.5, 5.0, 19.0, hex(0xe0b03a));
            draw_rectangle(12.0, -9.5, 5.0, 19.0, hex(0xe0b03a));
            draw_poly(0.0, 0.0, 4, 7.0, 0.0, hex(0xd8402c));
        }
        Fuel => {
            draw_rectangle(x, -9.5, w, 19.0, hex(0x3a4147));
            xf(Vec2::ZERO, 1.5708, 1.0, || body(0.0, &[(-24.0, 5.5), (-22.0, 8.0), (22.0, 8.0), (24.0, 5.5)], hex(0xc3caca)));
            draw_rectangle(-3.0, -8.0, 6.0, 16.0, hex(0xd8402c));
        }
    }
}
