//! The ground. An endless seeded landscape plus a `Layout` of placed things,
//! baked into tiles on demand. Tiles are drawn turned about the bomber, so it
//! is always the world that rotates and never the plane.

use crate::build::*;
use crate::rng::Rng;
use crate::util::*;
use macroquad::prelude::*;
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

pub const TILE: f32 = 768.0;
const RES: f32 = 2.0;
const PAD: f32 = 2.0;

#[derive(Clone)]
pub struct Path {
    pub pts: Vec<Vec2>,
    pub w: Vec<f32>,
    /// Bounding boxes of every `SPAN` segments, so distance checks stay quick
    /// on lines that run the length of a level.
    boxes: Vec<(Vec2, Vec2)>,
    /// Distance from the start to each point.
    run: Vec<f32>,
}

const SPAN: usize = 24;

impl Path {
    /// Smooth curve through (x, y, width) knots.
    pub fn new(k: &[(f32, f32, f32)]) -> Self {
        let at = |i: i32| {
            let q = k[i.clamp(0, k.len() as i32 - 1) as usize];
            vec3(q.0, q.1, q.2)
        };
        let (mut pts, mut w) = (vec![], vec![]);
        for i in 0..k.len() as i32 - 1 {
            let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
            let n = ((c - b).truncate().length() / 24.0).ceil().max(1.0) as i32;
            for j in 0..n {
                let t = j as f32 / n as f32;
                let p = 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
                pts.push(p.truncate());
                w.push(p.z.max(4.0));
            }
        }
        pts.push(at(k.len() as i32 - 1).truncate());
        w.push(k[k.len() - 1].2);
        let boxes = (0..pts.len() - 1)
            .step_by(SPAN)
            .map(|i| {
                let e = (i + SPAN).min(pts.len() - 1);
                let h = Vec2::splat(w[i..=e].iter().cloned().fold(0.0, f32::max) * 0.5);
                (pts[i..=e].iter().fold(pts[i], |a, b| a.min(*b)) - h, pts[i..=e].iter().fold(pts[i], |a, b| a.max(*b)) + h)
            })
            .collect();
        let mut run = vec![0.0];
        for i in 1..pts.len() {
            run.push(run[i - 1] + (pts[i] - pts[i - 1]).length());
        }
        Path { pts, w, boxes, run }
    }

    /// Distance from the edge of the ribbon; negative inside.
    pub fn gap(&self, p: Vec2) -> f32 {
        self.gap_under(p, f32::MAX)
    }

    /// As `gap`, but only exact below `limit`; anything further returns `limit`.
    fn gap_under(&self, p: Vec2, limit: f32) -> f32 {
        let mut best = limit;
        for i in 0..self.pts.len() - 1 {
            let (lo, hi) = self.boxes[i / SPAN];
            if (lo - p).max(p - hi).max(Vec2::ZERO).length() > best.max(0.0) {
                continue;
            }
            let (a, b) = (self.pts[i], self.pts[i + 1]);
            let ab = b - a;
            let t = ((p - a).dot(ab) / ab.length_squared().max(0.01)).clamp(0.0, 1.0);
            best = best.min((a + ab * t - p).length() - lerp(self.w[i], self.w[i + 1], t) * 0.5);
        }
        best
    }

    fn normal(&self, i: usize) -> Vec2 {
        let a = self.pts[i.saturating_sub(1)];
        let b = self.pts[(i + 1).min(self.pts.len() - 1)];
        (b - a).normalize_or_zero().perp()
    }

    /// Paint a strip `extra` wider than the path, pushed sideways by `off`.
    fn ribbon(&self, view: Rect, extra: f32, fixed: Option<f32>, off: f32, col: Color) {
        for i in 0..self.pts.len() - 1 {
            if !near(view, self.pts[i], 80.0 + self.w[i]) {
                continue;
            }
            let (n0, n1) = (self.normal(i), self.normal(i + 1));
            let h = |j: usize| fixed.unwrap_or(self.w[j] + extra) * 0.5;
            let (a, b) = (self.pts[i] + n0 * off, self.pts[i + 1] + n1 * off);
            let v = [a + n0 * h(i), b + n1 * h(i + 1), b - n1 * h(i + 1), a - n0 * h(i)];
            draw_mesh(&Mesh { vertices: v.iter().map(|p| vert(*p, col)).collect(), indices: vec![0, 1, 2, 0, 2, 3], texture: None });
        }
    }

    /// Position and heading a distance along the path.
    pub fn along(&self, d: f32) -> (Vec2, f32) {
        let i = self.run.partition_point(|r| *r < d).clamp(1, self.pts.len() - 1);
        let v = self.pts[i] - self.pts[i - 1];
        let t = ((d - self.run[i - 1]) / (self.run[i] - self.run[i - 1])).min(1.0);
        (self.pts[i - 1] + v * t, v.y.atan2(v.x))
    }

    pub fn len(&self) -> f32 {
        self.run[self.run.len() - 1]
    }
}

fn near(v: Rect, p: Vec2, m: f32) -> bool {
    p.x > v.x - m && p.x < v.x + v.w + m && p.y > v.y - m && p.y < v.y + v.h + m
}

