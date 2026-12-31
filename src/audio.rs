//! Every sound is synthesised at start-up. Music plays on the landing page
//! only. Engines stay under the guns; bombs are the loudest thing.

use crate::game::Ev;
use crate::rng::Rng;
use macroquad::audio::*;
use std::f32::consts::TAU;

const SR: f32 = 44100.0;
const ENGINE: f32 = 0.11;
/// A fighter right beside us.
const FIGHTER: f32 = 0.26;
const CRASH: f32 = 0.24;
const MUSIC: f32 = 0.38;
const FRONT: f32 = 0.7;
const REAR: f32 = 0.7;

fn wav(s: &[f32]) -> Vec<u8> {
    let n = s.len() as u32 * 2;
    let mut o = Vec::with_capacity(44 + n as usize);
    o.extend_from_slice(b"RIFF");
    o.extend_from_slice(&(36 + n).to_le_bytes());
    o.extend_from_slice(b"WAVEfmt ");
    o.extend_from_slice(&16u32.to_le_bytes());
    o.extend_from_slice(&1u16.to_le_bytes());
    o.extend_from_slice(&1u16.to_le_bytes());
    o.extend_from_slice(&(SR as u32).to_le_bytes());
    o.extend_from_slice(&(SR as u32 * 2).to_le_bytes());
    o.extend_from_slice(&2u16.to_le_bytes());
    o.extend_from_slice(&16u16.to_le_bytes());
    o.extend_from_slice(b"data");
    o.extend_from_slice(&n.to_le_bytes());
    for v in s {
        o.extend_from_slice(&((v.clamp(-1.0, 1.0) * 32000.0) as i16).to_le_bytes());
    }
    o
}

/// One-pole low-pass; subtract its output from the input for a high-pass.
struct Lp(f32);
impl Lp {
    fn run(&mut self, x: f32, hz: f32) -> f32 {
        self.0 += (1.0 - (-TAU * hz / SR).exp()) * (x - self.0);
        self.0
    }
}

fn render(secs: f32, seed: u64, mut f: impl FnMut(f32, f32) -> f32) -> Vec<f32> {
    let mut r = Rng::new(seed);
    let mut v: Vec<f32> = (0..(secs * SR) as usize).map(|i| f(i as f32 / SR, r.f32() * 2.0 - 1.0)).collect();
    let m = v.iter().fold(1e-5f32, |a, b| a.max(b.abs()));
    v.iter_mut().for_each(|s| *s *= 0.95 / m);
    v
}

/// Blend the tail into the head so a loop has no click.
fn seamless(mut v: Vec<f32>, fade: f32) -> Vec<f32> {
    let n = (fade * SR) as usize;
    let l = v.len() - n;
    for i in 0..n {
        let k = i as f32 / n as f32;
        v[i] = v[i] * k.sqrt() + v[l + i] * (1.0 - k).sqrt();
    }
    v.truncate(l);
    v
}

/// Four radial engines slightly out of step, which gives the slow beat.
fn engines(base: f32) -> Vec<f32> {
    let (mut a, mut b) = (Lp(0.0), Lp(0.0));
    seamless(render(4.5, 1, |t, n| {
        let mut s = 0.0;
        for d in [0.0, 0.5, -0.5, 1.0] {
            let f = base + d;
            for (h, g) in [(1.0, 1.0), (2.0, 0.6), (3.0, 0.32), (4.0, 0.2)] {
                s += (TAU * f * h * t).sin() * g;
            }
        }
        a.run(s * 0.2, 420.0) + b.run(n, 260.0) * 0.5
    }), 0.5)
}

/// One hard-worked fighter engine: a buzzing snarl over a low growl.
fn fighter(f: f32) -> Vec<f32> {
    let (mut a, mut b) = (Lp(0.0), Lp(0.0));
    seamless(render(2.4, 13, |t, n| {
        let saw = |f: f32| 2.0 * (f * t).fract() - 1.0;
        let s = saw(f) + 0.7 * saw(f * 1.007) + 0.5 * saw(f * 0.5);
        a.run(s, 900.0) * (0.85 + 0.15 * (TAU * 19.0 * t).sin()) + b.run(n, 700.0) * 0.5
    }), 0.4)
}

