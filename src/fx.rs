//! Explosions, flak, fire, smoke, tracer. Each effect is a pure function of
//! its age, so the same code draws a design still and the live game.

use crate::rng::Rng;
use crate::util::*;
use macroquad::miniquad::{BlendFactor, BlendState, Equation, PipelineParams, ShaderSource};
use macroquad::prelude::*;

const VS: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}"#;
const FS: &str = r#"#version 100
precision mediump float;
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
void main() {
    vec4 t = texture2D(Texture, uv);
    gl_FragColor = vec4(color.rgb * t.a * color.a, t.a * color.a);
}"#;

pub struct Fx {
    soft: Texture2D,
    puffs: Vec<Texture2D>,
    clouds: Vec<Texture2D>,
    add: Material,
}

fn billow(n: u16, seed: u64, freq: f32, ragged: f32) -> Texture2D {
    let den = |x: f32, y: f32| {
        let p = vec2(x, y);
        (1.0 - p.length() - (0.5 - fbm(p * freq + vec2(40.0, 40.0), 5, seed)) * ragged).max(0.0)
    };
    let mut img = Image::gen_image_color(n, n, BLANK);
    for j in 0..n {
        for i in 0..n {
            let (x, y) = (i as f32 / n as f32 * 2.0 - 1.0, j as f32 / n as f32 * 2.0 - 1.0);
            let d = den(x, y);
            if d <= 0.0 {
                continue;
            }
            // Relief lighting from the north west gives the billows body.
            let g = den(x + 0.05, y + 0.06) - den(x - 0.05, y - 0.06);
            let l = (0.80 + g * 1.5).clamp(0.45, 1.0);
            let edge = 1.0 - x.abs().max(y.abs());
            img.set_pixel(i as u32, j as u32, Color::new(l, l, l, smooth(0.0, 0.42, d) * smooth(0.0, 0.12, edge)));
        }
    }
    let t = Texture2D::from_image(&img);
    t.set_filter(FilterMode::Linear);
    t
}

impl Fx {
    pub fn new() -> Self {
        let n = 64u16;
        let mut img = Image::gen_image_color(n, n, BLANK);
        for y in 0..n {
            for x in 0..n {
                let d = (vec2(x as f32 + 0.5, y as f32 + 0.5) / 32.0 - 1.0).length();
                img.set_pixel(x as u32, y as u32, Color::new(1.0, 1.0, 1.0, smooth(0.0, 1.0, 1.0 - d)));
            }
        }
        let soft = Texture2D::from_image(&img);
        soft.set_filter(FilterMode::Linear);
        let add = load_material(
            ShaderSource::Glsl { vertex: VS, fragment: FS },
            MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: Some(BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::One)),
                    alpha_blend: Some(BlendState::new(Equation::Add, BlendFactor::Zero, BlendFactor::One)),
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .expect("additive material");
        Fx {
            soft,
            puffs: (0..5).map(|i| billow(96, 100 + i, 2.6, 1.5)).collect(),
            clouds: (0..4).map(|i| billow(256, 200 + i, 2.1, 2.0)).collect(),
            add,
        }
    }

    pub fn puff(&self, p: Vec2, r: f32, i: usize, c: Color) {
        draw_texture_ex(&self.puffs[i % 5], p.x - r, p.y - r, c, DrawTextureParams { dest_size: Some(Vec2::splat(r * 2.0)), ..Default::default() });
    }
    pub fn cloud(&self, p: Vec2, size: Vec2, i: usize, angle: f32, c: Color) {
        draw_texture_ex(&self.clouds[i % 4], p.x - size.x, p.y - size.y, c, DrawTextureParams { dest_size: Some(size * 2.0), rotation: angle, ..Default::default() });
    }
    /// Storm cloud: the same shapes, dark and heavy.
    pub fn murk(&self, p: Vec2, size: Vec2, i: usize, angle: f32, c: Color) {
        draw_texture_ex(&self.clouds[i % 4], p.x - size.x, p.y - size.y, c, DrawTextureParams { dest_size: Some(size * 2.0), rotation: angle, ..Default::default() });
    }

