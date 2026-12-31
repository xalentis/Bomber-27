//! Drawing and maths helpers. Shapes that need alpha are built as single
//! meshes so overlapping primitives never double-blend.
#![allow(dead_code)]

use macroquad::models::{draw_mesh, Mesh, Vertex};
use macroquad::prelude::*;

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Move `cur` toward `target` by at most `step`.
pub fn approach(cur: f32, target: f32, step: f32) -> f32 {
    if cur < target {
        (cur + step).min(target)
    } else {
        (cur - step).max(target)
    }
}

pub fn shade(c: Color, f: f32) -> Color {
    Color::new((c.r * f).clamp(0.0, 1.0), (c.g * f).clamp(0.0, 1.0), (c.b * f).clamp(0.0, 1.0), c.a)
}

pub fn alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::new(lerp(a.r, b.r, t), lerp(a.g, b.g, t), lerp(a.b, b.b, t), lerp(a.a, b.a, t))
}

fn col_u8(c: Color) -> [u8; 4] {
    [
        (c.r * 255.0).round() as u8,
        (c.g * 255.0).round() as u8,
        (c.b * 255.0).round() as u8,
        (c.a * 255.0).round() as u8,
    ]
}

pub fn vert(p: Vec2, c: Color) -> Vertex {
    Vertex { position: vec3(p.x, p.y, 0.0), uv: vec2(0.0, 0.0), color: col_u8(c), normal: Vec4::ZERO }
}

/// Fill a convex polygon with one colour as a single triangle fan.
/// Fills a star-shaped outline (every point visible from `c`) as a fan of
/// triangles from `c`. Unlike `fill_convex` the outline may have deep notches.
pub fn fill_star(c: Vec2, pts: &[Vec2], color: Color) {
    for i in 0..pts.len() {
        draw_triangle(c, pts[i], pts[(i + 1) % pts.len()], color);
    }
}

/// A jagged outline round `c`: `n` points alternating spikes and notches on an
/// `rx` by `ry` ellipse. Used for potholes and broken road surfaces.
pub fn jagged(r: &mut crate::rng::Rng, c: Vec2, rx: f32, ry: f32, n: usize) -> Vec<Vec2> {
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU + r.gauss() * 0.07;
            let jag = if i % 2 == 0 { 1.0 + r.range(0.0, 0.28) } else { 0.62 + r.range(0.0, 0.22) };
            vec2(c.x + a.cos() * rx * jag, c.y + a.sin() * ry * jag)
        })
        .collect()
}