const BPM: f32 = 132.0;

/// The landing page tune: sixteen bars of D minor for an 80s sound chip,
/// with a marching snare.
fn music() -> Vec<f32> {
    const CHORDS: [[i32; 3]; 16] = {
        const DM: [i32; 3] = [50, 53, 57];
        const BB: [i32; 3] = [46, 50, 53];
        const C: [i32; 3] = [48, 52, 55];
        const A: [i32; 3] = [45, 49, 52];
        const F: [i32; 3] = [53, 57, 60];
        const GM: [i32; 3] = [55, 58, 62];
        [DM, DM, BB, C, DM, DM, BB, A, F, C, GM, DM, BB, C, A, A]
    };
    // (length in eighths, note), eight eighths to a bar.
    const LEAD: [(usize, i32); 52] = [
        (3, 74), (1, 74), (2, 69), (2, 74), (3, 77), (1, 76), (4, 74),
        (3, 74), (1, 72), (2, 70), (2, 74), (3, 76), (1, 77), (4, 79),
        (3, 81), (1, 79), (2, 77), (2, 76), (3, 77), (1, 76), (4, 74),
        (2, 70), (2, 74), (2, 77), (2, 74), (4, 76), (4, 73),
        (3, 81), (1, 77), (2, 72), (2, 77), (3, 79), (1, 76), (4, 72),
        (3, 82), (1, 81), (2, 79), (2, 74), (4, 81), (4, 77),
        (2, 77), (2, 79), (2, 81), (2, 82), (3, 79), (1, 81), (2, 82), (2, 84),
        (6, 81), (2, 79), (4, 76), (4, 73),
    ];
    let six = 60.0 / BPM / 4.0;
    let total = (six * 256.0 * SR) as usize;
    let mut out = vec![0.0f32; total];
    let hz = |m: i32| 440.0 * 2f32.powf((m - 69) as f32 / 12.0);
    // Tails that run past the end wrap to the start, so the loop is seamless.
    let mut add = |at: f32, secs: f32, f: &mut dyn FnMut(f32) -> f32| {
        let s = (at * SR) as usize;
        for i in 0..(secs * SR) as usize {
            let t = i as f32 / SR;
            out[(s + i) % total] += f(t) * (t / 0.003).min(1.0) * ((secs - t) / 0.01).clamp(0.0, 1.0);
        }
    };
    let pulse = |ph: f32, d: f32| if ph.fract() < d { 1.0 } else { -1.0 };
    let tri = |ph: f32| 4.0 * (ph.fract() - 0.5).abs() - 1.0;
    let mut step = 0;
    for (len, note) in LEAD {
        let secs = len as f32 * six * 2.0;
        for (delay, gain) in [(0.0, 0.17), (six * 3.0, 0.045)] {
            add(step as f32 * six * 2.0 + delay, secs * 0.94, &mut |t| {
                // Vibrato creeps in on held notes.
                let ph = hz(note) * t + 0.0035 * hz(note) / 5.5 * (t * 3.0).min(1.0) * (TAU * 5.5 * t).sin();
                pulse(ph, 0.25) * gain * (0.55 + 0.45 * (-t * 5.0).exp())
            });
        }
        step += len;
    }
    let mut r = Rng::new(27);
    for s in 0..256 {
        let (bar, k, at) = (s / 16, s % 16, s as f32 * six);
        let c = CHORDS[bar];
        let arp = hz(c[[0, 1, 2, 1][s % 4]] + 12);
        add(at, six * 0.8, &mut |t| pulse(arp * t, 0.5) * 0.05 * (-t * 14.0).exp());
        if k % 2 == 0 {
            let f = hz(c[0] - 12 + if k % 4 == 2 { 12 } else { 0 });
            add(at, six * 1.8, &mut |t| tri(f * t) * 0.30 * (-t * 4.0).exp());
        }
        if k % 8 == 0 || k == 10 {
            add(at, 0.16, &mut |t| (TAU * (48.0 * t + 6.0 * (1.0 - (-t * 30.0).exp()))).sin() * 0.42 * (-t * 16.0).exp());
        }
        // Snare: backbeat, ghost notes between, and a roll into every fourth bar.
        let roll = bar % 4 == 3 && k >= 10;
        let g = if k % 8 == 4 { 0.20 } else if roll { 0.05 + 0.02 * (k - 10) as f32 } else if [3, 6, 7, 14, 15].contains(&k) { 0.045 } else { 0.0 };
        if g > 0.0 {
            add(at, 0.13, &mut |t| ((r.f32() * 2.0 - 1.0) * 0.8 + (TAU * 190.0 * t).sin() * 0.4) * g * (-t * 28.0).exp());
        }
    }
    let m = out.iter().fold(1e-5f32, |a, b| a.max(b.abs()));
    out.iter_mut().for_each(|s| *s *= 0.9 / m);
    out
}