    /// A searchlight beam from `p`, fading along its length.
    pub fn beam(&self, p: Vec2, dir: Vec2, len: f32, c: Color) {
        let q = dir.perp();
        let far = alpha(c, 0.0);
        let v = vec![vert(p - q * 3.0, c), vert(p + q * 3.0, c), vert(p + dir * len + q * len * 0.11, far), vert(p + dir * len - q * len * 0.11, far)];
        draw_mesh(&Mesh { vertices: v, indices: vec![0, 1, 2, 0, 2, 3], texture: None });
    }

    /// A jagged fork of lightning.
    pub fn lightning(&self, p: Vec2, k: f32, seed: u64) {
        let mut r = Rng::new(seed);
        let (mut a, dir) = (p, Vec2::from_angle(r.range(0.0, 6.283)));
        for i in 0..9 {
            let b = a + dir * r.range(18.0, 34.0) + dir.perp() * r.range(-22.0, 22.0);
            draw_line(a.x, a.y, b.x, b.y, 5.0, alpha(hex(0xa9c4ff), 0.35 * k));
            draw_line(a.x, a.y, b.x, b.y, 2.0, alpha(WHITE, k));
            if i == 4 {
                let c = b + dir.perp() * 46.0 + dir * 20.0;
                draw_line(b.x, b.y, c.x, c.y, 1.4, alpha(WHITE, 0.8 * k));
            }
            a = b;
        }
        self.glow(p + dir * 110.0, 320.0, Color::new(0.55, 0.65, 1.0, 0.5 * k));
    }

    fn disc(&self, p: Vec2, r: f32, c: Color) {
        draw_texture_ex(&self.soft, p.x - r, p.y - r, c, DrawTextureParams { dest_size: Some(Vec2::splat(r * 2.0)), ..Default::default() });
    }
    /// Many glows at once, in one go for speed.
    pub fn lamps(&self, v: &[(Vec2, f32, Color)]) {
        gl_use_material(&self.add);
        for (p, r, c) in v {
            self.disc(*p, *r, *c);
        }
        use_layer();
    }

    pub fn glow(&self, p: Vec2, r: f32, c: Color) {
        gl_use_material(&self.add);
        self.disc(p, r, c);
        use_layer();
    }

    /// Fuel and metal: a fighter blowing up, or a bomb going off on something
    /// that burns. `t` runs 0..1 over the life of the blast.
    pub fn explosion(&self, p: Vec2, t: f32, size: f32, seed: u64) {
        let mut r = Rng::new(seed);
        let grow = 1.0 - (1.0 - t).powi(4);
        // Smoke first, underneath.
        for i in 0..18 {
            let d = Vec2::from_angle(r.range(0.0, 6.283)) * r.range(0.1, 0.95) * size * grow;
            let s = size * r.range(0.32, 0.62) * (0.4 + 0.8 * t);
            let a = smooth(0.0, 0.25, t) * (1.0 - smooth(0.55, 1.0, t)) * 0.85;
            let k = r.range(0.16, 0.36);
            self.puff(p + d, s, i, Color::new(k * 1.05, k, k * 0.95, a));
        }
        // Fire lobes cooling from white through orange to dull red.
        let heat = 1.0 - smooth(0.1, 0.62, t);
        for i in 0..14 {
            let d = Vec2::from_angle(r.range(0.0, 6.283)) * r.range(0.0, 0.66) * size * grow;
            let s = size * r.range(0.25, 0.5) * (0.35 + 0.9 * grow);
            let c = mix(hex(0xb5290c), hex(0xffa62b), heat * r.range(0.6, 1.0));
            self.puff(p + d, s * (0.5 + 0.5 * heat), i, alpha(c, heat.sqrt() * 0.95));
        }
        gl_use_material(&self.add);
        self.disc(p, size * 1.5, Color::new(1.0, 0.45, 0.12, heat * 0.55));
        self.disc(p, size * 0.75 * (1.0 - t), Color::new(1.0, 0.9, 0.6, heat));
        use_layer();
        // Shock ring, then debris on streaks.
        if t < 0.4 {
            let k = t / 0.4;
            draw_circle_lines(p.x, p.y, size * (0.5 + 1.4 * k), 2.5 * (1.0 - k) + 0.5, alpha(hex(0xfff0d0), (1.0 - k) * 0.7));
        }
        for _ in 0..16 {
            let v = Vec2::from_angle(r.range(0.0, 6.283));
            let q = p + v * size * r.range(0.8, 2.0) * grow;
            let a = 1.0 - smooth(0.55, 0.95, t);
            draw_line(q.x, q.y, q.x - v.x * 9.0 * (1.0 - t), q.y - v.y * 9.0 * (1.0 - t), 1.6, alpha(hex(0xffb650), a * heat));
            let s = r.range(1.2, 3.2);
            draw_poly(q.x, q.y, 3, s, r.range(0.0, 360.0) + t * 500.0, alpha(hex(0x2a2826), a));
        }
    }