pub struct Town {
    pub pos: Vec2,
    pub r: f32,
    pub rot: f32,
    pub city: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Piece {
    Airfield,
    RailYard(u8),
    Factory(u8),
    Dam(u8),
    /// The Eisental dam.
    HighDam,
    /// Enemy grass airstrip.
    Strip,
    /// The Krellheim engine works.
    Works,
    /// Hard standing for a fuel dump.
    Depot,
    /// Where a railway goes into the hillside, facing +x.
    Tunnel,
}

impl Piece {
    fn extent(self) -> Vec2 {
        match self {
            Piece::Airfield => vec2(290.0, 660.0),
            Piece::RailYard(_) => vec2(335.0, 165.0),
            Piece::Factory(_) => vec2(200.0, 145.0),
            Piece::Works => vec2(410.0, 256.0),
            Piece::Dam(_) => vec2(230.0, 150.0),
            Piece::HighDam => vec2(390.0, 255.0),
            Piece::Strip => vec2(150.0, 330.0),
            Piece::Depot => vec2(95.0, 75.0),
            Piece::Tunnel => vec2(70.0, 45.0),
        }
    }
}

#[derive(Default)]
pub struct Layout {
    pub seed: u64,
    pub forest: f32,
    /// Winter: snow lies on the fields.
    pub snow: bool,
    pub rivers: Vec<Path>,
    pub roads: Vec<Path>,
    pub rails: Vec<Path>,
    pub towns: Vec<Town>,
    pub mountains: Vec<(Vec2, f32)>,
    pub pieces: Vec<(Piece, Vec2, f32)>,
    /// Flak sites; the guns themselves are drawn live.
    pub guns: Vec<Vec2>,
}

impl Layout {
    fn massif(&self, p: Vec2) -> f32 {
        let mut m: f32 = 0.0;
        for (c, r) in &self.mountains {
            m = m.max(1.0 - smooth(0.45, 1.0, (p - *c).length() / r));
        }
        m
    }

    fn carve(&self, p: Vec2) -> f32 {
        let mut c: f32 = 1.0;
        for r in &self.rivers {
            c = c.min(smooth(8.0, 330.0, r.gap_under(p, 330.0)));
        }
        for (k, q, a) in &self.pieces {
            // Its lake and river already cut the valley; the ends meet rock.
            if *k == Piece::HighDam {
                continue;
            }
            if *k == Piece::Tunnel {
                // A cutting up to the mouth, with the hill whole behind it.
                let l = rot(p - *q, -a);
                c = c.min(smooth(0.0, 90.0, (l.x - 4.0).max(l.y.abs() - 22.0)).max(0.05));
                continue;
            }
            let l = rot(p - *q, -a).abs() - k.extent();
            c = c.min(smooth(0.0, 260.0, l.x.max(l.y)).max(0.10));
        }
        c
    }

    /// How built-up or occupied a spot is; trees and hedges keep clear.
    fn blocked(&self, p: Vec2, m: f32) -> bool {
        self.rivers.iter().chain(&self.roads).chain(&self.rails).any(|r| r.gap_under(p, m) < m)
            || self.guns.iter().any(|g| (*g - p).length() < 34.0 + m)
            || self.towns.iter().any(|t| (t.pos - p).length() < t.r * 0.9 + m)
            || self.pieces.iter().any(|(k, q, a)| {
                let l = rot(p - *q, -a).abs() - k.extent();
                l.x < m && l.y < m
            })
    }
}

fn cells(view: Rect) -> ((i32, i32), (i32, i32)) {
    (
        ((view.x / 250.0) as i32 - 3, ((view.x + view.w) / 250.0) as i32 + 3),
        ((view.y / 210.0) as i32 - 3, ((view.y + view.h) / 210.0) as i32 + 3),
    )
}

impl Layout {
    fn node(&self, i: i32, j: i32) -> Vec2 {
        let s = self.seed;
        let (a, b) = (hash2(i as i64, j as i64, s) - 0.5, hash2(i as i64, j as i64, s + 9) - 0.5);
        let p = vec2(i as f32 * 250.0 + a * 130.0, j as f32 * 210.0 + b * 110.0);
        p + vec2((p.y / 610.0).sin() * 90.0, (p.x / 730.0).sin() * 110.0)
    }

    /// Everything about a tile that takes sums rather than drawing.
    fn plan(&self, view: Rect) -> Plan {
        let wood = |p: Vec2| fbm(p / 520.0, 4, self.seed + 50) > 1.0 - self.forest;
        let cell = 17.0;
        let (a, b) = (((view.x - 24.0) / cell).floor() as i64, ((view.x + view.w + 24.0) / cell).ceil() as i64);
        let (c, d) = (((view.y - 24.0) / cell).floor() as i64, ((view.y + view.h + 24.0) / cell).ceil() as i64);
        let mut stand = vec![];
        for (i, j) in (c..d).flat_map(|j| (a..b).map(move |i| (i, j))) {
            let p = vec2((i as f32 + hash2(i, j, 1)) * cell, (j as f32 + hash2(i, j, 2)) * cell);
            if wood(p) && self.massif(p) < 0.3 && !self.blocked(p, 16.0) {
                let h = hash2(i, j, 3);
                let conifer = fbm(p / 300.0, 2, self.seed + 80) > 0.52;
                stand.push((p, if conifer { 4 + (h * 20.0) as usize % 2 } else { (h * 40.0) as usize % 4 }, 1.05 + h * 0.55));
            }
        }
        let ((i0, i1), (j0, j1)) = cells(view);
        let (mut hedge, mut farms) = (vec![], vec![]);
        for j in j0..j1 {
            for i in i0..i1 {
                // Hedgerows along field edges, with gaps for gates.
                let a = self.node(i, j);
                for (b, tag) in [(self.node(i + 1, j), 0), (self.node(i, j + 1), 1)] {
                    let mut r = Rng::from_parts(i as i64 * 104_729 + j as i64 * 2 + tag, self.seed + 3);
                    let dense = if r.chance(0.72) { 0.86 } else { 0.18 };
                    let n = ((b - a).length() / 8.0) as i32;
                    for s in 0..n {
                        let p = a.lerp(b, s as f32 / n as f32) + vec2(r.gauss(), r.gauss()) * 2.0;
                        let (keep, big, k) = (r.chance(dense), r.chance(0.12), r.f32());
                        if keep && near(view, p, 24.0) && self.massif(p) < 0.25 && !self.blocked(p, 12.0) {
                            hedge.push((p, (k * 40.0) as usize % 4, if big { 1.0 + k * 0.5 } else { 0.42 + k * 0.2 }));
                        }
                    }
                }
                let mut r = Rng::from_parts(i as i64 * 31 + j as i64 * 977, self.seed + 6);
                let p = a + vec2(48.0, 44.0);
                if r.chance(0.13) && near(view, p, 90.0) && !self.blocked(p, 60.0) && self.massif(p) < 0.1 && !wood(p) {
                    farms.push((p, r));
                }
            }
        }
        Plan { stand, hedge, farms, relief: self.relief(view) }
    }