/// A belt of rounds as a loop: crack, thump and rattle for each.
fn gun(rate: f32, thump: f32, bright: f32) -> Vec<f32> {
    let n = (rate * 0.8).round();
    let (mut a, mut b) = (Lp(0.0), Lp(0.0));
    render(n / rate, 2, |t, x| {
        let u = (t * rate).fract() / rate;
        let hi = x - a.run(x, 900.0);
        (hi * (-u * 85.0).exp() * bright + b.run(x, 1400.0) * (-u * 48.0).exp() * 1.4 + (TAU * thump * u * (1.0 - u * 3.0)).sin() * (-u * 38.0).exp() * 0.9).tanh()
    })
}

fn blast(secs: f32, low: f32, crack: f32, rumble: f32) -> Vec<f32> {
    let (mut a, mut b, mut c) = (Lp(0.0), Lp(0.0), Lp(0.0));
    render(secs, 3, |t, x| {
        let sub = (TAU * (low * t + low * 0.35 * (1.0 - (-t * 9.0).exp()))).sin() * (-t * 4.2 / secs.max(0.6)).exp();
        let body = a.run(x, 1900.0 * (-t * 3.5).exp() + 140.0) * (-t * 3.4 / secs).exp() * 3.0;
        let tail = b.run(x, 170.0) * (-t * 2.2 / secs).exp() * rumble * 5.0;
        let snap = (x - c.run(x, 1500.0)) * (-t * 42.0).exp() * crack;
        ((sub * 1.3 + body + tail + snap) * 1.2).tanh() * ((secs - t) / 0.25).min(1.0)
    })
}

struct Loop {
    s: Sound,
    v: f32,
}

pub struct Audio {
    engine: [Loop; 2],
    /// The same fighter engine coming towards us and going away.
    fighter: [Loop; 2],
    music: Loop,
    front: Loop,
    rear: Loop,
    one: Vec<Sound>,
    pub muted: bool,
}

#[derive(Clone, Copy)]
enum S {
    Bomb,
    Boom,
    Flak,
    FlakGun,
    Whistle,
    Enemy,
    HitUs,
    HitThem,
    Whoosh,
    Crate,
    Escort,
    Empty,
    Gear,
    Click,
    Thunder,
}