    /// Bomb on the ground: a skirt of thrown earth round the explosion.
    pub fn ground_blast(&self, p: Vec2, t: f32, size: f32, seed: u64) {
        let mut r = Rng::new(seed ^ 77);
        let grow = 1.0 - (1.0 - t).powi(3);
        for i in 0..22 {
            let a = i as f32 / 22.0 * 6.283 + r.range(-0.1, 0.1);
            let q = p + Vec2::from_angle(a) * size * (0.4 + 1.1 * grow) * r.range(0.85, 1.1);
            self.puff(q, size * r.range(0.2, 0.36) * (0.5 + grow), i, alpha(hex(0xb39d78), 0.6 * (1.0 - smooth(0.45, 1.0, t))));
        }
        self.explosion(p, t, size, seed);
    }

    /// Heavy flak: a hard orange star for an instant, then the black puff
    /// that hangs in the sky and thins out.
    pub fn flak(&self, p: Vec2, t: f32, size: f32, seed: u64) {
        let mut r = Rng::new(seed);
        let grow = 0.55 + 0.45 * smooth(0.0, 0.3, t) + 0.25 * t;
        let a = smooth(0.0, 0.05, t) * (1.0 - smooth(0.45, 1.0, t));
        for i in 0..9 {
            let d = Vec2::from_angle(r.range(0.0, 6.283)) * r.range(0.0, 0.62) * size * grow;
            let k = r.range(0.13, 0.27);
            self.puff(p + d, size * r.range(0.45, 0.7) * grow, i, Color::new(k, k, k * 1.08, a * 0.92));
        }
        if t < 0.16 {
            let k = 1.0 - t / 0.16;
            let n = 18;
            for (s, c) in [(1.15, hex(0xff7a1c)), (0.72, hex(0xffe08a))] {
                let pts: Vec<Vec2> = (0..n).map(|i| p + Vec2::from_angle(i as f32 / n as f32 * 6.283) * size * s * if i % 2 == 0 { r.range(0.7, 1.15) } else { 0.38 }).collect();
                fill_star(p, &pts, alpha(c, k));
            }
            self.glow(p, size * 2.2, Color::new(1.0, 0.5, 0.15, 0.6 * k));
        }
        for _ in 0..8 {
            let v = Vec2::from_angle(r.range(0.0, 6.283));
            let q = p + v * size * (0.5 + 2.2 * t.sqrt()) * r.range(0.7, 1.0);
            draw_line(q.x, q.y, q.x + v.x * 5.0, q.y + v.y * 5.0, 1.2, alpha(hex(0xffc070), (1.0 - t * 2.6).max(0.0)));
        }
    }