    /// Mountain relief, worked out per pixel: pine slopes, rock, then snow.
    fn relief(&self, view: Rect) -> Option<Image> {
        let l = self;
        const N: usize = 384;
        let st = view.w / N as f32;
        let c = vec2(view.x + view.w / 2.0, view.y + view.h / 2.0);
        if !l.mountains.iter().any(|(p, r)| (*p - c).length() < r + view.w * 0.75) {
            return None;
        }
        // Valleys are carved on a coarse grid; it is the slow part.
        const M: usize = 33;
        let carve: Vec<f32> = (0..M * M).map(|i| l.carve(vec2(view.x, view.y) + vec2((i % M) as f32, (i / M) as f32) * view.w / (M - 1) as f32)).collect();
        let w = N + 1;
        let mut h = vec![0f32; w * w];
        for j in 0..w {
            for i in 0..w {
                let p = vec2(view.x + i as f32 * st, view.y + j as f32 * st);
                let m = l.massif(p);
                if m <= 0.0 {
                    continue;
                }
                let g = vec2(i as f32, j as f32) / N as f32 * (M - 1) as f32;
                let (gx, gy) = ((g.x as usize).min(M - 2), (g.y as usize).min(M - 2));
                let (tx, ty) = (g.x - gx as f32, g.y - gy as f32);
                let k = lerp(lerp(carve[gy * M + gx], carve[gy * M + gx + 1], tx), lerp(carve[(gy + 1) * M + gx], carve[(gy + 1) * M + gx + 1], tx), ty);
                let mut q = p / 640.0 + vec2(fbm(p / 400.0, 2, 5), fbm(p / 400.0, 2, 6)) * 0.35;
                let (mut a, mut s, mut prev) = (0.55, 0.0, 1.0);
                for o in 0..6 {
                    let v = 1.0 - (vnoise(q, l.seed + 90 + o) * 2.0 - 1.0).abs();
                    let v = v * v;
                    s += a * v * prev;
                    prev = v.clamp(0.25, 1.0);
                    a *= 0.52;
                    q = rot(q, 0.7) * 2.07;
                }
                h[j * w + i] = m * k * (0.06 + s * 0.98);
            }
        }
        let mut img = Image::gen_image_color(N as u16, N as u16, BLANK);
        for j in 0..N {
            for i in 0..N {
                let e = h[j * w + i];
                if e < 0.02 {
                    continue;
                }
                let g = vec2(h[j * w + i + 1] - e, h[(j + 1) * w + i] - e) * 150.0 / st;
                let slope = g.length();
                let light = (0.92 + g.dot(SUN) * 0.62).clamp(0.30, 1.40);
                let p = vec2(view.x + i as f32 * st, view.y + j as f32 * st);
                let n = fbm(p / 26.0, 3, 77) - 0.5;
                let pine = mix(hex(0x5f7a48), hex(0x3f5a40), smooth(0.05, 0.2, e + n * 0.1));
                let rock = mix(hex(0x7d786f), hex(0x968f84), n + 0.5);
                let mut col = mix(pine, rock, smooth(0.30, 0.40, e + n * 0.16));
                let snow = smooth(0.45, 0.58, e + n * 0.2 - (slope - 1.0).max(0.0) * 0.10);
                col = mix(col, hex(0xeef3f8), snow);
                // Shaded snow goes blue rather than grey.
                let s = if light < 1.0 { mix(col, Color::new(col.r * 0.36, col.g * 0.46, col.b * 0.66, 1.0), (1.0 - light) * 1.5) } else { shade(col, lerp(1.0, light, 0.5)) };
                img.set_pixel(i as u32, j as u32, alpha(s, smooth(0.03, 0.13, e + n * 0.05)));
            }
        }
        Some(img)
    }
}

/// A light on the ground at night: where, how wide its glow, what colour.
pub type Lamp = (Vec2, f32, Color);

impl Layout {
    /// Street lamps and lit windows in the towns, flares along our runway.
    pub fn lamps(&self) -> Vec<Lamp> {
        let mut v = vec![];
        let warm = Color::new(1.0, 0.72, 0.34, 0.8);
        for t in &self.towns {
            let (bw, bh) = if t.city { (142.0, 112.0) } else { (150.0, 118.0) };
            let n = (t.r / bh) as i32 + 1;
            for (i, j) in (-n..=n).flat_map(|j| (-n..=n).map(move |i| (i, j))) {
                let mut r = Rng::from_parts(i as i64 * 517 + j as i64, self.seed + 21);
                // Villages keep to their two lanes, as their houses do.
                let lane = |k: i32| (-1..=0).contains(&k);
                if !t.city && !lane(j) && !(lane(i) && j.abs() < 4) {
                    continue;
                }
                let corner = vec2(i as f32 * bw, j as f32 * bh);
                let mut put = |l: Vec2, size: f32, c: Color| {
                    let p = t.pos + rot(l, t.rot);
                    if l.length() < t.r * 0.84 && !self.rivers.iter().chain(&self.rails).any(|w| w.gap_under(p, 30.0) < 30.0) {
                        v.push((p, size, c));
                    }
                };
                if r.chance(0.8) {
                    put(corner, 34.0, warm);
                }
                if r.chance(0.5) {
                    put(corner + vec2(bw / 2.0, 0.0), 26.0, warm);
                }
                for _ in 0..3 {
                    // Windows are round the edge of a block, over the street.
                    let along = r.range(12.0, bw - 12.0);
                    let edge = if r.chance(0.5) { 16.0 } else { bh - 16.0 };
                    put(corner + vec2(along, edge), 9.0, Color::new(1.0, 0.85, 0.5, 0.95));
                }
            }
        }
        for (k, p, a) in &self.pieces {
            if *k == Piece::Works {
                for i in 0..10 {
                    for y in [46.0, 182.0] {
                        v.push((*p + rot(vec2(-370.0 + i as f32 * 82.0, y), *a), 26.0, warm));
                    }
                }
            }
            if *k == Piece::Airfield {
                for i in 0..18 {
                    for s in [-1.0, 1.0] {
                        v.push((*p + rot(vec2(s * 58.0, 600.0 - i as f32 * 70.0), *a), 24.0, Color::new(1.0, 0.8, 0.45, 0.9)));
                    }
                }
            }
        }
        v
    }
}

struct Art {
    trees: Vec<Spr>,
    noise: Texture2D,
    font: Font,
}

struct Tile {
    rt: RenderTarget,
    _relief: Option<Texture2D>,
    seen: u64,
    dirty: bool,
}

/// The slow sums for one tile, done on another thread.
struct Plan {
    stand: Vec<(Vec2, usize, f32)>,
    hedge: Vec<(Vec2, usize, f32)>,
    farms: Vec<(Vec2, Rng)>,
    relief: Option<Image>,
}

/// A tile being made. It is painted a layer per frame, so flying over new
/// country never holds up the game.
struct Job {
    key: (i32, i32),
    rt: RenderTarget,
    rx: Receiver<Plan>,
    plan: Option<Plan>,
    relief: Option<Texture2D>,
    stage: usize,
}

const STAGES: usize = 7;

pub struct World {
    pub layout: Arc<Layout>,
    tiles: HashMap<(i32, i32), Tile>,
    jobs: Vec<Job>,
    art: Art,
    clock: u64,
    /// Where bombs fell on the target, in its own coordinates.
    hits: Vec<Vec2>,
    /// Craters anywhere else.
    craters: Vec<Vec2>,
}

fn tree(r: &mut Rng, conifer: bool, c: Color) {
    let s = 8.5;
    draw_ellipse(4.5, 6.0, s * 0.95, s * 0.85, 0.0, Color::new(0.04, 0.07, 0.08, 0.36));
    if conifer {
        for i in 0..4 {
            let k = 1.0 - i as f32 * 0.25;
            let pts: Vec<Vec2> = (0..18).map(|j| Vec2::from_angle(j as f32 * 0.349) * s * k * if j % 2 == 0 { 1.0 } else { 0.72 } - vec2(1.0, 1.3) * i as f32 * 0.5).collect();
            fill_star(-vec2(1.0, 1.3) * i as f32 * 0.5, &pts, shade(c, 0.72 + i as f32 * 0.2));
        }
    } else {
        for i in 0..26 {
            let k = i as f32 / 26.0;
            let p = Vec2::from_angle(r.range(0.0, 6.283)) * r.range(0.0, s * 0.62) * (1.0 - k * 0.35) - vec2(1.0, 1.3) * k * 2.0;
            draw_circle(p.x, p.y, lerp(4.4, 1.7, k), shade(c, lerp(0.66, 1.3, k) * r.range(0.93, 1.07)));
        }
    }
}

const CROPS: [u32; 10] = [0x7f9654, 0x8ea35e, 0x6f8a4c, 0x879a55, 0xc4ae66, 0xb8a468, 0x92785a, 0xcfc052, 0x789058, 0xa3ab68];

impl World {
    pub fn new(layout: Layout, font: &Font) -> Self {
        let mut r = Rng::new(8);
        let mut trees = vec![];
        for c in [0x4f6f3a, 0x5d7a3e, 0x476538, 0x6d8442] {
            trees.push(bake(32.0, 32.0, 4.0, || tree(&mut r, false, hex(c))));
        }
        for c in [0x33513c, 0x3b5a42] {
            trees.push(bake(32.0, 32.0, 4.0, || tree(&mut r, true, hex(c))));
        }
        let n = 256u16;
        let mut img = Image::gen_image_color(n, n, BLANK);
        for y in 0..n {
            for x in 0..n {
                let v = r.f32() - 0.5;
                img.set_pixel(x as u32, y as u32, if v > 0.0 { Color::new(1.0, 1.0, 0.9, v * 0.16) } else { Color::new(0.0, 0.0, 0.0, -v * 0.20) });
            }
        }
        let noise = Texture2D::from_image(&img);
        noise.set_filter(FilterMode::Linear);
        World { layout: Arc::new(layout), tiles: HashMap::new(), jobs: vec![], art: Art { trees, noise, font: font.clone() }, clock: 0, hits: vec![], craters: vec![] }
    }