impl Audio {
    pub async fn new() -> Self {
        async fn load(v: Vec<f32>) -> Sound {
            load_sound_from_bytes(&wav(&v)).await.expect("sound")
        }
        async fn looped(v: Vec<f32>) -> Loop {
            let s = load(v).await;
            play_sound(&s, PlaySoundParams { looped: true, volume: 0.0 });
            Loop { s, v: 0.0 }
        }
        let (mut a, mut b, mut c, mut d) = (Lp(0.0), Lp(0.0), Lp(0.0), Lp(0.0));
        let tone = |f: f32, t: f32, at: f32, k: f32| if t < at { 0.0 } else { (TAU * f * (t - at)).sin() * (-(t - at) * k).exp() };
        // Same order as `S`.
        let v = vec![
            blast(2.6, 38.0, 1.0, 1.0),
            blast(1.5, 55.0, 1.2, 0.6),
            blast(0.7, 72.0, 1.4, 0.3),
            blast(0.45, 95.0, 1.6, 0.1),
            render(1.3, 4, |t, x| {
                let f = 1500.0 - 520.0 * t;
                ((TAU * f * t).sin() * 0.7 + a.run(x, 2200.0) * 0.5) * (t / 0.3).min(1.0) * ((1.3 - t) / 0.08).min(1.0)
            }),
            {
                let mut g = gun(9.0, 130.0, 0.6);
                let n = g.len();
                for (i, s) in g.iter_mut().enumerate() {
                    *s *= ((n - i) as f32 / 9000.0).min(1.0);
                }
                g
            },
            render(0.16, 5, |t, x| (x - b.run(x, 1800.0)) * (-t * 60.0).exp() + tone(410.0, t, 0.0, 45.0) + tone(1130.0, t, 0.0, 55.0) * 0.5),
            render(0.12, 6, |t, x| (x - c.run(x, 2600.0)) * (-t * 75.0).exp() + tone(900.0, t, 0.0, 70.0) * 0.5),
            render(1.5, 7, |t, x| {
                let e = (-((t - 0.6) * 3.6).powi(2)).exp();
                let f = 118.0 - 34.0 * ((t - 0.6) * 5.0).tanh();
                (d.run(x, 700.0) * 0.9 + (TAU * f * t).sin() * 0.35 + (TAU * f * 2.0 * t).sin() * 0.2) * e
            }),
            render(0.5, 8, |t, _| tone(660.0, t, 0.0, 9.0) + tone(990.0, t, 0.09, 9.0)),
            render(0.9, 9, |t, _| tone(523.0, t, 0.0, 6.0) + tone(659.0, t, 0.12, 6.0) + tone(784.0, t, 0.24, 6.0)),
            render(0.06, 10, |t, x| x * (-t * 160.0).exp()),
            render(0.5, 11, |t, x| x * 0.2 * (-t * 12.0).exp() + tone(85.0, t, 0.0, 14.0) + tone(70.0, t, 0.22, 16.0)),
            render(0.05, 12, |t, x| x * 0.3 * (-t * 200.0).exp() + tone(1200.0, t, 0.0, 110.0)),
            blast(3.0, 30.0, 0.5, 2.2),
        ];
        let mut one = vec![];
        for s in v {
            one.push(load(s).await);
        }
        Audio {
            engine: [looped(engines(47.0)).await, looped(engines(61.0)).await],
            fighter: [looped(fighter(112.0)).await, looped(fighter(88.0)).await],
            music: looped(music()).await,
            front: looped(gun(11.0, 95.0, 0.9)).await,
            rear: looped(gun(9.0, 125.0, 0.7)).await,
            one,
            muted: false,
        }
    }

    fn hit(&self, s: S, v: f32) {
        if !self.muted && v > 0.01 {
            play_sound(&self.one[s as usize], PlaySoundParams { looped: false, volume: v.min(1.0) });
        }
    }

    pub fn click(&self) {
        self.hit(S::Click, 0.3);
    }

    pub fn events(&self, ev: &[Ev]) {
        // Many bullets can land in one frame; one clang is enough.
        let mut struck = false;
        for e in ev {
            match *e {
                Ev::LiftOff => self.hit(S::Gear, 0.35),
                Ev::BombAway => self.hit(S::Whistle, 0.28),
                Ev::Blast { .. } => self.hit(S::Bomb, 1.0),
                Ev::Boom(n) => self.hit(S::Boom, CRASH * (0.35 + 0.65 * n)),
                Ev::FlakShot(n) => self.hit(S::FlakGun, 0.22 * n),
                Ev::FlakBurst(n) => self.hit(S::Flak, 0.5 * n * n),
                Ev::EnemyGuns(n) => self.hit(S::Enemy, 0.38 * n),
                Ev::HitUs if !struck => {
                    struck = true;
                    self.hit(S::HitUs, 0.4)
                }
                Ev::HitThem if !struck => {
                    struck = true;
                    self.hit(S::HitThem, 0.25)
                }
                Ev::HitUs | Ev::HitThem => {}
                Ev::Whoosh => self.hit(S::Whoosh, 0.3),
                Ev::Crate => self.hit(S::Crate, 0.4),
                Ev::Escorts => self.hit(S::Escort, 0.35),
                Ev::Thunder => self.hit(S::Thunder, 0.4),
                Ev::Empty => self.hit(S::Empty, 0.35),
            }
        }
    }