pub fn fill_convex(points: &[Vec2], color: Color) {
    let n = points.len();
    if n < 3 {
        return;
    }
    let mut center = Vec2::ZERO;
    for p in points {
        center += *p;
    }
    center /= n as f32;
    let mut vertices = Vec::with_capacity(n + 1);
    vertices.push(vert(center, color));
    for p in points {
        vertices.push(vert(*p, color));
    }
    let mut indices = Vec::with_capacity(n * 3);
    for i in 0..n {
        indices.push(0u16);
        indices.push((1 + i) as u16);
        indices.push((1 + (i + 1) % n) as u16);
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

pub fn rrect_points(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<Vec2> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let segs = 6;
    let corners = [
        (x + w - r, y + r, -std::f32::consts::FRAC_PI_2),
        (x + w - r, y + h - r, 0.0),
        (x + r, y + h - r, std::f32::consts::FRAC_PI_2),
        (x + r, y + r, std::f32::consts::PI),
    ];
    let mut pts = Vec::with_capacity(4 * (segs + 1));
    for (cx, cy, a0) in corners {
        for i in 0..=segs {
            let a = a0 + std::f32::consts::FRAC_PI_2 * i as f32 / segs as f32;
            pts.push(vec2(cx + r * a.cos(), cy + r * a.sin()));
        }
    }
    pts
}

/// Rounded rectangle, alpha-safe.
pub fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32, color: Color) {
    fill_convex(&rrect_points(x, y, w, h, r), color);
}

/// Rounded rectangle outline drawn as a thin ring of quads.
pub fn rrect_lines(x: f32, y: f32, w: f32, h: f32, r: f32, t: f32, color: Color) {
    let outer = rrect_points(x, y, w, h, r);
    let inner = rrect_points(x + t, y + t, w - 2.0 * t, h - 2.0 * t, (r - t).max(0.0));
    let n = outer.len();
    let mut vertices = Vec::with_capacity(n * 2);
    for i in 0..n {
        vertices.push(vert(outer[i], color));
        vertices.push(vert(inner[i], color));
    }
    let mut indices = Vec::with_capacity(n * 6);
    for i in 0..n {
        let a = (2 * i) as u16;
        let b = (2 * i + 1) as u16;
        let c = (2 * ((i + 1) % n)) as u16;
        let d = (2 * ((i + 1) % n) + 1) as u16;
        indices.extend_from_slice(&[a, b, c, b, d, c]);
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// Axis-aligned rectangle with a horizontal colour gradient (left -> right).
pub fn gradient_h(x: f32, y: f32, w: f32, h: f32, c0: Color, c1: Color) {
    let vertices = vec![
        vert(vec2(x, y), c0),
        vert(vec2(x + w, y), c1),
        vert(vec2(x + w, y + h), c1),
        vert(vec2(x, y + h), c0),
    ];
    draw_mesh(&Mesh { vertices, indices: vec![0, 1, 2, 0, 2, 3], texture: None });
}

/// Axis-aligned rectangle with a vertical colour gradient (top -> bottom).
pub fn gradient_v(x: f32, y: f32, w: f32, h: f32, c0: Color, c1: Color) {
    let vertices = vec![
        vert(vec2(x, y), c0),
        vert(vec2(x + w, y), c0),
        vert(vec2(x + w, y + h), c1),
        vert(vec2(x, y + h), c1),
    ];
    draw_mesh(&Mesh { vertices, indices: vec![0, 1, 2, 0, 2, 3], texture: None });
}

/// Quadrilateral given four corners in order, one colour.
pub fn quad(p: [Vec2; 4], color: Color) {
    fill_convex(&p, color);
}

/// Soft ellipse: a few concentric ellipses fading out, for blurry stains and glows.
pub fn soft_ellipse(x: f32, y: f32, rx: f32, ry: f32, color: Color, steps: usize) {
    for i in 0..steps {
        let t = 1.0 - i as f32 / steps as f32;
        draw_ellipse(x, y, rx * t, ry * t, 0.0, alpha(color, color.a / steps as f32 * 1.6));
    }
}

pub fn fmt_time(secs: f32) -> String {
    let m = (secs / 60.0).floor() as i32;
    let s = secs - m as f32 * 60.0;
    format!("{:02}:{:04.1}", m, s)
}

// ---------------------------------------------------------------- Bomber 27

use std::cell::Cell;

thread_local! {
    static ROT: Cell<f32> = const { Cell::new(0.0) };
    static MODEL: Cell<Mat4> = const { Cell::new(Mat4::IDENTITY) };
    static LAYER: std::cell::RefCell<Option<Material>> = const { std::cell::RefCell::new(None) };
}

/// Everything is drawn with this blend. macroquad's default also blends the
/// alpha channel, which leaves see-through smudges in baked textures.
pub fn use_layer() {
    use macroquad::miniquad::{BlendFactor::*, BlendState, BlendValue, Equation, PipelineParams, ShaderSource};
    const VS: &str = "#version 100
attribute vec3 position; attribute vec2 texcoord; attribute vec4 color0;
varying lowp vec2 uv; varying lowp vec4 color;
uniform mat4 Model; uniform mat4 Projection;
void main() { gl_Position = Projection * Model * vec4(position, 1); color = color0 / 255.0; uv = texcoord; }";
    const FS: &str = "#version 100
precision mediump float;
varying lowp vec4 color; varying lowp vec2 uv; uniform sampler2D Texture;
void main() { gl_FragColor = color * texture2D(Texture, uv); }";
    LAYER.with(|l| {
        let mut l = l.borrow_mut();
        let m = l.get_or_insert_with(|| {
            load_material(ShaderSource::Glsl { vertex: VS, fragment: FS }, MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: Some(BlendState::new(Equation::Add, Value(BlendValue::SourceAlpha), OneMinusValue(BlendValue::SourceAlpha))),
                    alpha_blend: Some(BlendState::new(Equation::Add, One, OneMinusValue(BlendValue::SourceAlpha))),
                    ..Default::default()
                },
                ..Default::default()
            })
            .expect("layer material")
        });
        gl_use_material(m);
    });
}

/// Run `f` as if nothing were moved or turned. For baking a texture in the
/// middle of drawing something else.
pub fn fresh(f: impl FnOnce()) {
    let (m, r) = (MODEL.with(|m| m.replace(Mat4::IDENTITY)), ROT.with(|r| r.replace(0.0)));
    unsafe { get_internal_gl().quad_gl.push_model_matrix(m.inverse()) };
    f();
    unsafe { get_internal_gl().quad_gl.pop_model_matrix() };
    MODEL.with(|c| c.set(m));
    ROT.with(|c| c.set(r));
}

/// Direction shadows fall on the ground, in world space (sun in the north west).
pub const SUN: Vec2 = Vec2::new(0.6, 0.8);

pub fn rot(v: Vec2, a: f32) -> Vec2 {
    let (s, c) = a.sin_cos();
    vec2(v.x * c - v.y * s, v.x * s + v.y * c)
}

/// Run `f` with its drawing moved, turned and scaled. Nests.
pub fn xf(pos: Vec2, angle: f32, scale: f32, f: impl FnOnce()) {
    xf2(pos, angle, vec2(scale, scale), f)
}

pub fn xf2(pos: Vec2, angle: f32, scale: Vec2, f: impl FnOnce()) {
    let m = Mat4::from_scale_rotation_translation(vec3(scale.x, scale.y, 1.0), Quat::from_rotation_z(angle), vec3(pos.x, pos.y, 0.0));
    unsafe { get_internal_gl().quad_gl.push_model_matrix(m) };
    let old = ROT.with(|r| r.replace(r.get() + angle));
    let model = MODEL.with(|c| c.replace(c.get() * m));
    f();
    MODEL.with(|c| c.set(model));
    ROT.with(|r| r.set(old));
    unsafe { get_internal_gl().quad_gl.pop_model_matrix() };
}

/// The shadow direction in the current (possibly turned) drawing space.
pub fn sun_local() -> Vec2 {
    rot(SUN, -ROT.with(|r| r.get()))
}

/// Brightness of a slope facing `n`: lit towards the sun, dark away from it.
pub fn lit(n: Vec2) -> f32 {
    1.0 - 0.2 * n.dot(sun_local())
}

pub fn hull(pts: &[Vec2]) -> Vec<Vec2> {
    let mut p = pts.to_vec();
    p.sort_by(|a, b| (a.x, a.y).partial_cmp(&(b.x, b.y)).unwrap());
    let half = |it: &mut dyn Iterator<Item = Vec2>| {
        let mut h: Vec<Vec2> = vec![];
        for q in it {
            while h.len() >= 2 && (h[h.len() - 1] - h[h.len() - 2]).perp_dot(q - h[h.len() - 1]) <= 0.0 {
                h.pop();
            }
            h.push(q);
        }
        h.pop();
        h
    };
    let mut a = half(&mut p.iter().copied());
    a.extend(half(&mut p.iter().rev().copied()));
    a
}

/// Ground shadow of something `height` tall with this convex footprint.
pub fn cast(pts: &[Vec2], height: f32) {
    let o = sun_local() * height;
    let all: Vec<Vec2> = pts.iter().copied().chain(pts.iter().map(|p| *p + o)).collect();
    fill_convex(&hull(&all), Color::new(0.05, 0.07, 0.12, 0.36));
}

pub fn rect_pts(x: f32, y: f32, w: f32, h: f32) -> [Vec2; 4] {
    [vec2(x, y), vec2(x + w, y), vec2(x + w, y + h), vec2(x, y + h)]
}

pub fn circle_pts(c: Vec2, r: f32, n: usize) -> Vec<Vec2> {
    (0..n).map(|i| c + Vec2::from_angle(i as f32 / n as f32 * std::f32::consts::TAU) * r).collect()
}

/// Round body seen from above: `prof` is (y, half width) from nose to tail,
/// shaded like a cylinder.
pub fn body(cx: f32, prof: &[(f32, f32)], col: Color) {
    const K: usize = 12;
    let (mut v, mut ix) = (vec![], vec![]);
    for (y, hw) in prof {
        for j in 0..=K {
            let u = j as f32 / K as f32 * 2.0 - 1.0;
            let s = 0.55 + 0.6 * (1.0 - u * u).max(0.0).sqrt() - 0.05 * u;
            v.push(vert(vec2(cx + u * hw, *y), shade(col, s)));
        }
    }
    strip_indices(prof.len(), K + 1, &mut ix);
    draw_mesh(&Mesh { vertices: v, indices: ix, texture: None });
}

/// Flying surface: stations of (x, leading edge y, trailing edge y).
pub fn surf(st: &[(f32, f32, f32)], col: Color) {
    const K: usize = 8;
    let (mut v, mut ix) = (vec![], vec![]);
    for (x, le, te) in st {
        for j in 0..=K {
            let t = j as f32 / K as f32;
            let s = if t < 0.13 { 0.86 + t * 2.4 } else { 1.17 - (t - 0.13) * 0.46 };
            v.push(vert(vec2(*x, lerp(*le, *te, t)), shade(col, s)));
        }
    }
    strip_indices(st.len(), K + 1, &mut ix);
    draw_mesh(&Mesh { vertices: v, indices: ix, texture: None });
}

fn strip_indices(rows: usize, cols: usize, ix: &mut Vec<u16>) {
    for i in 0..rows - 1 {
        for j in 0..cols - 1 {
            let a = (i * cols + j) as u16;
            let b = a + cols as u16;
            ix.extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
        }
    }
}

pub fn hash2(x: i64, y: i64, seed: u64) -> f32 {
    crate::rng::Rng::from_parts(x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663), seed).f32()
}