    /// A bomb has landed: mark the ground for good.
    pub fn bombed(&mut self, p: Vec2, yard: Option<Vec2>) {
        match yard {
            Some(h) => self.hits.push(h),
            None => self.craters.push(p),
        }
        let reach = if yard.is_some() { 540.0 } else { 60.0 };
        for (k, t) in &mut self.tiles {
            t.dirty |= near(Self::view_of(*k), p, reach);
        }
        // Anything half painted may already be out of date.
        self.jobs.retain(|j| !near(Self::view_of(j.key), p, reach));
    }

    fn view_of(k: (i32, i32)) -> Rect {
        let s = TILE + PAD * 2.0;
        Rect::new(k.0 as f32 * TILE - PAD, k.1 as f32 * TILE - PAD, s, s)
    }

    /// Draw the ground with `cam` at the origin of the current drawing space,
    /// turned so that `heading` points up. Covers a radius of `reach`. With
    /// `wait` everything in reach is finished before returning.
    pub fn draw(&mut self, cam: Vec2, heading: f32, reach: f32, wait: bool) {
        self.clock += 1;
        let (lo, hi) = (((cam - reach) / TILE).floor(), ((cam + reach) / TILE).floor());
        let mut want = vec![];
        for y in lo.y as i32..=hi.y as i32 {
            for x in lo.x as i32..=hi.x as i32 {
                let c = (vec2(x as f32, y as f32) + 0.5) * TILE;
                if ((cam - c).abs() - TILE / 2.0).max(Vec2::ZERO).length() < reach {
                    want.push((x, y));
                }
            }
        }
        want.sort_by_key(|k| ((vec2(k.0 as f32, k.1 as f32) + 0.5) * TILE - cam).length() as i32);
        self.work(&want, wait || self.tiles.is_empty());
        for k in &want {
            if let Some(t) = self.tiles.get_mut(k) {
                t.seen = self.clock;
            }
        }
        let clock = self.clock;
        self.tiles.retain(|_, t| t.seen + 240 > clock);
        xf(Vec2::ZERO, -heading, 1.0, || {
            for k in &want {
                if let Some(t) = self.tiles.get(k) {
                    let o = vec2(k.0 as f32, k.1 as f32) * TILE - cam;
                    let s = (TILE + PAD * 2.0) * RES;
                    // Overlap by half a pixel so turned tiles never show a seam.
                    let e = 0.5;
                    draw_texture_ex(&t.rt.texture, o.x - e, o.y - e, WHITE, DrawTextureParams {
                        dest_size: Some(Vec2::splat(TILE + e * 2.0)),
                        source: Some(Rect::new((PAD - e) * RES, (PAD - e) * RES, s - 2.0 * (PAD - e) * RES, s - 2.0 * (PAD - e) * RES)),
                        flip_y: true,
                        ..Default::default()
                    });
                }
            }
        });
    }