    /// `power` 0..1 sets the engine note; `level` fades the engines out.
    /// `others` is how near the closest aircraft is (0..1) and how fast it is
    /// closing (above 0) or leaving, which shifts the note as it goes by.
    #[allow(clippy::too_many_arguments)]
    pub fn update(&mut self, dt: f32, level: f32, power: f32, others: (f32, f32), front: bool, rear: bool, menu: bool) {
        if menu && self.music.v < 0.002 {
            // Back on the landing page: start the tune from the top.
            stop_sound(&self.music.s);
            play_sound(&self.music.s, PlaySoundParams { looped: true, volume: 0.0 });
        }
        let m = if self.muted { 0.0 } else { 1.0 };
        let k = |l: &mut Loop, to: f32, rate: f32| {
            l.v += (to * m - l.v) * (dt * rate).min(1.0);
            set_sound_volume(&l.s, l.v);
        };
        k(&mut self.engine[0], ENGINE * level * (1.0 - power).max(0.0).sqrt(), 3.0);
        k(&mut self.engine[1], ENGINE * level * power.sqrt(), 3.0);
        let closing = (others.1 * 0.5 + 0.5).clamp(0.0, 1.0);
        k(&mut self.fighter[0], FIGHTER * others.0 * closing.sqrt(), 6.0);
        k(&mut self.fighter[1], FIGHTER * others.0 * (1.0 - closing).sqrt(), 6.0);
        k(&mut self.music, if menu { MUSIC } else { 0.0 }, if menu { 3.0 } else { 5.0 });
        k(&mut self.front, if front { FRONT } else { 0.0 }, 45.0);
        k(&mut self.rear, if rear { REAR } else { 0.0 }, 45.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loudness(v: &[f32], volume: f32) -> f32 {
        // The loudest tenth of a second, which is what the ear notices.
        v.chunks(SR as usize / 10).map(|c| (c.iter().map(|s| s * s).sum::<f32>() / c.len() as f32).sqrt()).fold(0.0, f32::max) * volume
    }

    #[test]
    fn tune_fills_its_loop_and_joins_up() {
        let m = music();
        assert!((m.len() as f32 / SR - 16.0 * 4.0 * 60.0 / BPM).abs() < 0.01);
        assert!((m[0] - m[m.len() - 1]).abs() < 0.2);
        // No bar falls silent.
        assert!(m.chunks(m.len() / 16).take(16).all(|b| loudness(b, 1.0) > 0.05));
    }

    #[test]
    fn engines_are_soft_and_guns_and_bombs_are_loud() {
        let engine = loudness(&engines(61.0), ENGINE);
        let (front, rear) = (loudness(&gun(11.0, 95.0, 0.9), FRONT), loudness(&gun(9.0, 125.0, 0.7), REAR));
        let bomb = loudness(&blast(2.6, 38.0, 1.0, 1.0), 1.0);
        let foe = loudness(&fighter(112.0), FIGHTER);
        let crash = loudness(&blast(1.5, 55.0, 1.2, 0.6), CRASH);
        println!("engine {engine:.3} fighter {foe:.3} front {front:.3} rear {rear:.3} crash {crash:.3} bomb {bomb:.3}");
        assert!(foe > engine && foe < front, "fighters are heard over our engines, under our guns");
        assert!(crash < front, "a crash should not drown the guns");
        assert!(front > engine * 2.0 && rear > engine * 2.0);
        assert!(bomb > front && bomb > engine * 6.0);
    }
}