pub fn vnoise(p: Vec2, seed: u64) -> f32 {
    let f = p.floor();
    let t = p - f;
    let t = t * t * (Vec2::splat(3.0) - 2.0 * t);
    let (x, y) = (f.x as i64, f.y as i64);
    lerp(
        lerp(hash2(x, y, seed), hash2(x + 1, y, seed), t.x),
        lerp(hash2(x, y + 1, seed), hash2(x + 1, y + 1, seed), t.x),
        t.y,
    )
}

pub fn fbm(mut p: Vec2, oct: usize, seed: u64) -> f32 {
    let (mut a, mut s, mut n) = (0.5, 0.0, 0.0);
    for i in 0..oct {
        s += a * vnoise(p, seed + i as u64);
        n += a;
        a *= 0.5;
        p = rot(p, 0.6) * 2.03;
    }
    s / n
}

pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn hex(h: u32) -> Color {
    Color::from_hex(h)
}

/// A sprite baked at high resolution, centred on its origin, nose up.
pub struct Spr {
    pub rt: RenderTarget,
    pub w: f32,
    pub h: f32,
}

pub fn bake(w: f32, h: f32, scale: f32, draw: impl FnOnce()) -> Spr {
    let rt = render_target((w * scale).ceil() as u32, (h * scale).ceil() as u32);
    rt.texture.set_filter(FilterMode::Linear);
    let cam = Camera2D { render_target: Some(rt.clone()), ..Camera2D::from_display_rect(Rect::new(-w / 2.0, -h / 2.0, w, h)) };
    push_camera_state();
    set_camera(&cam);
    clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
    use_layer();
    fresh(draw);
    pop_camera_state();
    Spr { rt, w, h }
}

impl Spr {
    pub fn draw(&self, p: Vec2, angle: f32, scale: f32, c: Color) {
        self.draw2(p, angle, vec2(scale, scale), c)
    }
    pub fn draw2(&self, p: Vec2, angle: f32, scale: Vec2, c: Color) {
        let d = vec2(self.w, self.h) * scale;
        draw_texture_ex(&self.rt.texture, p.x - d.x / 2.0, p.y - d.y / 2.0, c, DrawTextureParams { dest_size: Some(d), rotation: angle, flip_y: true, ..Default::default() });
    }
}