    /// Start missing tiles, and move one of those under way on by a layer.
    fn work(&mut self, want: &[(i32, i32)], wait: bool) {
        self.jobs.retain(|j| want.contains(&j.key));
        for k in want {
            if (!wait && self.jobs.len() >= 3) || self.jobs.iter().any(|j| j.key == *k) || self.tiles.get(k).is_some_and(|t| !t.dirty) {
                continue;
            }
            let (tx, rx) = channel();
            let (l, view) = (self.layout.clone(), Self::view_of(*k));
            std::thread::spawn(move || {
                let _ = tx.send(l.plan(view));
            });
            let side = (view.w * RES) as u32;
            let rt = render_target(side, side);
            rt.texture.set_filter(FilterMode::Linear);
            self.jobs.push(Job { key: *k, rt, rx, plan: None, relief: None, stage: 0 });
        }
        let mut jobs = std::mem::take(&mut self.jobs);
        for j in &mut jobs {
            if j.plan.is_none() {
                j.plan = if wait { j.rx.recv().ok() } else { j.rx.try_recv().ok() };
            }
            if j.plan.is_none() {
                continue;
            }
            self.layer(j);
            while wait && j.stage < STAGES {
                self.layer(j);
            }
            if !wait {
                break;
            }
        }
        for j in jobs {
            if j.stage == STAGES {
                self.tiles.insert(j.key, Tile { rt: j.rt, _relief: j.relief, seen: self.clock, dirty: false });
            } else {
                self.jobs.push(j);
            }
        }
    }

    fn layer(&self, j: &mut Job) {
        let view = Self::view_of(j.key);
        push_camera_state();
        set_camera(&Camera2D { render_target: Some(j.rt.clone()), ..Camera2D::from_display_rect(view) });
        if j.stage == 0 {
            clear_background(hex(0x7f9654));
        }
        use_layer();
        let plan = j.plan.as_ref().unwrap();
        if j.stage == 1 {
            j.relief = plan.relief.as_ref().map(|i| {
                let t = Texture2D::from_image(i);
                t.set_filter(FilterMode::Linear);
                t
            });
        }
        fresh(|| self.paint(view, plan, j.relief.as_ref(), j.stage));
        pop_camera_state();
        j.stage += 1;
    }