    /// Fire streaming along `dir`, flickering with time.
    pub fn flame(&self, p: Vec2, dir: Vec2, len: f32, w: f32, time: f32) {
        for i in 0..16 {
            let k = ((i as f32 / 16.0) + time * 1.7).fract();
            let side = dir.perp() * ((i as f32 * 2.4 + time * 6.0).sin() * w * 0.4 * k);
            let c = mix(hex(0xffc84a), hex(0xc2300c), k);
            self.puff(p + dir * len * k + side, w * (0.45 + 0.65 * k), i, alpha(c, (1.0 - k) * 0.9));
        }
        self.glow(p + dir * len * 0.2, w * 2.2, Color::new(1.0, 0.5, 0.15, 0.45));
    }

    pub fn smoke(&self, p: Vec2, dir: Vec2, len: f32, w: f32, time: f32, dark: f32) {
        for i in 0..26 {
            let k = ((i as f32 / 26.0) + time * 0.5).fract();
            let side = dir.perp() * ((i as f32 * 1.7).sin() * w * (0.2 + 0.9 * k));
            let g = lerp(0.72, 0.14, dark) + 0.1 * k;
            self.puff(p + dir * len * k + side, w * (0.35 + 1.1 * k), i, Color::new(g, g, g, (1.0 - k).powf(1.3) * 0.75));
        }
    }

    pub fn muzzle(&self, p: Vec2, dir: Vec2, s: f32) {
        let q = dir.perp();
        fill_star(p, &[p - q * s * 0.3, p + dir * s * 0.5 - q * s * 0.42, p + dir * s * 0.55 - q * s * 0.12, p + dir * s * 1.5, p + dir * s * 0.55 + q * s * 0.12, p + dir * s * 0.5 + q * s * 0.42, p + q * s * 0.3], hex(0xffd873));
        self.glow(p + dir * s * 0.4, s * 1.7, Color::new(1.0, 0.65, 0.2, 0.7));
    }

    pub fn tracer(&self, p: Vec2, dir: Vec2, c: Color) {
        let b = p + dir * 18.0;
        draw_line(p.x, p.y, b.x, b.y, 3.6, alpha(c, 0.35));
        draw_line(p.x, p.y, b.x, b.y, 1.7, mix(c, WHITE, 0.55));
    }

    /// Bullets striking metal.
    pub fn sparks(&self, p: Vec2, s: f32, seed: u64) {
        let mut r = Rng::new(seed);
        for _ in 0..10 {
            let v = Vec2::from_angle(r.range(0.0, 6.283));
            let (a, b) = (p + v * s * 0.2, p + v * s * r.range(0.6, 1.4));
            draw_line(a.x, a.y, b.x, b.y, 1.3, hex(0xffdf8e));
        }
        self.glow(p, s * 1.2, Color::new(1.0, 0.75, 0.35, 0.8));
    }
}

/// Scorched earth and a pit. Baked into the ground where a bomb landed.
pub fn crater(p: Vec2, r: f32, seed: u64) {
    let mut g = Rng::new(seed);
    soft_ellipse(p.x, p.y, r * 2.1, r * 2.0, Color::new(0.1, 0.08, 0.06, 0.6), 7);
    let j: Vec<Vec2> = (0..26).map(|i| p + Vec2::from_angle(i as f32 / 26.0 * 6.2832) * r * g.range(0.94, 1.14)).collect();
    fill_star(p, &j, hex(0x75614a));
    let o = sun_local();
    draw_circle(p.x, p.y, r * 0.82, hex(0x5a4732));
    draw_circle(p.x - o.x * r * 0.12, p.y - o.y * r * 0.12, r * 0.64, hex(0x2c231a));
    for _ in 0..16 {
        let q = p + Vec2::from_angle(g.range(0.0, 6.283)) * r * g.range(1.0, 2.1);
        draw_circle(q.x, q.y, g.range(0.8, 2.4), hex(0x5a4732));
    }
}