    fn field(&self, q: [Vec2; 4], r: &mut Rng) {
        let c = shade(hex(*r.pick(&CROPS)), r.range(0.94, 1.06));
        quad(q, c);
        let (a, b, cc, d) = if r.chance(0.5) { (q[0], q[1], q[2], q[3]) } else { (q[1], q[2], q[3], q[0]) };
        let n = (((b - a).length() + (cc - d).length()) / 2.0 / r.range(5.0, 11.0)).max(3.0) as i32;
        let dark = r.range(0.05, 0.14);
        for i in 1..n {
            let t = i as f32 / n as f32;
            let (p, e) = (a.lerp(b, t), d.lerp(cc, t));
            draw_line(p.x, p.y, e.x, e.y, 2.0, if i % 2 == 0 { Color::new(0.1, 0.1, 0.0, dark) } else { Color::new(1.0, 1.0, 0.8, dark * 0.7) });
        }
        for _ in 0..5 {
            let p = q[0].lerp(q[1], r.f32()).lerp(q[3].lerp(q[2], r.f32()), r.f32());
            soft_ellipse(p.x, p.y, r.range(30.0, 80.0), r.range(20.0, 50.0), if r.chance(0.5) { Color::new(0.1, 0.16, 0.02, 0.10) } else { Color::new(1.0, 0.95, 0.7, 0.10) }, 5);
        }
        if r.chance(0.2) {
            for _ in 0..14 {
                let p = q[0].lerp(q[1], r.range(0.15, 0.85)).lerp(q[3].lerp(q[2], r.range(0.15, 0.85)), r.range(0.15, 0.85));
                draw_ellipse(p.x + 2.0, p.y + 2.6, 3.6, 3.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
                draw_circle(p.x, p.y, 3.0, hex(0xdcc67e));
            }
        }
    }

    fn paint(&self, view: Rect, plan: &Plan, relief: Option<&Texture2D>, stage: usize) {
        let l = &*self.layout;
        let over = DrawTextureParams { dest_size: Some(vec2(view.w, view.h)), ..Default::default() };
        match stage {
            0 => {
                self.fields(view);
                if l.snow {
                    draw_rectangle(view.x, view.y, view.w, view.h, alpha(hex(0xe9eff5), 0.74));
                }
            }
            1 => {
                // Woodland floor under the trees, then the hills over it.
                for (p, ..) in &plan.stand {
                    draw_circle(p.x, p.y, 17.0, hex(0x4c6638));
                }
                if let Some(t) = relief {
                    draw_texture_ex(t, view.x, view.y, WHITE, over);
                }
            }
            2 => self.lines(view),
            3 => {
                for t in &l.towns {
                    if near(view, t.pos, t.r + 120.0) {
                        xf(t.pos, t.rot, 1.0, || if t.city { self.city(t, view) } else { self.village(t, view) });
                    }
                }
            }
            4 => {
                for (k, p, a) in &l.pieces {
                    if near(view, *p, k.extent().length() + 90.0) {
                        xf(*p, *a, 1.0, || match k {
                            Piece::Airfield => airfield(&self.art.font),
                            Piece::RailYard(s) => rail_yard(*s, &self.hits),
                            Piece::Factory(s) => factory(*s),
                            Piece::Works => works(&self.hits),
                            Piece::Dam(s) => dam(*s),
                            Piece::HighDam => high_dam(&self.hits),
                            Piece::Strip => strip(),
                            Piece::Depot => depot(),
                            Piece::Tunnel => tunnel(),
                        });
                    }
                }
            }
            5 => {
                for (p, i, s) in &plan.hedge {
                    self.art.trees[*i].draw(*p, 0.0, *s, WHITE);
                }
                for (p, r) in &plan.farms {
                    let mut r = r.clone();
                    xf(*p, r.range(-0.5, 0.5), 1.0, || {
                        rrect(-34.0, -28.0, 72.0, 60.0, 10.0, hex(0xa89873));
                        house(&mut r, -28.0, -22.0, 32.0, 17.0);
                        gable(12.0, -20.0, 18.0, 42.0, 10.0, hex(0x7c4a3a));
                        gable(-28.0, 10.0, 30.0, 15.0, 8.0, hex(0x7d7468));
                    });
                }
            }
            _ => {
                for (p, i, s) in &plan.stand {
                    self.art.trees[*i].draw(*p, 0.0, *s, WHITE);
                }
                for (i, p) in self.craters.iter().enumerate() {
                    if near(view, *p, 60.0) {
                        crate::fx::crater(*p, 19.0, i as u64 + 500);
                    }
                }
                if l.snow {
                    draw_rectangle(view.x, view.y, view.w, view.h, alpha(hex(0xe4ecf4), 0.20));
                }
                draw_texture_ex(&self.art.noise, view.x, view.y, WHITE, over);
            }
        }
    }

    fn fields(&self, view: Rect) {
        let l = &*self.layout;
        // Fields between jittered corners, some split in two.
        let ((i0, i1), (j0, j1)) = cells(view);
        for j in j0..j1 {
            for i in i0..i1 {
                let q = [l.node(i, j), l.node(i + 1, j), l.node(i + 1, j + 1), l.node(i, j + 1)];
                let mut r = Rng::from_parts(i as i64 * 7919 + j as i64, l.seed);
                if r.chance(0.4) {
                    let (t, u) = (r.range(0.35, 0.65), r.range(0.35, 0.65));
                    let (a, b) = (q[0].lerp(q[1], t), q[3].lerp(q[2], u));
                    self.field([q[0], a, b, q[3]], &mut r);
                    self.field([a, q[1], q[2], b], &mut r);
                    draw_line(a.x, a.y, b.x, b.y, 2.0, hex(0x5f7440));
                } else {
                    self.field(q, &mut r);
                }
            }
        }
    }

    /// Rivers, roads and railways.
    fn lines(&self, view: Rect) {
        let l = &*self.layout;
        // Water: sandy bank, shallows, deep, then glints.
        for (extra, c) in [(18.0, 0x8c9a5e), (9.0, 0xbfb083), (0.0, 0x5b93a2), (-12.0, 0x47819a), (-34.0, 0x3b728f)] {
            for r in &l.rivers {
                r.ribbon(view, extra, None, 0.0, hex(c));
            }
        }
        for r in &l.rivers {
            for i in 0..r.pts.len() * 5 {
                let j = i / 5;
                if near(view, r.pts[j], 240.0) {
                    let (n, h) = (r.normal(j), hash2(i as i64, 5, 5) - 0.5);
                    let p = r.pts[j] + n * h * (r.w[j] - 14.0).max(1.0) + n.perp() * hash2(i as i64, 6, 5) * 24.0;
                    let e = p + n.perp() * (5.0 + 9.0 * hash2(i as i64, 7, 5));
                    draw_line(p.x, p.y, e.x, e.y, 1.0, alpha(WHITE, 0.22));
                }
            }
        }
        self.crossings(view);
        for r in &l.roads {
            r.ribbon(view, 5.0, None, 0.0, hex(0x9c9a6c));
            r.ribbon(view, 0.0, None, 0.0, hex(0xb9ae94));
            r.ribbon(view, 0.0, Some(1.2), 0.0, hex(0xdcd3bc));
        }
        for r in &l.rails {
            r.ribbon(view, 7.0, None, 0.0, hex(0x7d8a56));
            r.ribbon(view, 0.0, None, 0.0, hex(0x8b8175));
            for i in 0..r.pts.len() - 1 {
                if near(view, r.pts[i], 60.0) {
                    track(r.pts[i], r.pts[i + 1]);
                }
            }
        }
    }

    /// Stone bridges wherever a road or railway meets water.
    fn crossings(&self, view: Rect) {
        let l = &self.layout;
        for r in l.roads.iter().chain(&l.rails) {
            for i in 0..r.pts.len() - 1 {
                let (a, b) = (r.pts[i], r.pts[i + 1]);
                if near(view, a, 60.0) && l.rivers.iter().any(|w| w.gap(a) < 16.0 || w.gap(b) < 16.0) {
                    let d = (b - a).normalize_or_zero();
                    let n = d.perp() * (r.w[i] * 0.5 + 5.0);
                    let q = [a - n - d, b - n + d, b + n + d, a + n - d];
                    cast(&q, 13.0);
                    quad(q, hex(0xcbbfa4));
                    let p = a.lerp(b, 0.5);
                    if i % 2 == 0 {
                        for s in [-1.0, 1.0] {
                            draw_circle(p.x + n.x * s, p.y + n.y * s, 4.0, hex(0xa3977d));
                        }
                    }
                }
            }
        }
    }

    fn blocks(&self, view: Rect, t: &Town, bw: f32, bh: f32, f: impl Fn(i32, i32, f32, f32, &mut Rng)) {
        let n = (t.r / bw.min(bh)).ceil() as i32 + 1;
        for j in -n..=n {
            for i in -n..=n {
                let c = vec2((i as f32 + 0.5) * bw, (j as f32 + 0.5) * bh);
                let mut r = Rng::from_parts(i as i64 * 131 + j as i64, self.layout.seed + t.r as u64);
                let world = t.pos + rot(c, t.rot);
                let wet = self.layout.rivers.iter().any(|w| w.gap(world) < bw * 0.62) || self.layout.rails.iter().any(|w| w.gap(world) < bw * 0.55);
                if near(view, world, bw * 1.2) && !wet && c.length() < t.r * (0.82 + 0.22 * r.f32()) {
                    f(i, j, c.x - bw / 2.0, c.y - bh / 2.0, &mut r);
                }
            }
        }
    }

    fn city(&self, t: &Town, view: Rect) {
        let (bw, bh, st) = (142.0, 112.0, 15.0);
        self.blocks(view, t, bw, bh, |_, _, x, y, _| draw_rectangle(x - st, y - st, bw + st * 2.0, bh + st * 2.0, hex(0x8d897f)));
        self.blocks(view, t, bw, bh, |i, j, x, y, r| {
            let (x, y, w, h) = (x + st / 2.0, y + st / 2.0, bw - st, bh - st);
            draw_rectangle(x, y, w, h, hex(0xb0a897));
            if i == 0 && j == 0 {
                church(x + 34.0, y + 34.0, 1.35);
                return;
            }
            if r.chance(0.12) {
                // Park with paths and a fountain.
                draw_rectangle(x + 3.0, y + 3.0, w - 6.0, h - 6.0, hex(0x7f9a55));
                draw_line(x, y, x + w, y + h, 4.0, hex(0xcabb95));
                draw_line(x + w, y, x, y + h, 4.0, hex(0xcabb95));
                draw_circle(x + w / 2.0, y + h / 2.0, 12.0, hex(0xcabb95));
                draw_circle(x + w / 2.0, y + h / 2.0, 7.0, hex(0x5b93a2));
                for _ in 0..22 {
                    let p = vec2(r.range(x + 8.0, x + w - 8.0), r.range(y + 8.0, y + h - 8.0));
                    if (p - vec2(x + w / 2.0, y + h / 2.0)).length() > 18.0 {
                        self.art.trees[r.range_i(0, 3) as usize].draw(p, 0.0, 0.9, WHITE);
                    }
                }
                return;
            }
            // Terraces round a courtyard.
            draw_rectangle(x + 20.0, y + 20.0, w - 40.0, h - 40.0, hex(0x7d8a5c));
            for _ in 0..3 {
                let p = vec2(r.range(x + 32.0, x + w - 32.0), r.range(y + 32.0, y + h - 32.0));
                self.art.trees[1].draw(p, 0.0, 0.8, WHITE);
            }
            let d = 23.0;
            let slate = r.chance(0.4);
            for (horizontal, fixed) in [(true, y), (false, x), (false, x + w - d), (true, y + h - d)] {
                let (mut a, end) = if horizontal { (x, x + w) } else { (y + d, y + h - d) };
                while a < end - 1.0 {
                    let mut b = (a + r.range(17.0, 34.0)).min(end);
                    if end - b < 13.0 {
                        b = end;
                    }
                    let c = shade(hex(if slate != r.chance(0.2) { *r.pick(&SLATES) } else { *r.pick(&TILES) }), r.range(0.92, 1.08));
                    // Ridge always runs along the street, whatever the plot width.
                    cast(&if horizontal { rect_pts(a, fixed, b - a, d) } else { rect_pts(fixed, a, d, b - a) }, 13.0);
                    let (n, h2) = (if horizontal { vec2(0.0, -1.0) } else { vec2(-1.0, 0.0) }, d / 2.0);
                    for (o, k) in [(0.0, n), (h2, -n)] {
                        let q = if horizontal { rect_pts(a, fixed + o, b - a, h2) } else { rect_pts(fixed + o, a, h2, b - a) };
                        quad(q, shade(c, lit(k)));
                    }
                    let e = shade(c, 0.7);
                    if horizontal {
                        draw_line(a, fixed + h2, b, fixed + h2, 0.9, shade(c, 1.3));
                        draw_line(b, fixed, b, fixed + d, 0.8, e);
                        chimney_pot(b - 4.0, fixed + 5.0);
                    } else {
                        draw_line(fixed + h2, a, fixed + h2, b, 0.9, shade(c, 1.3));
                        draw_line(fixed, b, fixed + d, b, 0.8, e);
                        chimney_pot(fixed + 5.0, b - 4.0);
                    }
                    a = b;
                }
            }
        });
    }

    fn village(&self, t: &Town, view: Rect) {
        let (bw, bh, st) = (150.0, 118.0, 11.0);
        // Houses string out along two lanes that cross at the church.
        let lane = |i: i32, j: i32| (-1..=0).contains(&j) || ((-1..=0).contains(&i) && j.abs() < 4);
        self.blocks(view, t, bw, bh, |i, j, x, y, _| {
            if !lane(i, j) {
                return;
            }
            rrect(x - st / 2.0, y - st / 2.0, bw + st, bh + st, 5.0, hex(0xb9ae94));
        });
        self.blocks(view, t, bw, bh, |i, j, x, y, r| {
            let (x, y, w, h) = (x + st / 2.0, y + st / 2.0, bw - st, bh - st);
            if !lane(i, j) {
                return;
            }
            rrect(x, y, w, h, 6.0, hex(0x86a05a));
            if i == 0 && j == 0 {
                rrect(x + 8.0, y + 8.0, w - 16.0, h - 16.0, 8.0, hex(0xc2b698));
                church(x + 42.0, y + 38.0, 1.0);
                return;
            }
            for (px, py, hw, hh, n) in [(x + 6.0, y + 5.0, 30.0, 17.0, 4), (x + 6.0, y + h - 22.0, 30.0, 17.0, 4)] {
                for k in 0..n {
                    let gx = px + k as f32 * 34.0;
                    // Back garden strip with vegetable rows.
                    let gy = if py < y + h / 2.0 { py + hh + 3.0 } else { py - 28.0 };
                    draw_rectangle(gx, gy, 29.0, 24.0, shade(hex(*r.pick(&[0x7d9650, 0x8d7a55, 0x94a862, 0x6f8a4c])), 1.0));
                    if r.chance(0.5) {
                        for q in 0..5 {
                            draw_line(gx + 3.0, gy + 3.0 + q as f32 * 4.5, gx + 26.0, gy + 3.0 + q as f32 * 4.5, 1.4, hex(0x5f7a3e));
                        }
                    }
                    if r.chance(0.85) {
                        let nudge = r.range(0.0, 3.0);
                        house(r, gx + nudge * 0.5, py + nudge, hw - 5.0, hh);
                    }
                    if r.chance(0.6) {
                        self.art.trees[r.range_i(0, 3) as usize].draw(vec2(gx + r.range(0.0, 28.0), gy + r.range(4.0, 20.0)), 0.0, r.range(0.5, 0.85), WHITE);
                    }
                }
            }
        });
    }
}
