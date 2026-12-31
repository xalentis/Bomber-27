//! The rules: flying, fighting, flak, bombs, winning and losing. What is on
//! the map comes from `level`. Nothing here draws or makes a sound, so tests
//! can fly whole missions.

use crate::build::{breach, ruined, wrecked, Item, Look};
use crate::level::{Level, Prey};
use crate::rng::Rng;
use crate::util::*;
use crate::world::Path;
use macroquad::prelude::*;

/// Extra bombs won along the way can take the load above five.
const MAX_BOMBS: usize = 7;
/// Each flak gun covers this far, and no further. The ground shows it.
pub const FLAK_REACH: f32 = 310.0;
/// Reach and arc of the nose guns against things on the ground.
const STRAFE: (f32, f32) = (440.0, 0.95);

pub const BOMBS: usize = 5;
/// Seconds of fuel at cruising speed. With the most fuel that can be picked
/// up at the most frugal speed, a flight still ends inside ten minutes.
const TANK: f32 = 350.0;
const FUEL_CRATE: f32 = 0.2;
const MAX_FUEL_CRATES: u32 = 2;
const PX_PER_MPH: f32 = 0.75;
const CRUISE: f32 = 190.0;
const LIFT_OFF: f32 = 110.0;
/// Tightest turn, radians a second: a full circle in under six seconds.
const TURN: f32 = 1.1;
/// The armoured train at full steam, pixels a second.
const TRAIN: f32 = 58.0;
const FALL: f32 = 1.3;
/// A bomb reaches this far.
const BLAST: f32 = 88.0;
const SHELL: f32 = 1.15;
/// Fighters open fire, and the turret answers, only where both can be seen:
/// the screen ends about 310 behind us.
const SIGHT: f32 = 310.0;
const REAR_REACH: f32 = 240.0;
const FRONT_REACH: f32 = 560.0;
/// How far each gun swings either side. Between them they cover all round.
const FRONT_ARC: f32 = 1.6;
const REAR_ARC: f32 = 1.8;
pub const FRONT_MAX: u32 = 600;
pub const REAR_MAX: u32 = 450;

pub fn dir(h: f32) -> Vec2 {
    vec2(h.sin(), -h.cos())
}
pub fn bearing(v: Vec2) -> f32 {
    v.x.atan2(-v.y)
}
pub fn wrap(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

#[derive(Default, Clone, Copy)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub front: bool,
    pub rear: bool,
    pub bomb: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum End {
    Won,
    ShotDown,
    NoFuel,
    NoBombs,
    /// The train reached its tunnel.
    Escaped,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Runway,
    Flying,
    Falling(End, f32),
    Done(End),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Falke,
    Dorn,
    Zwilling,
    /// Red nose. Dodges, runs when hurt, and comes back for the last fight.
    Ace,
    Escort,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    Truck,
    Loco,
    Wagon(usize),
    Tank,
    Parked,
    Barge,
    /// Carries a flak gun round the lake.
    Gunboat,
    /// Lays smoke over the target.
    Smoker,
    /// Part of the armoured train.
    Car(Car),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Car {
    Engine,
    Flak,
    Armour,
    Shells,
    Fuel,
}

impl Car {
    fn hp(self) -> f32 {
        match self { Car::Engine => 11.0, Car::Armour => 10.0, Car::Flak => 8.0, _ => 5.0 }
    }
    /// What losing it is worth towards wrecking the train.
    fn value(self) -> f32 {
        match self { Car::Engine => 3.0, Car::Armour | Car::Flak => 2.0, _ => 1.0 }
    }
    /// How much one bullet does. Only bombs really hurt armour.
    fn bullet(self) -> f32 {
        match self { Car::Engine => 0.05, Car::Armour => 0.04, Car::Flak => 0.15, _ => 0.12 }
    }
}

/// Something on the ground worth shooting up.
pub struct Site {
    pub what: What,
    pub pos: Vec2,
    pub heading: f32,
    pub dead: bool,
    /// Took off, so there is nothing left to draw.
    pub flown: bool,
    hp: f32,
    pub vel: Vec2,
    group: usize,
    /// Which line it runs along, and how far along it is.
    track: Option<(usize, f32)>,
    /// Set when mortally hit; it goes up when this runs out.
    fuse: Option<f32>,
}

impl Site {
    pub fn new(what: What, pos: Vec2, heading: f32, group: usize, track: Option<(usize, f32)>) -> Self {
        let hp = match what { What::Truck => 3.0, What::Loco => 11.0, What::Wagon(_) => 5.0, What::Tank => 5.0, What::Parked => 4.0, What::Barge => 6.0, What::Gunboat => 9.0, What::Smoker => 5.0, What::Car(c) => c.hp() };
        Site { what, pos, heading, dead: false, flown: false, hp, vel: Vec2::ZERO, group, track, fuse: None }
    }
    fn car(&self) -> Option<Car> {
        if let What::Car(c) = self.what { Some(c) } else { None }
    }
}

pub struct Storm {
    pub pos: Vec2,
    pub r: f32,
}

pub struct Balloon {
    pub pos: Vec2,
    pub alive: bool,
    hp: f32,
}

pub struct Plane {
    pub kind: Kind,
    pub pos: Vec2,
    pub heading: f32,
    pub hp: f32,
    /// Seconds spent going down in flames; 0 while still flying.
    pub dying: f32,
    age: f32,
    away: f32,
    out: f32,
    burst: i32,
    cool: f32,
    slot: f32,
    whoosh: bool,
    pub vel: Vec2,
    /// Breaking off for good.
    flee: bool,
}

#[derive(Clone, Copy)]
pub struct Shot {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub ours: bool,
    pub player: bool,
    /// Aimed at the ground, so it passes under aircraft.
    low: bool,
    dmg: f32,
}

pub struct Bomb {
    from: Vec2,
    carry: Vec2,
    pub t: f32,
    pub heading: f32,
}

impl Bomb {
    pub fn pos(&self) -> Vec2 {
        let u = 1.0 - (self.t / FALL).min(1.0);
        self.from + self.carry * (1.0 - u * u)
    }
    pub fn depth(&self) -> f32 {
        (self.t / FALL).min(1.0)
    }
}

pub struct Gun {
    pub pos: Vec2,
    pub alive: bool,
    pub aim: f32,
    pub flash: f32,
    cool: f32,
    /// We are inside its ring.
    pub hot: bool,
    /// The site it rides on, if it is on a train or a boat.
    pub car: Option<usize>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Fx {
    Boom,
    Ground,
    Flak,
    Sparks,
    Smoke,
}

pub struct Effect {
    pub fx: Fx,
    pub pos: Vec2,
    pub age: f32,
    pub dur: f32,
    pub size: f32,
    pub seed: u64,
}

pub struct Crate {
    pub pos: Vec2,
    pub kind: usize,
    pub life: f32,
}

/// Things the sound and the ground need to hear about.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev {
    LiftOff,
    BombAway,
    Blast { pos: Vec2, yard: Option<Vec2> },
    Boom(f32),
    FlakShot(f32),
    FlakBurst(f32),
    EnemyGuns(f32),
    HitUs,
    HitThem,
    Whoosh,
    Crate,
    Escorts,
    Thunder,
    Empty,
}

pub struct Game {
    pub level: Level,
    pub phase: Phase,
    pub pos: Vec2,
    pub heading: f32,
    pub turn: i32,
    pub bank: f32,
    pub mph: f32,
    pub want: f32,
    /// 0 on the ground, 1 at bombing height.
    pub alt: f32,
    pub fuel: f32,
    pub hull: f32,
    pub front: u32,
    pub rear: u32,
    pub bombs: usize,
    pub falling: Vec<Bomb>,
    pub shots: Vec<Shot>,
    pub foes: Vec<Plane>,
    pub escorts: Vec<Plane>,
    pub guns: Vec<Gun>,
    shells: Vec<(Vec2, f32)>,
    pub crates: Vec<Crate>,
    pub effects: Vec<Effect>,
    /// Places left burning, with how big the fire is.
    pub fires: Vec<(Vec2, f32)>,
    pub hits: Vec<Vec2>,
    items: Vec<Item>,
    /// The smoke screen: which site lays it, where it hangs, how thick (0..1).
    pub haze: Vec<(usize, Vec2, f32)>,
    scrambled: bool,
    /// What the wind is doing to us, pixels a second.
    pub wind: Vec2,
    pub wrecked: f32,
    pub time: f32,
    pub air_time: f32,
    pub kills: u32,
    pub flak_kills: u32,
    pub on_target: u32,
    pub message: Option<(&'static str, f32)>,
    pub events: Vec<Ev>,
    pub shake: f32,
    pub front_on: bool,
    pub rear_on: bool,
    pub rear_aim: f32,
    pub front_aim: f32,
    pub won: Option<f32>,
    /// When to call the escort, if this flight gets one at all.
    pub escort_at: Option<f32>,
    escort_left: f32,
    rng: Rng,
    front_cool: f32,
    rear_cool: f32,
    wave: usize,
    wave_clock: f32,
    crate_clock: f32,
    fuel_crates: u32,
    warned: bool,
    egress: bool,
    tracks: Vec<Path>,
    pub sites: Vec<Site>,
    pub storms: Vec<Storm>,
    pub balloons: Vec<Balloon>,
    /// Inside a storm cloud, where nobody can see us.
    pub hidden: bool,
    /// Lightning, fading from 1.
    pub bolt: f32,
    pub dropped: usize,
    pub ground_kills: u32,
    cleared: Vec<bool>,
    tips: [bool; 10],
    /// How far off the target was when we took off.
    start: f32,
    /// The ace got away with this much left in him.
    ace_left: Option<f32>,
}

impl Game {
    /// Campaign `n`, counting from 0.
    pub fn new(n: usize, seed: u64) -> Self {
        let level = Level::new(n);
        let mut rng = Rng::new(seed);
        // About one flight in four meets friendly fighters.
        let escort_at = rng.chance(0.25).then(|| rng.range(0.35, 0.9));
        let gun = |p: Vec2, car| Gun { pos: p, alive: true, aim: 0.0, flash: 0.0, cool: 0.4 + hash2(p.x as i64, p.y as i64, 1) * 0.8, hot: false, car };
        let mut guns: Vec<Gun> = level.guns.iter().map(|p| gun(*p, None)).collect();
        for (i, s) in level.sites.iter().enumerate().filter(|(_, s)| matches!(s.what, What::Car(Car::Flak) | What::Gunboat)) {
            guns.push(gun(s.pos + vec2(i as f32, 0.0), Some(i)));
        }
        let mut g = Game {
            phase: Phase::Runway,
            pos: vec2(0.0, 540.0),
            heading: 0.0,
            turn: 0,
            bank: 0.0,
            mph: 0.0,
            want: 0.0,
            alt: 0.0,
            fuel: 1.0,
            hull: 1.0,
            front: FRONT_MAX,
            rear: REAR_MAX,
            bombs: BOMBS,
            falling: vec![],
            shots: vec![],
            foes: vec![],
            escorts: vec![],
            guns,
            shells: vec![],
            crates: vec![],
            effects: vec![],
            fires: vec![],
            hits: vec![],
            items: vec![],
            haze: vec![],
            scrambled: false,
            wind: Vec2::ZERO,
            wrecked: 0.0,
            time: 0.0,
            air_time: 0.0,
            kills: 0,
            flak_kills: 0,
            on_target: 0,
            message: Some(("Press UP to open the throttles", 9999.0)),
            events: vec![],
            shake: 0.0,
            front_on: false,
            rear_on: false,
            rear_aim: 0.0,
            front_aim: 0.0,
            won: None,
            escort_at,
            escort_left: 0.0,
            rng,
            front_cool: 0.0,
            rear_cool: 0.0,
            wave: 0,
            wave_clock: 0.0,
            crate_clock: 16.0,
            fuel_crates: 0,
            warned: false,
            egress: false,
            tracks: vec![],
            sites: vec![],
            storms: level.storms.iter().map(|p| Storm { pos: *p, r: 290.0 }).collect(),
            balloons: level.balloons.iter().map(|p| Balloon { pos: *p, alive: true, hp: 4.0 }).collect(),
            hidden: false,
            bolt: 0.0,
            dropped: 0,
            ground_kills: 0,
            cleared: vec![false; level.groups.len()],
            tips: [false; 10],
            start: 1.0,
            ace_left: None,
            level,
        };
        g.tracks = std::mem::take(&mut g.level.tracks);
        g.sites = std::mem::take(&mut g.level.sites);
        g.items = std::mem::take(&mut g.level.items);
        if let Prey::Place { at, .. } = g.level.prey {
            // Each smoke pot covers the part of the target nearest to it.
            g.haze = g.sites.iter().enumerate().filter(|(_, s)| s.what == What::Smoker).map(|(i, s)| (i, at.lerp(s.pos, 0.46), 0.0)).collect();
        }
        // Put everything that moves on its line.
        g.ground(0.0);
        g.start = (g.target() - vec2(0.0, 540.0)).length();
        g
    }

    /// Over the ground: the wind carries us, and everything we let go.
    pub fn vel(&self) -> Vec2 {
        dir(self.heading) * self.mph * PX_PER_MPH + self.wind
    }

    /// Where a bomb let go now would land.
    pub fn impact(&self) -> Vec2 {
        self.pos + self.vel() * 0.7
    }

    pub fn hurt(&self) -> usize {
        if self.hull > 0.65 { 0 } else if self.hull > 0.33 { 1 } else { 2 }
    }

    pub fn target_done(&self) -> f32 {
        (self.wrecked / self.level.enough).min(1.0)
    }

    /// Where the target is now: a fixed place, or the middle of what is
    /// left of the train.
    pub fn target(&self) -> Vec2 {
        match self.level.prey {
            Prey::Place { at, .. } => at,
            Prey::Train => {
                let (sum, n) = self.sites.iter().filter(|s| s.car().is_some() && !s.dead).fold((Vec2::ZERO, 0.0), |a, s| (a.0 + s.pos, a.1 + 1.0));
                if n > 0.0 { sum / n } else { self.sites.iter().find(|s| s.car().is_some()).map_or(Vec2::ZERO, |s| s.pos) }
            }
        }
    }

    /// Miles to the middle of the target.
    pub fn miles(&self) -> f32 {
        (self.target() - self.pos).length() / (PX_PER_MPH * 3600.0)
    }

    /// How much of the way to the target we have come, 0..1.
    pub fn way(&self) -> f32 {
        (1.0 - (self.target() - self.pos).length() / self.start).clamp(0.0, 1.0)
    }

    /// The armoured train drags its wrecks along, which slows it. Without
    /// its engine it goes nowhere.
    fn train_speed(&self) -> f32 {
        let running = self.air_time > 0.0 && self.won.is_none() && self.sites.iter().any(|s| s.what == What::Car(Car::Engine) && !s.dead);
        let wrecks = self.sites.iter().filter(|s| s.dead && s.car().is_some()).count();
        if running { TRAIN * 0.95f32.powi(wrecks as i32) } else { 0.0 }
    }

    /// Seconds until the train is safe in its tunnel, while it can still move.
    pub fn tunnel(&self) -> Option<f32> {
        let speed = self.train_speed();
        let (line, d) = self.sites.iter().find(|s| s.what == What::Car(Car::Engine))?.track?;
        (speed > 0.0).then(|| (self.tracks[line].len() - d).max(0.0) / speed)
    }

    fn say(&mut self, s: &'static str, secs: f32) {
        self.message = Some((s, secs));
    }

    fn effect(&mut self, fx: Fx, pos: Vec2, dur: f32, size: f32) {
        let seed = self.rng.next_u64() % 100_000;
        self.effects.push(Effect { fx, pos, age: 0.0, dur, size, seed });
    }

    /// How near a spot is, for loudness: 1 beside us, 0 out of earshot.
    fn near(&self, p: Vec2) -> f32 {
        (1.0 - (p - self.pos).length() / 1300.0).clamp(0.0, 1.0)
    }

    pub fn tick(&mut self, i: &Input, dt: f32) {
        if matches!(self.phase, Phase::Done(_)) {
            return;
        }
        self.time += dt;
        self.fly(i, dt);
        self.weather(dt);
        self.drop_bombs(i, dt);
        self.flak(dt);
        self.ground(dt);
        self.screen(dt);
        self.balloons(dt);
        self.scramble();
        self.fighters(dt);
        self.our_guns(i, dt);
        self.shots(dt);
        self.supplies(dt);
        for e in &mut self.effects {
            e.age += dt;
        }
        self.effects.retain(|e| e.age < e.dur);
        self.shake = (self.shake - dt * 2.5).max(0.0);
        if let Some((_, t)) = &mut self.message {
            *t -= dt;
            if *t <= 0.0 {
                self.message = None;
            }
        }
        self.finish(dt);
    }

    fn fly(&mut self, i: &Input, dt: f32) {
        match self.phase {
            Phase::Runway => {
                if i.up {
                    self.want = CRUISE;
                    if self.mph < 5.0 {
                        self.say("Rolling", 3.0);
                    }
                }
                self.mph = approach(self.mph, self.want, 15.0 * dt);
                if self.mph >= LIFT_OFF {
                    self.phase = Phase::Flying;
                    self.events.push(Ev::LiftOff);
                    self.say(self.level.airborne, 7.0);
                }
            }
            Phase::Flying => {
                self.air_time += dt;
                if i.left {
                    self.turn = if self.turn > 0 { 0 } else { (self.turn - 1).max(-3) };
                }
                if i.right {
                    self.turn = if self.turn < 0 { 0 } else { (self.turn + 1).min(3) };
                }
                if i.up {
                    self.want += 20.0;
                }
                if i.down {
                    self.want -= 20.0;
                }
                // A dying engine costs some speed.
                self.want = self.want.clamp(120.0, if self.hurt() == 2 { 220.0 } else { 280.0 });
                self.alt = (self.alt + dt / 5.0).min(1.0);
                self.mph = approach(self.mph, self.want, 25.0 * dt);
                self.fuel -= dt / TANK * (0.55 + 0.45 * self.mph / CRUISE);
                if self.fuel < 0.18 && !self.warned {
                    self.warned = true;
                    self.say("Fuel is running low", 5.0);
                }
                if self.won.is_none() {
                    if self.hull <= 0.0 {
                        self.phase = Phase::Falling(End::ShotDown, 0.0);
                        self.events.push(Ev::Boom(1.0));
                    } else if self.fuel <= 0.0 {
                        self.fuel = 0.0;
                        self.phase = Phase::Falling(End::NoFuel, 0.0);
                    }
                }
            }
            Phase::Falling(end, t) => {
                self.alt = (self.alt - dt / 4.0).max(0.0);
                self.mph = approach(self.mph, 95.0, 25.0 * dt);
                if end == End::ShotDown && self.rng.chance(dt * 5.0) {
                    let p = self.pos + vec2(self.rng.gauss(), self.rng.gauss()) * 60.0;
                    self.effect(Fx::Boom, p, 0.8, 24.0);
                }
                self.phase = if t > 4.0 { Phase::Done(end) } else { Phase::Falling(end, t + dt) };
            }
            Phase::Done(_) => {}
        }
        // Turns bite at once and hold; a tap the other way levels out.
        self.bank += (self.turn as f32 / 3.0 - self.bank) * (dt * 7.0).min(1.0);
        self.heading = wrap(self.heading + self.bank * TURN * dt);
        self.pos += self.vel() * dt;
    }

    /// Chimneys still standing, in world coordinates.
    pub fn stacks(&self) -> impl Iterator<Item = Vec2> + '_ {
        let at = self.target();
        self.items.iter().filter(|i| i.look == Look::Chimney && !wrecked(i, &self.hits)).map(move |i| at + i.pos)
    }

    /// The smoke pots are lit as we come near, and die with their trailers.
    fn screen(&mut self, dt: f32) {
        let near = (self.target() - self.pos).length() < 2600.0 && self.phase != Phase::Runway;
        for (i, _, k) in &mut self.haze {
            *k = approach(*k, if near && !self.sites[*i].dead { 1.0 } else { 0.0 }, dt / 4.0);
        }
        if self.level.dam && self.phase == Phase::Flying && self.won.is_none() && (self.target() - self.pos).length() < 1300.0 {
            self.tip(9, "Hit the wall itself. The middle is weakest");
        }
        if self.phase == Phase::Flying && (self.target() - self.pos).length() < 1300.0 && self.haze.iter().any(|h| h.2 > 0.5) {
            self.tip(7, "Smoke screen. Shoot up the smoke pots round the edge");
        }
    }

    /// Any aircraft left on the enemy strip take off after us once we have
    /// gone by.
    fn scramble(&mut self) {
        let Some(group) = self.level.scramble else { return };
        if self.scrambled || self.phase != Phase::Flying || self.won.is_some() {
            return;
        }
        let Some(strip) = self.sites.iter().find(|s| s.group == group).map(|s| s.pos) else { return };
        // Past it: nearer the target than the strip is.
        if (self.target() - self.pos).length() > (self.target() - strip).length() - 500.0 {
            return;
        }
        self.scrambled = true;
        let up: Vec<usize> = (0..self.sites.len()).filter(|i| self.sites[*i].group == group && !self.sites[*i].dead && self.sites[*i].fuse.is_none()).take(2).collect();
        for i in up.iter().rev() {
            let pos = self.sites[*i].pos;
            self.launch(Kind::Falke, Vec2::ZERO);
            let f = self.foes.last_mut().unwrap();
            f.pos = pos;
            f.heading = bearing(self.pos - pos);
            // Off the ground, but no longer on it.
            self.sites[*i].dead = true;
            self.sites[*i].flown = true;
        }
        if !up.is_empty() {
            self.say("Fighters are taking off from the strip behind us", 5.0);
        }
    }

    /// First-time hints, each given once.
    fn tip(&mut self, n: usize, s: &'static str) {
        if !self.tips[n] {
            self.tips[n] = true;
            self.say(s, 5.0);
        }
    }

    fn weather(&mut self, dt: f32) {
        if self.level.wind != Vec2::ZERO && self.phase == Phase::Flying && self.way() > 0.3 {
            // It gets up as we climb into the hills, and comes in gusts.
            let gust = 0.65 + 0.35 * (self.time * 0.45).sin();
            self.wind += (self.level.wind * gust - self.wind) * (dt * 0.6).min(1.0);
            self.tip(8, "Crosswind. The snow shows which way it pushes us");
        }
        self.hidden = false;
        let mut close = false;
        for s in &mut self.storms {
            s.pos += vec2(5.0, -3.0) * dt;
            let d = (s.pos - self.pos).length();
            self.hidden |= d < s.r * 0.85 && self.alt > 0.8;
            close |= d < s.r + 420.0;
        }
        self.bolt = (self.bolt - dt * 3.0).max(0.0);
        if self.phase != Phase::Flying {
            return;
        }
        if close {
            self.tip(0, "Storm cloud. Fighters and flak lose you in there");
        }
        if self.hidden {
            // The price of hiding: it throws us about.
            self.shake = self.shake.max(0.55);
            self.heading = wrap(self.heading + ((self.time * 1.9).sin() + (self.time * 3.1).sin()) * 0.16 * dt);
            if self.rng.chance(dt * 0.45) {
                self.bolt = 1.0;
                self.events.push(Ev::Thunder);
            }
        }
    }

    /// Mortal wounds light a fuse rather than going off at once, which is
    /// what makes a fuel dump go up tank by tank.
    fn wound(&mut self, p: Vec2, reach: f32, dmg: f32) {
        for s in self.sites.iter_mut().filter(|s| !s.dead && s.fuse.is_none()) {
            let d = (s.pos - p).length();
            if d < reach {
                s.hp -= match s.car() {
                    Some(c) if dmg <= 1.0 => c.bullet(),
                    // Armour shrugs off all but a close bomb.
                    Some(_) if dmg > 50.0 => if d < 34.0 { 12.0 } else { 5.0 },
                    _ => dmg,
                };
                if s.hp <= 0.0 {
                    s.fuse = Some(self.rng.range(0.12, 0.35));
                }
            }
        }
    }

    fn ground(&mut self, dt: f32) {
        let stuck: Vec<(usize, f32)> = self.sites.iter().filter(|s| s.dead).filter_map(|s| s.track.map(|t| (s.group, t.1))).collect();
        let steam = self.train_speed();
        for s in self.sites.iter_mut().filter(|s| !s.dead || s.car().is_some()) {
            let car = s.car().is_some();
            if let Some((line, d)) = &mut s.track {
                // Nothing drives through a wreck, and wagons need an engine.
                let blocked = match s.what {
                    What::Truck => stuck.iter().any(|(g, at)| *g == s.group && *at > *d && at - *d < 52.0),
                    What::Car(_) | What::Barge | What::Gunboat => false,
                    _ => stuck.iter().any(|(g, _)| *g == s.group),
                };
                let speed = if car { steam } else if s.what == What::Barge { 20.0 } else if s.what == What::Gunboat { 26.0 } else if blocked { 0.0 } else { 42.0 };
                *d += speed * dt;
                let (p, a) = self.tracks[*line].along(*d);
                s.pos = p;
                s.heading = a;
                s.vel = Vec2::from_angle(a) * speed;
            }
        }
        for g in &mut self.guns {
            if let Some(c) = g.car {
                g.pos = self.sites[c].pos;
                g.alive = !self.sites[c].dead;
            }
        }
        if self.phase == Phase::Flying && self.sites.iter().any(|s| !s.dead && s.car().is_none() && (s.pos - self.pos).length() < 480.0) {
            self.tip(1, "Targets below. Hold SPACE to strafe them");
        }
        let mut gone = vec![];
        for (i, s) in self.sites.iter_mut().enumerate() {
            if let Some(f) = &mut s.fuse {
                *f -= dt;
                if *f <= 0.0 && !s.dead {
                    s.dead = true;
                    s.vel = Vec2::ZERO;
                    gone.push(i);
                }
            }
        }
        for i in gone {
            let (what, p, g) = (self.sites[i].what, self.sites[i].pos, self.sites[i].group);
            self.ground_kills += 1;
            let (size, spread) = match what {
                What::Tank => (74.0, 82.0),
                What::Wagon(3) => (66.0, 78.0),
                What::Car(Car::Shells | Car::Fuel) => (74.0, 78.0),
                What::Car(_) => (56.0, 0.0),
                What::Loco => (62.0, 0.0),
                _ => (42.0, 0.0),
            };
            self.effect(Fx::Boom, p, 1.8, size);
            // The train takes its fires with it.
            if !matches!(what, What::Car(_)) {
                self.fires.push((p, if spread > 0.0 { 0.75 } else { 0.4 }));
            }
            let n = self.near(p);
            self.events.push(Ev::Boom(n));
            if spread > 0.0 {
                self.shake = self.shake.max(0.7 * n);
                self.wound(p, spread, 6.0);
            }
            if matches!(what, What::Car(Car::Flak) | What::Gunboat) {
                self.flak_kills += 1;
            }
            let Some(&(praise, prize)) = self.level.groups.get(g) else { continue };
            // A train is finished once its engine is.
            let done = what == What::Loco || self.sites.iter().all(|s| s.group != g || s.dead);
            if done && !self.cleared[g] {
                self.cleared[g] = true;
                self.say(praise, 4.0);
                self.reward(prize);
            }
        }
        if self.level.prey == Prey::Train {
            let sum = |dead: bool| self.sites.iter().filter(|s| s.dead || !dead).filter_map(|s| s.car()).map(Car::value).fold(0.0, |a, v| a + v);
            self.wrecked = sum(true) / sum(false);
            if self.phase == Phase::Flying && self.won.is_none() {
                if (self.target() - self.pos).length() < 1100.0 {
                    self.tip(4, "It is moving. Drop just ahead of the car you want");
                }
                match self.tunnel() {
                    Some(t) if t < 20.0 => self.tip(6, "The train is almost at the tunnel"),
                    Some(t) if t < 75.0 => self.tip(5, "The train is nearing its tunnel. Stop the engine"),
                    _ => {}
                }
            }
        }
    }

    fn reward(&mut self, kind: usize) {
        let off = vec2(self.rng.range(-110.0, 110.0), -620.0);
        self.crates.push(Crate { pos: self.pos + rot(off, self.heading), kind, life: 40.0 });
    }

    fn balloons(&mut self, _dt: f32) {
        let (us, h, up) = (self.pos, self.heading, self.phase == Phase::Flying && self.alt > 0.8);
        let mut burst = vec![];
        for b in self.balloons.iter_mut().filter(|b| b.alive) {
            let l = rot(b.pos - us, -h).abs();
            let hit = up && ((l.x < 114.0 && l.y < 36.0) || (l.x < 26.0 && l.y < 108.0));
            if hit || b.hp <= 0.0 {
                b.alive = false;
                burst.push((b.pos, hit));
            }
        }
        for (p, hit) in burst {
            self.effect(Fx::Boom, p, 1.4, 50.0);
            let n = self.near(p);
            self.events.push(Ev::Boom(n));
            if hit {
                self.hurt_us(0.13);
                self.shake = 1.0;
            }
        }
        if up && self.balloons.iter().any(|b| b.alive && (b.pos - us).length() < 560.0) {
            self.tip(2, "Balloons. Shoot them or fly between them");
        }
    }

    fn drop_bombs(&mut self, i: &Input, dt: f32) {
        if i.bomb && self.phase == Phase::Flying && self.won.is_none() {
            if self.bombs > 0 && self.alt > 0.6 {
                self.bombs -= 1;
                self.dropped += 1;
                self.falling.push(Bomb { from: self.pos, carry: self.vel() * 0.7, t: 0.0, heading: self.heading });
                self.events.push(Ev::BombAway);
            } else {
                self.events.push(Ev::Empty);
            }
        }
        let mut landed = vec![];
        self.falling.retain_mut(|b| {
            b.t += dt;
            if b.t >= FALL {
                landed.push(b.pos());
            }
            b.t < FALL
        });
        for p in landed {
            self.blast(p);
        }
    }

    fn blast(&mut self, p: Vec2) {
        let yard = match self.level.prey {
            Prey::Place { at, half } => Some(p - at).filter(|l| l.x.abs() < half.x && l.y.abs() < half.y),
            Prey::Train => None,
        };
        self.on_target += self.sites.iter().any(|s| s.car().is_some() && !s.dead && (s.pos - p).length() < BLAST) as u32;
        if let Some(h) = yard {
            self.hits.push(h);
            let now = if self.level.dam {
                breach(&self.hits)
            } else {
                let total: f32 = self.items.iter().map(|i| i.value).sum();
                self.items.iter().fold(0.0, |a, i| a + i.value * ruined(i, &self.hits)) / total
            };
            if now > self.wrecked + 0.01 {
                self.on_target += 1;
                self.fires.push((p, 1.0));
                self.effect(Fx::Boom, p + vec2(40.0, -14.0), 1.8, 46.0);
                self.effect(Fx::Boom, p + vec2(-44.0, 18.0), 2.1, 40.0);
            }
            self.wrecked = now;
        }
        self.wound(p, BLAST, 99.0);
        let mut silenced = vec![];
        for g in &mut self.guns {
            if g.alive && g.car.is_none() && (g.pos - p).length() < 85.0 {
                g.alive = false;
                silenced.push(g.pos);
            }
        }
        for g in silenced {
            self.flak_kills += 1;
            self.fires.push((g, 0.6));
            self.effect(Fx::Boom, g, 1.6, 38.0);
        }
        self.effect(Fx::Ground, p, 2.4, 78.0);
        self.shake = 1.0;
        self.events.push(Ev::Blast { pos: p, yard });
    }

    fn flak(&mut self, dt: f32) {
        let (pos, vel) = (self.pos, self.vel());
        let live = self.phase == Phase::Flying && self.alt > 0.8 && self.won.is_none() && !self.hidden;
        if self.phase == Phase::Flying && self.guns.iter().any(|g| g.alive && (g.pos - pos).length() < FLAK_REACH + 430.0) {
            self.tip(3, "Flak ahead. Steer round the red rings");
        }
        let mut fired = vec![];
        for g in &mut self.guns {
            g.flash = (g.flash - dt).max(0.0);
            let to = pos + vel * SHELL - g.pos;
            g.hot = g.alive && live && (pos - g.pos).length() < FLAK_REACH;
            if !g.hot {
                continue;
            }
            g.aim += wrap(bearing(to) - g.aim) * (dt * 4.0).min(1.0);
            g.cool -= dt;
            if g.cool <= 0.0 {
                // Aiming from a moving train is slower work.
                g.cool = self.rng.range(1.5, 2.4) * if g.car.is_some() { 2.2 } else { 1.0 };
                g.flash = 0.12;
                let miss = vec2(self.rng.gauss(), self.rng.gauss()) * 150.0;
                self.shells.push((pos + vel * SHELL + miss, SHELL));
                fired.push(g.pos);
            }
        }
        for p in fired {
            let n = self.near(p);
            self.events.push(Ev::FlakShot(n));
        }
        let mut burst = vec![];
        self.shells.retain_mut(|s| {
            s.1 -= dt;
            if s.1 <= 0.0 {
                burst.push(s.0);
            }
            s.1 > 0.0
        });
        for p in burst {
            self.effect(Fx::Flak, p, 3.2, 30.0);
            let n = self.near(p);
            self.events.push(Ev::FlakBurst(n));
            let d = (p - pos).length();
            if d < 88.0 {
                self.hurt_us(0.015 + 0.045 * (1.0 - d / 88.0));
                self.shake = self.shake.max(0.8);
            }
        }
    }

    fn hurt_us(&mut self, d: f32) {
        if self.phase == Phase::Flying && self.won.is_none() {
            self.hull = (self.hull - d).max(0.0);
            self.events.push(Ev::HitUs);
        }
    }

    fn launch(&mut self, kind: Kind, offset: Vec2) {
        let pos = self.pos + rot(offset, self.heading);
        let slot = self.rng.range(-1.0, 1.0);
        let hp = match kind { Kind::Falke => 5.0, Kind::Dorn => 9.0, Kind::Zwilling => 13.0, Kind::Ace => 16.0, Kind::Escort => 99.0 };
        self.foes.push(Plane { kind, pos, heading: bearing(self.pos - pos), hp, dying: 0.0, age: 0.0, away: 0.0, out: 0.0, burst: 0, cool: 1.0, slot, whoosh: false, vel: Vec2::ZERO, flee: false });
    }

    fn fighters(&mut self, dt: f32) {
        // Waves come with progress along the route, or with time if we dawdle.
        self.wave_clock += dt;
        let along = 1.0 - ((self.target() - self.pos).length() / (self.start - 540.0)).min(1.0);
        if self.phase == Phase::Flying && self.won.is_none() {
            use Kind::*;
            let waves = self.level.waves;
            let alive = self.foes.iter().filter(|f| f.dying == 0.0).count();
            if let Some((at, planes)) = waves.get(self.wave) {
                if along > *at || self.wave_clock > 55.0 {
                    for (k, x, y) in planes.iter() {
                        self.launch(*k, vec2(*x, *y));
                    }
                    self.wave += 1;
                    self.wave_clock = 0.0;
                    if planes[0].0 == Ace {
                        self.say("Red nose. That one is an ace", 5.0);
                    }
                    if let (true, Some(hp)) = (self.wave == waves.len(), self.ace_left.take()) {
                        self.launch(Ace, vec2(-300.0, -980.0));
                        let ace = self.foes.last_mut().unwrap();
                        ace.hp = hp;
                        // This time he fights to the end.
                        ace.burst = 1000;
                        self.say("The ace is back", 5.0);
                    }
                }
            } else if self.wave_clock > 24.0 && alive < 2 {
                let a = self.rng.range(0.0, std::f32::consts::TAU);
                let k = *self.rng.pick(&[Falke, Falke, Dorn]);
                self.launch(k, dir(a) * 950.0);
                self.launch(Falke, dir(a + 0.5) * 1000.0);
                self.wave_clock = 0.0;
            }
            if self.escort_at.is_some_and(|a| along > a) {
                self.escort_at = None;
                self.escort_left = 28.0;
                self.events.push(Ev::Escorts);
                self.say("Friendly fighters are joining you", 6.0);
                for s in [-1.0, 0.0, 1.0] {
                    let p = self.pos + rot(vec2(s * 130.0 + 40.0, 850.0 + s.abs() * 60.0), self.heading);
                    self.escorts.push(Plane { kind: Kind::Escort, pos: p, heading: self.heading, hp: 99.0, dying: 0.0, age: 0.0, away: 0.0, out: 0.0, burst: 0, cool: 0.0, slot: s, whoosh: false, vel: Vec2::ZERO, flee: false });
                }
            }
        }
        let (us, vel, h) = (self.pos, self.vel(), self.heading);
        let leave = self.won.is_some() || self.phase != Phase::Flying;
        let (hidden, firing) = (self.hidden, self.front_on || self.rear_on);
        let mut runaway = None;
        let (mut new, mut events, mut smoke, mut booms) = (vec![], vec![], vec![], vec![]);
        for f in &mut self.foes {
            f.age += dt;
            if f.dying > 0.0 {
                // Going down: a tightening spiral, then the end of it.
                f.dying += dt;
                f.heading += f.slot.signum() * 1.6 * dt;
                f.pos += dir(f.heading) * 150.0 * dt;
                if (f.dying * 14.0).fract() < dt * 14.0 {
                    smoke.push(f.pos);
                }
                if f.dying > 1.9 {
                    booms.push((f.pos, if f.kind == Kind::Zwilling { 62.0 } else { 48.0 }));
                }
                continue;
            }
            let to = us - f.pos;
            let dist = to.length();
            f.away -= dt;
            f.cool -= dt;
            let (mut goal, mut speed, turn) = match f.kind {
                Kind::Falke => (bearing(to + vel * (dist / 700.0)), 262.0, 1.7),
                Kind::Ace => {
                    // Weaves whenever we shoot at him.
                    let weave = if firing && dist < 520.0 { (f.age * 5.5).sin() * 0.75 } else { 0.0 };
                    (bearing(to + vel * (dist / 700.0)) + weave, 285.0, 2.5)
                }
                Kind::Dorn => {
                    // Settles on our tail and hammers away from there.
                    let seat = us - dir(h) * 190.0 + dir(h).perp() * (f.age * 0.9 + f.slot * 3.0).sin() * 70.0;
                    let s = seat - f.pos;
                    let behind = to.dot(dir(h)) > 0.0 && dist < 330.0;
                    if behind {
                        (bearing(to), vel.length() + s.dot(dir(h)).clamp(-60.0, 60.0), 1.5)
                    } else {
                        (bearing(s), 235.0, 1.6)
                    }
                }
                _ => (bearing(to + vel * (dist / 700.0)), 205.0, 1.05),
            };
            if f.kind == Kind::Ace && f.burst < 1000 && f.hp < 8.0 && !f.flee {
                f.flee = true;
                runaway = Some(10.0);
            }
            if hidden && !leave && !f.flee {
                // Lost us: circle and look.
                goal = f.heading + f.slot.signum();
            } else if leave || f.flee || f.age > 55.0 {
                goal = bearing(-to);
                speed = 260.0;
            } else if f.away > 0.0 {
                goal = f.out;
            } else if (f.kind != Kind::Dorn && dist < 125.0) || (f.kind == Kind::Dorn && f.age % 14.0 > 11.0) {
                f.away = if f.kind == Kind::Dorn { 2.6 } else { 2.9 };
                f.out = f.heading + f.slot.signum() * 0.6;
                f.whoosh = false;
            }
            let err = wrap(goal - f.heading);
            f.heading = wrap(f.heading + err.clamp(-turn * dt, turn * dt));
            f.vel = dir(f.heading) * speed;
            f.pos += f.vel * dt;
            if dist < 150.0 && !f.whoosh {
                f.whoosh = true;
                events.push(Ev::Whoosh);
            }
            if f.flee && (f.age * 9.0).fract() < dt * 9.0 {
                smoke.push(f.pos);
            }
            if leave || hidden || f.flee {
                continue;
            }
            // Bursts: a run of rounds, then a pause to line up again.
            let aimed = f.away <= 0.0 && dist < SIGHT && wrap(bearing(to + vel * (dist / 700.0)) - f.heading).abs() < 0.2;
            let tail = f.kind == Kind::Zwilling && f.away > 0.0 && dist < SIGHT;
            if f.cool <= 0.0 && (aimed || tail) {
                f.burst += 1;
                f.cool = if f.burst % 7 == 0 { 1.7 } else { 0.11 };
                let a = bearing(to + vel * (dist / 620.0)) + self.rng.gauss() * 0.11;
                if f.burst % 7 == 1 {
                    events.push(Ev::EnemyGuns((1.0 - dist / 700.0).max(0.2)));
                }
                let dmg = match f.kind { Kind::Dorn => 0.0095, Kind::Ace => 0.011, _ => 0.0085 };
                new.push(Shot { pos: f.pos + dir(a) * 36.0, vel: dir(a) * 620.0, life: 0.8, ours: false, player: false, low: false, dmg });
            }
        }
        if runaway.is_some() {
            self.ace_left = runaway;
            self.say("The ace is hit and running", 4.0);
        }
        self.foes.retain(|f| f.dying <= 1.9 && ((f.pos - us).length() < 1500.0 || f.age < 12.0));

        self.escort_left -= dt;
        let away = self.escort_left <= 0.0 || leave;
        for e in &mut self.escorts {
            e.cool -= dt;
            let prey = self.foes.iter().filter(|f| f.dying == 0.0 && !away).min_by_key(|f| (f.pos - e.pos).length() as i32);
            let (goal, speed) = if away {
                (h + 1.2 * if e.slot < 0.0 { -1.0 } else { 1.0 }, 280.0)
            } else if let Some(p) = prey {
                let to = p.pos + dir(p.heading) * 40.0 - e.pos;
                if to.length() < 400.0 && wrap(bearing(to) - e.heading).abs() < 0.2 && e.cool <= 0.0 {
                    e.cool = 0.16;
                    let a = bearing(to) + self.rng.gauss() * 0.08;
                    new.push(Shot { pos: e.pos + dir(a) * 36.0, vel: dir(a) * 700.0, life: 0.6, ours: true, player: false, low: false, dmg: 0.7 });
                }
                (bearing(to), 275.0)
            } else {
                // Nothing to chase: take station ahead of the wings.
                let to = us + rot(vec2(e.slot * 190.0, -170.0 + e.slot.abs() * 90.0), h) - e.pos;
                if to.length() > 60.0 { (bearing(to), 275.0) } else { (h, vel.length()) }
            };
            e.heading = wrap(e.heading + wrap(goal - e.heading).clamp(-2.0 * dt, 2.0 * dt));
            e.vel = dir(e.heading) * speed;
            e.pos += e.vel * dt;
        }
        self.escorts.retain(|e| !away || (e.pos - us).length() < 1200.0);
        self.shots.append(&mut new);
        self.events.append(&mut events);
        for p in smoke {
            self.effect(Fx::Smoke, p, 1.5, 15.0);
        }
        for (p, s) in booms {
            self.effect(Fx::Boom, p, 1.7, s);
            let n = self.near(p);
            self.events.push(Ev::Boom(n));
        }
    }

    /// Best enemy to shoot at within an arc, as a bearing that leads it.
    fn mark(&self, from: Vec2, facing: f32, arc: f32, range: f32, speed: f32) -> Option<f32> {
        self.foes
            .iter()
            .filter(|f| f.dying == 0.0)
            .filter_map(|f| {
                let d = (f.pos - from).length();
                // The gun's own motion carries into the bullet. Two passes
                // settle on where the fighter will be when it gets there.
                let drift = f.vel - self.vel();
                let first = f.pos + drift * (d / speed) - from;
                let a = bearing(f.pos + drift * (first.length() / speed) - from);
                // The arc is judged by where the fighter is now, as you see it.
                (d < range && wrap(bearing(f.pos - from) - facing).abs() < arc).then_some((d, a))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.1)
    }

    /// What the nose guns should follow: fighters first, then balloons, then
    /// whatever is on the ground. The flag says it is on the ground.
    fn front_mark(&self, nose: Vec2) -> Option<(f32, bool)> {
        if let Some(a) = self.mark(nose, self.heading, FRONT_ARC, FRONT_REACH, 760.0) {
            return Some((a, false));
        }
        let pick = |list: &mut dyn Iterator<Item = (Vec2, Vec2)>, low: bool| {
            list.filter_map(|(p, v)| {
                let to = p - nose;
                let d = to.length();
                let a = bearing(to + (v - self.vel()) * (d / 760.0));
                (d < STRAFE.0 && wrap(bearing(to) - self.heading).abs() < STRAFE.1).then_some((d, a))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| (x.1, low))
        };
        pick(&mut self.balloons.iter().filter(|b| b.alive).map(|b| (b.pos, Vec2::ZERO)), false)
            .or_else(|| pick(&mut self.sites.iter().filter(|s| !s.dead && s.fuse.is_none()).map(|s| (s.pos, s.vel)), true))
    }

    fn our_guns(&mut self, i: &Input, dt: f32) {
        let up = self.phase == Phase::Flying;
        let vel = self.vel();
        self.front_cool -= dt;
        self.rear_cool -= dt;
        self.front_on = up && i.front && self.front > 0;
        self.rear_on = up && i.rear && self.rear > 0;
        if up && ((i.front && self.front == 0 && self.front_cool <= 0.0) || (i.rear && self.rear == 0 && self.rear_cool <= 0.0)) {
            self.events.push(Ev::Empty);
            self.front_cool = 0.4;
            self.rear_cool = 0.4;
        }
        let tail = self.pos - dir(self.heading) * 88.0;
        let back = wrap(self.heading + std::f32::consts::PI);
        // The turret follows the nearest fighter behind us; R fires it.
        let aim = self.mark(tail, back, REAR_ARC, REAR_REACH, 720.0).unwrap_or(back);
        self.rear_aim += (wrap(aim - back) - self.rear_aim) * (dt * 12.0).min(1.0);
        // The nose guns follow whatever is ahead; Space fires them.
        let nose = self.pos + dir(self.heading) * 80.0;
        let (aim, low) = self.front_mark(nose).unwrap_or((self.heading, false));
        self.front_aim += (wrap(aim - self.heading) - self.front_aim) * (dt * 12.0).min(1.0);
        if self.front_on && self.front_cool <= 0.0 {
            self.front_cool = 0.09;
            self.front -= 1;
            let a = self.heading + self.front_aim + self.rng.gauss() * 0.03;
            let side = dir(a) * 13.0 + dir(a).perp() * if self.front % 2 == 0 { 2.5 } else { -2.5 };
            self.shots.push(Shot { pos: nose + side, vel: dir(a) * 760.0 + vel, life: 0.75, ours: true, player: true, low, dmg: 1.0 });
        }
        if self.rear_on && self.rear_cool <= 0.0 {
            self.rear_cool = 0.11;
            self.rear -= 1;
            let a = back + self.rear_aim + self.rng.gauss() * 0.045;
            self.shots.push(Shot { pos: tail + dir(a) * 14.0, vel: dir(a) * 720.0 + vel, life: 0.45, ours: true, player: true, low: false, dmg: 1.0 });
        }
    }

    fn shots(&mut self, dt: f32) {
        let (us, h) = (self.pos, self.heading);
        let mut on_us = vec![];
        let mut on_them = vec![];
        let mut on_ground = vec![];
        let mut ace_down = false;
        let foes = &mut self.foes;
        let (sites, balloons) = (&self.sites, &mut self.balloons);
        self.shots.retain_mut(|s| {
            s.pos += s.vel * dt;
            s.life -= dt;
            if s.low {
                // Only the thing struck; the rest of the group has to be earned.
                if let Some(x) = sites.iter().find(|x| !x.dead && (x.pos - s.pos).length() < 19.0) {
                    on_ground.push((s.pos, x.pos));
                    return false;
                }
            } else if s.ours {
                if let Some(b) = balloons.iter_mut().find(|b| b.alive && (b.pos - s.pos).length() < 28.0) {
                    b.hp -= s.dmg;
                    on_them.push((s.pos, false));
                    return false;
                }
                for f in foes.iter_mut().filter(|f| f.dying == 0.0) {
                    if (f.pos - s.pos).length() < if f.kind == Kind::Zwilling { 40.0 } else { 27.0 } {
                        f.hp -= s.dmg;
                        let down = f.hp <= 0.0;
                        if down {
                            f.dying = 0.01;
                        }
                        if down && f.kind == Kind::Ace {
                            ace_down = true;
                        }
                        on_them.push((s.pos, down && s.player));
                        return false;
                    }
                }
            } else {
                let l = rot(s.pos - us, -h).abs();
                if (l.x < 11.0 && l.y < 82.0) || (l.x < 100.0 && l.y < 17.0) {
                    on_us.push((s.pos, s.dmg));
                    return false;
                }
            }
            s.life > 0.0
        });
        if ace_down {
            self.say("You got the ace", 5.0);
            self.reward(0);
        }
        for (p, at) in on_ground {
            self.effect(Fx::Sparks, p, 0.14, 10.0);
            self.events.push(Ev::HitThem);
            self.wound(at, 1.0, 1.0);
        }
        for (p, d) in on_us {
            self.effect(Fx::Sparks, p, 0.14, 9.0);
            self.hurt_us(d);
        }
        for (p, killed) in on_them {
            self.effect(Fx::Sparks, p, 0.14, 11.0);
            self.events.push(Ev::HitThem);
            self.kills += killed as u32;
        }
    }

    fn supplies(&mut self, dt: f32) {
        if self.phase == Phase::Flying && self.won.is_none() {
            self.crate_clock -= dt;
        }
        if self.crate_clock <= 0.0 {
            self.crate_clock = self.rng.range(17.0, 25.0);
            // Mostly whatever is needed most, sometimes pot luck.
            let ammo = (self.front as f32 / FRONT_MAX as f32).min(self.rear as f32 / REAR_MAX as f32);
            let need = [self.hull, ammo, if self.fuel_crates < MAX_FUEL_CRATES { self.fuel } else { 9.0 }];
            let mut kind = if self.rng.chance(0.75) { (0..3).min_by(|a, b| need[*a].total_cmp(&need[*b])).unwrap() } else { self.rng.range_i(0, 2) as usize };
            if kind == 2 && self.fuel_crates >= MAX_FUEL_CRATES {
                kind = 1;
            }
            self.fuel_crates += (kind == 2) as u32;
            let off = vec2(self.rng.range(-230.0, 230.0), -900.0);
            self.crates.push(Crate { pos: self.pos + rot(off, self.heading), kind, life: 34.0 });
        }
        let (us, h) = (self.pos, self.heading);
        let mut got = vec![];
        self.crates.retain_mut(|c| {
            c.life -= dt;
            c.pos += vec2(6.0, 4.0) * dt;
            let l = rot(c.pos - us, -h).abs();
            let hit = l.x < 118.0 && l.y < 100.0;
            if hit {
                got.push(c.kind);
            }
            !hit && c.life > 0.0
        });
        if self.phase != Phase::Flying {
            return;
        }
        for k in got {
            self.events.push(Ev::Crate);
            match k {
                0 => {
                    self.hull = (self.hull + 0.25).min(1.0);
                    self.say("Repairs", 2.5);
                }
                1 => {
                    self.front = (self.front + 200).min(FRONT_MAX);
                    self.rear = (self.rear + 150).min(REAR_MAX);
                    self.say("Bullets", 2.5);
                }
                3 => {
                    self.bombs = (self.bombs + 1).min(MAX_BOMBS);
                    self.say("One more bomb", 2.5);
                }
                _ => {
                    self.fuel = (self.fuel + FUEL_CRATE).min(1.0);
                    self.warned = false;
                    self.say("Fuel", 2.5);
                }
            }
        }
    }

    fn finish(&mut self, dt: f32) {
        if self.phase != Phase::Flying {
            return;
        }
        if let Some(t) = &mut self.won {
            *t += dt;
            if *t > 5.0 {
                self.phase = Phase::Done(End::Won);
            }
        } else if self.wrecked >= self.level.enough {
            self.won = Some(0.0);
            self.say(self.level.finished, 6.0);
            if self.level.dam {
                // The lake puts them out.
                let at = self.target();
                self.fires.retain(|f| (f.0 - at).length() > 330.0);
            }
        } else if self.tunnel().is_some_and(|t| t <= 0.0) {
            self.phase = Phase::Done(End::Escaped);
        } else if self.bombs == 0 && self.falling.is_empty() && !self.sites.iter().any(|s| s.fuse.is_some() && !s.dead) && !self.crates.iter().any(|c| c.kind == 3) {
            self.phase = Phase::Done(End::NoBombs);
        }
    }

    /// A plain, competent pilot: used by the tests and by `--auto`.
    pub fn autopilot(&mut self) -> Input {
        let mut i = Input::default();
        if self.phase == Phase::Runway {
            i.up = self.want < 1.0;
            return i;
        }
        let aim = match self.level.prey {
            Prey::Place { at, .. } => at + self.level.aims[self.dropped % self.level.aims.len()],
            // The cars that blow up, then whatever is left, each where it
            // will be when the bomb gets there.
            Prey::Train => {
                let live = || self.sites.iter().filter(|s| !s.dead && s.car().is_some());
                let car = live().find(|s| matches!(s.car(), Some(Car::Shells | Car::Fuel))).or_else(|| live().next());
                car.map_or(self.target(), |s| s.pos + s.vel * FALL)
            }
        };
        let to = aim - self.impact();
        if self.egress && to.length() > 800.0 {
            self.egress = false;
        }
        let err = wrap(bearing(to) - self.heading);
        if !self.egress && to.length() < 330.0 && err.abs() > 1.0 {
            self.egress = true;
        }
        let want = if self.egress { 0 } else { (err * 5.0).round().clamp(-3.0, 3.0) as i32 };
        i.left = self.turn > want;
        i.right = self.turn < want;
        if to.length() < 26.0 && self.falling.is_empty() && self.bombs > 0 {
            i.bomb = true;
            self.egress = true;
        }
        let back = wrap(self.heading + std::f32::consts::PI);
        i.front = self.front_mark(self.pos + dir(self.heading) * 80.0).is_some();
        i.rear = self.mark(self.pos - dir(self.heading) * 88.0, back, REAR_ARC, REAR_REACH, 720.0).is_some();
        i
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::{works_items, yard_items};
    use crate::level::{chase, route, BUILT, EISENTAL, TARGET, WORKS};
    const DT: f32 = 1.0 / 60.0;

    fn mission(level: usize, seed: u64, guns: bool) -> Game {
        let mut g = Game::new(level, seed);
        while !matches!(g.phase, Phase::Done(_)) && g.time < 900.0 {
            let mut i = g.autopilot();
            if !guns {
                i.front = false;
                i.rear = false;
            }
            g.tick(&i, DT);
            g.events.clear();
        }
        g
    }

    /// As `mission`, by someone who lets each bomb go up to half a second
    /// early or late.
    fn shaky_mission(level: usize, seed: u64) -> Game {
        let mut g = Game::new(level, seed);
        let mut r = Rng::new(seed + 900);
        let mut due: Vec<f32> = vec![];
        while !matches!(g.phase, Phase::Done(_)) && g.time < 900.0 {
            let mut i = g.autopilot();
            if i.bomb && due.is_empty() {
                due.push(g.time + r.range(0.0, 0.5));
            }
            i.bomb = due.first().is_some_and(|t| g.time >= *t);
            if i.bomb {
                due.remove(0);
            }
            g.tick(&i, DT);
            g.events.clear();
        }
        g
    }

    #[test]
    fn a_shaky_aim_can_still_win() {
        for level in 0..BUILT {
            let runs: Vec<_> = (0..40).map(|s| std::thread::spawn(move || shaky_mission(level, s))).collect();
            let done: Vec<Game> = runs.into_iter().map(|r| r.join().unwrap()).collect();
            let count = |e: End| done.iter().filter(|g| g.phase == Phase::Done(e)).count();
            println!("level {level} shaky: won {}, shot down {}, no bombs {}, escaped {}, no fuel {}, {:.0}s", count(End::Won), count(End::ShotDown), count(End::NoBombs), count(End::Escaped), count(End::NoFuel), done.iter().map(|g| g.air_time).sum::<f32>() / 40.0);
            assert!(count(End::Won) >= 12);
        }
    }

    fn airborne() -> Game {
        airborne_in(0)
    }

    fn airborne_in(level: usize) -> Game {
        let mut g = Game::new(level, 1);
        g.tick(&Input { up: true, ..Default::default() }, DT);
        while g.alt < 1.0 {
            g.tick(&Input::default(), DT);
        }
        g
    }

    #[test]
    fn takes_off_within_the_runway_from_one_key_press() {
        let mut g = Game::new(0, 1);
        g.tick(&Input { up: true, ..Default::default() }, DT);
        while g.phase == Phase::Runway {
            g.tick(&Input::default(), DT);
            assert!(g.pos.y > -600.0, "ran off the runway");
        }
        assert_eq!(g.phase, Phase::Flying);
    }

    #[test]
    fn turn_and_speed_hold_after_the_key_is_released() {
        let mut g = airborne();
        g.tick(&Input { right: true, up: true, ..Default::default() }, DT);
        let h = g.heading;
        for _ in 0..240 {
            g.tick(&Input::default(), DT);
        }
        assert_eq!(g.turn, 1);
        assert!(wrap(g.heading - h) > 0.3);
        assert!((g.mph - (CRUISE + 20.0)).abs() < 0.5);
    }

    #[test]
    fn turns_quickly_and_the_other_key_levels_out() {
        let mut g = airborne();
        let mut t = 0.0;
        let h = g.heading;
        for n in 0..600 {
            g.tick(&Input { right: n < 3, ..Default::default() }, DT);
            t += DT;
            if wrap(g.heading - h) > 1.57 {
                break;
            }
        }
        println!("quarter turn in {t:.2}s");
        assert!(t < 2.0);
        g.tick(&Input { left: true, ..Default::default() }, DT);
        assert_eq!(g.turn, 0);
    }

    #[test]
    fn both_guns_aim_themselves() {
        // Fighters well off to one side: ahead for the nose, behind for the tail.
        for (offset, front) in [(vec2(260.0, -300.0), true), (vec2(-300.0, -200.0), true), (vec2(150.0, 200.0), false), (vec2(-170.0, 130.0), false)] {
            let mut g = airborne();
            g.launch(Kind::Zwilling, offset);
            let hp = g.foes[0].hp;
            for _ in 0..70 {
                g.tick(&Input { front, rear: !front, ..Default::default() }, DT);
            }
            assert!(g.foes.is_empty() || g.foes[0].hp < hp, "no hits at {offset}");
        }
    }

    #[test]
    fn carries_five_bombs_and_no_more() {
        let mut g = airborne();
        for _ in 0..8 {
            g.tick(&Input { bomb: true, ..Default::default() }, DT);
        }
        assert_eq!(g.falling.len(), 5);
        while g.phase == Phase::Flying {
            g.tick(&Input::default(), DT);
        }
        assert_eq!(g.phase, Phase::Done(End::NoBombs));
    }

    #[test]
    fn bombs_land_where_the_sight_says_and_silence_flak() {
        let mut g = airborne();
        let p = g.impact();
        g.guns[0].pos = p;
        g.tick(&Input { bomb: true, ..Default::default() }, DT);
        for _ in 0..100 {
            g.tick(&Input::default(), DT);
        }
        assert!(!g.guns[0].alive);
        assert_eq!(g.flak_kills, 1);
    }

    #[test]
    fn target_needs_several_good_hits() {
        let items = yard_items();
        let total: f32 = items.iter().map(|i| i.value).sum();
        let share = |h: &[Vec2]| items.iter().filter(|i| wrecked(i, h)).map(|i| i.value).sum::<f32>() / total;
        println!("shares {} {} {}", share(&[Vec2::ZERO]), share(&[vec2(-85.0, -30.0), vec2(70.0, -30.0)]), share(&[vec2(-85.0, -30.0), vec2(70.0, -30.0), vec2(-60.0, 45.0)]));
        assert!(share(&[vec2(-20.0, 0.0)]) < 0.55);
        assert!(share(&[vec2(-85.0, -30.0), vec2(70.0, -30.0), vec2(-60.0, 45.0), vec2(95.0, 40.0)]) >= 0.55);
    }

    #[test]
    fn no_flight_outlasts_ten_minutes() {
        let slowest = 0.55 + 0.45 * 120.0 / CRUISE;
        assert!(TANK / slowest * (1.0 + FUEL_CRATE * MAX_FUEL_CRATES as f32) <= 600.0);
    }

    /// Airborne at `p`, with nothing hostile left except what the test adds.
    fn quiet_at(p: Vec2) -> Game {
        let mut g = airborne();
        g.wave = 99;
        g.wave_clock = -999.0;
        g.escort_at = None;
        g.crate_clock = 999.0;
        g.pos = p;
        g
    }

    #[test]
    fn strafing_wipes_out_a_convoy_and_earns_bullets() {
        let mut g = quiet_at(Vec2::ZERO);
        g.guns.clear();
        let lead = g.sites.iter().position(|s| s.group == 0).unwrap();
        for _pass in 0..3 {
            g.heading = g.sites[lead + 2].heading + std::f32::consts::FRAC_PI_2;
            g.pos = g.sites[lead + 2].pos - dir(g.heading) * 600.0;
            for _ in 0..400 {
                g.tick(&Input { front: true, ..Default::default() }, DT);
            }
        }
        assert!(g.cleared[0], "{} destroyed", g.ground_kills);
        assert!(g.events.contains(&Ev::Crate) || g.crates.iter().any(|c| c.kind == 1));
        assert!(g.front < FRONT_MAX);
    }

    #[test]
    fn one_burning_tank_takes_the_whole_dump() {
        let mut g = quiet_at(Vec2::ZERO);
        let first = g.sites.iter().position(|s| s.group == 1).unwrap();
        g.wound(g.sites[first].pos, 1.0, 9.0);
        for _ in 0..200 {
            g.tick(&Input::default(), DT);
        }
        assert!(g.sites.iter().filter(|s| s.group == 1).all(|s| s.dead));
        assert!(g.cleared[1]);
        assert!(g.sites.iter().filter(|s| s.group != 1).all(|s| !s.dead));
    }

    #[test]
    fn storms_hide_us_from_fighters_and_flak() {
        let run = |cloud: bool| {
            let mut g = quiet_at(vec2(4000.0, 4000.0));
            g.storms[0].pos = g.pos;
            g.storms[0].r = if cloud { 4000.0 } else { 1.0 };
            for i in 0..4 {
                g.guns[i].pos = g.pos + dir(i as f32) * 100.0;
            }
            g.launch(Kind::Falke, vec2(0.0, -600.0));
            g.launch(Kind::Dorn, vec2(0.0, 600.0));
            for _ in 0..900 {
                g.turn = 3;
                g.tick(&Input::default(), DT);
            }
            g.hull
        };
        assert_eq!(run(true), 1.0);
        assert!(run(false) < 0.9);
    }

    #[test]
    fn flak_stays_inside_its_ring() {
        for (d, fires) in [(FLAK_REACH + 60.0, false), (150.0, true)] {
            let mut g = quiet_at(vec2(4000.0, 4000.0));
            g.guns.truncate(1);
            let mut shots = 0;
            for _ in 0..400 {
                g.guns[0].pos = g.pos + vec2(d, 0.0);
                g.tick(&Input::default(), DT);
                shots += g.events.iter().filter(|e| matches!(e, Ev::FlakShot(_))).count();
                g.events.clear();
            }
            assert_eq!(shots > 0, fires, "at {d}");
        }
    }

    #[test]
    fn balloons_hurt_but_can_be_shot_first() {
        for shoot in [false, true] {
            let mut g = quiet_at(vec2(4000.0, 4000.0));
            g.heading = 0.0;
            g.balloons.truncate(1);
            g.balloons[0].pos = g.pos - vec2(0.0, 500.0);
            for _ in 0..240 {
                g.tick(&Input { front: shoot, ..Default::default() }, DT);
            }
            assert!(!g.balloons[0].alive);
            assert_eq!(g.hull == 1.0, shoot);
        }
    }

    #[test]
    fn the_ace_runs_then_returns() {
        let mut g = quiet_at(vec2(0.0, -8000.0));
        g.launch(Kind::Ace, vec2(0.0, -500.0));
        g.foes[0].hp = 7.0;
        g.tick(&Input::default(), DT);
        assert!(g.foes[0].flee && g.ace_left.is_some());
        g.foes.clear();
        g.wave = 5;
        g.pos = route(0.9, 0.0);
        g.tick(&Input::default(), DT);
        assert!(g.foes.iter().any(|f| f.kind == Kind::Ace && !f.flee));
    }

    #[test]
    fn a_bomb_crate_adds_one_up_to_seven() {
        let mut g = quiet_at(vec2(4000.0, 4000.0));
        for want in [6, 7, 7] {
            g.crates.push(Crate { pos: g.pos, kind: 3, life: 9.0 });
            g.tick(&Input::default(), DT);
            assert_eq!(g.bombs, want);
        }
    }

    #[test]
    fn the_direct_line_passes_near_every_kind_of_target() {
        for level in 0..BUILT {
            let mut g = Game::new(level, 3);
            let mut best = vec![(f32::MAX, 0.0, 0.0); g.level.groups.len()];
            while !matches!(g.phase, Phase::Done(_)) && g.on_target == 0 {
                let mut i = g.autopilot();
                i.front = false;
                g.hull = 1.0;
                g.tick(&i, DT);
                for s in g.sites.iter().filter(|s| s.car().is_none()) {
                    let d = (s.pos - g.pos).length();
                    if d < best[s.group].0 {
                        best[s.group] = (d, rot(s.pos - g.pos, -g.heading).x, g.air_time);
                    }
                }
            }
            println!("level {level}, first hit at {:.0}s, nearest (distance, right, when): {best:?}", g.air_time);
            assert!(best.iter().all(|b| b.0 < 700.0));
        }
    }

    #[test]
    fn distance_counts_down_on_the_way_and_up_going_home() {
        let mut g = quiet_at(Vec2::ZERO);
        g.guns.clear();
        g.heading = bearing(TARGET);
        let mut last = (g.miles(), g.way());
        for _ in 0..5 {
            for _ in 0..300 {
                g.tick(&Input::default(), DT);
            }
            let now = (g.miles(), g.way());
            assert!(now.0 < last.0 - 0.1 && now.1 > last.1 + 0.01, "{last:?} to {now:?}");
            last = now;
        }
        g.heading = bearing(-TARGET);
        for _ in 0..300 {
            g.tick(&Input::default(), DT);
        }
        assert!(g.miles() > last.0);
        g.pos = TARGET;
        assert!(g.miles() < 0.01 && g.way() > 0.99);
    }

    /// Beside the armoured train at height, with every other enemy gone.
    fn by_the_train() -> Game {
        let mut g = airborne_in(1);
        g.wave = 99;
        g.wave_clock = -9999.0;
        g.escort_at = None;
        g.crate_clock = 9999.0;
        g.storms.clear();
        g.guns.clear();
        g.pos = g.target() + vec2(0.0, 3000.0);
        g
    }

    fn car(g: &Game, c: Car) -> usize {
        g.sites.iter().position(|s| s.what == What::Car(c) && !s.dead).unwrap()
    }

    #[test]
    fn the_train_waits_for_take_off_then_moves_and_the_arrow_follows() {
        let mut g = Game::new(1, 1);
        let at = g.target();
        for _ in 0..600 {
            g.tick(&Input::default(), DT);
        }
        assert_eq!(g.target(), at);
        let mut g = by_the_train();
        let (from, d) = (g.target(), g.miles());
        g.heading = bearing(g.target() - g.pos);
        for _ in 0..300 {
            g.tick(&Input::default(), DT);
        }
        let moved = (g.target() - from).length();
        assert!((moved - TRAIN * 5.0).abs() < 6.0, "moved {moved}");
        assert!(g.miles() < d);
        // Cars keep their spacing and the flak rides with its car.
        let cars: Vec<_> = g.sites.iter().filter(|s| s.car().is_some()).collect();
        assert!(cars.windows(2).all(|w| ((w[0].pos - w[1].pos).length() - 56.0).abs() < 8.0));
        let g = Game::new(1, 1);
        assert_eq!(g.guns.iter().filter(|x| x.car.is_some_and(|c| x.pos == g.sites[c].pos)).count(), 3);
    }

    #[test]
    fn wrecks_slow_the_train_and_losing_the_engine_stops_it() {
        let mut g = by_the_train();
        assert_eq!(g.train_speed(), TRAIN);
        let i = car(&g, Car::Armour);
        g.blast(g.sites[i].pos);
        for _ in 0..60 {
            g.tick(&Input::default(), DT);
        }
        assert!(g.sites[i].dead && g.train_speed() < TRAIN && g.train_speed() > 0.0);
        assert!(g.tunnel().is_some());
        let i = car(&g, Car::Engine);
        g.blast(g.sites[i].pos);
        for _ in 0..60 {
            g.tick(&Input::default(), DT);
        }
        assert_eq!((g.train_speed(), g.tunnel()), (0.0, None));
        let at = g.target();
        for _ in 0..60 {
            g.tick(&Input::default(), DT);
        }
        assert_eq!(g.target(), at);
    }

    #[test]
    fn three_hits_on_the_explosive_cars_finish_the_train_and_two_do_not() {
        let mut g = by_the_train();
        for n in 1..=3 {
            let i = g.sites.iter().position(|s| !s.dead && matches!(s.car(), Some(Car::Shells | Car::Fuel))).unwrap();
            g.blast(g.sites[i].pos);
            for _ in 0..90 {
                g.tick(&Input::default(), DT);
            }
            println!("after {n}: {:.2} of what is needed", g.target_done());
            assert_eq!(g.won.is_some(), n == 3);
        }
        assert_eq!(g.on_target, 3);
        for _ in 0..400 {
            g.tick(&Input::default(), DT);
        }
        assert_eq!(g.phase, Phase::Done(End::Won));
    }

    #[test]
    fn bullets_alone_barely_mark_the_armour() {
        let mut g = by_the_train();
        for c in [Car::Engine, Car::Armour, Car::Shells] {
            let i = car(&g, c);
            for _ in 0..30 {
                g.wound(g.sites[i].pos, 1.0, 1.0);
            }
            assert!(g.sites[i].fuse.is_none(), "{c:?}");
        }
    }

    #[test]
    fn the_train_escapes_if_left_alone_before_the_fuel_is_gone() {
        let mut g = by_the_train();
        let left = g.tunnel().unwrap();
        println!("{left:.0}s to the tunnel");
        assert!(left > 300.0 && left < 420.0);
        g.pos = vec2(40_000.0, 40_000.0);
        while g.phase == Phase::Flying && g.air_time < 600.0 {
            g.fuel = 1.0;
            g.tick(&Input::default(), DT);
        }
        assert_eq!(g.phase, Phase::Done(End::Escaped));
        assert!(g.tips[5] && g.tips[6]);
    }

    #[test]
    fn guns_leave_gaps_to_fly_through() {
        // Nowhere on the way out should more than three rings overlap.
        let g = Game::new(1, 1);
        for i in 0..200 {
            for side in [-200.0, 0.0, 200.0] {
                let p = chase(i as f32 / 200.0, side);
                let n = g.guns.iter().filter(|x| x.car.is_none() && (x.pos - p).length() < FLAK_REACH).count();
                assert!(n <= 3, "{n} rings at {p}");
            }
        }
    }

    /// Over the engine works with nothing hostile about.
    fn by_the_works() -> Game {
        let mut g = airborne_in(2);
        g.wave = 99;
        g.wave_clock = -9999.0;
        g.escort_at = None;
        g.crate_clock = 9999.0;
        g.storms.clear();
        g.balloons.clear();
        g.guns.clear();
        g.scrambled = true;
        g.pos = WORKS + vec2(0.0, 1200.0);
        g
    }

    #[test]
    fn the_works_take_four_good_bombs_and_halls_take_two_each() {
        let items = works_items();
        let halls = [vec2(-260.0, -102.0); 2];
        assert!(!wrecked(&items[0], &halls[..1]) && !wrecked(&items[1], &halls[..1]));
        assert!(wrecked(&items[0], &halls) && wrecked(&items[1], &halls));
        let mut g = by_the_works();
        for (n, a) in g.level.aims.iter().take(4).enumerate() {
            assert!(g.won.is_none(), "won after {n}");
            g.blast(WORKS + *a);
            println!("works after {}: {:.2}", n + 1, g.target_done());
            g.tick(&Input::default(), DT);
        }
        assert!(g.won.is_some());
        assert_eq!(g.on_target, 4);
    }

    #[test]
    fn smoke_hides_the_works_until_the_pots_are_shot_up() {
        let mut g = by_the_works();
        g.heading = 0.0;
        for _ in 0..300 {
            g.tick(&Input::default(), DT);
        }
        assert!(g.haze.len() == 6 && g.haze.iter().all(|h| h.2 == 1.0));
        let pots: Vec<Vec2> = g.sites.iter().filter(|s| s.what == What::Smoker).map(|s| s.pos).collect();
        for p in pots {
            for _ in 0..5 {
                g.wound(p, 1.0, 1.0);
            }
        }
        for _ in 0..300 {
            g.tick(&Input::default(), DT);
        }
        assert!(g.haze.iter().all(|h| h.2 == 0.0));
        assert!(g.crates.iter().any(|c| c.kind == 3) || g.bombs == 6);
    }

    #[test]
    fn aircraft_left_on_the_strip_come_after_us() {
        for left in [0, 2, 6] {
            let mut g = by_the_works();
            g.scrambled = false;
            let group = g.level.scramble.unwrap();
            let all: Vec<usize> = (0..g.sites.len()).filter(|i| g.sites[*i].group == group).collect();
            for i in &all[left..] {
                g.sites[*i].dead = true;
            }
            g.tick(&Input::default(), DT);
            assert_eq!(g.foes.len(), left.min(2));
            g.tick(&Input::default(), DT);
            assert_eq!(g.foes.len(), left.min(2));
        }
    }

    /// Below the dam with nothing hostile about.
    fn by_the_dam() -> Game {
        let mut g = airborne_in(3);
        g.wave = 99;
        g.wave_clock = -9999.0;
        g.escort_at = None;
        g.crate_clock = 9999.0;
        g.storms.clear();
        g.balloons.clear();
        g.guns.clear();
        g.pos = EISENTAL + vec2(0.0, 1200.0);
        g
    }

    #[test]
    fn four_bombs_in_the_middle_break_the_dam_and_the_ends_count_half() {
        let mut g = by_the_dam();
        g.blast(EISENTAL + vec2(0.0, 420.0));
        g.blast(EISENTAL + vec2(0.0, -420.0));
        assert_eq!((g.target_done(), g.on_target), (0.0, 0));
        // Near the end of the wall.
        g.blast(EISENTAL + vec2(250.0, 125.0));
        assert_eq!(g.target_done(), 0.125);
        for n in 0..4 {
            g.tick(&Input::default(), DT);
            assert!(g.won.is_none(), "broken after {n}");
            g.blast(EISENTAL + g.level.aims[n]);
        }
        g.tick(&Input::default(), DT);
        assert!(g.won.is_some());
        assert_eq!(g.on_target, 5);
    }

    #[test]
    fn wind_carries_us_and_the_bombsight_allows_for_it() {
        let mut g = by_the_dam();
        g.heading = 0.0;
        for _ in 0..600 {
            g.tick(&Input::default(), DT);
        }
        assert!(g.wind.length() > 5.0);
        // The nose stays put; only our path over the ground bends.
        assert_eq!((g.heading, g.turn), (0.0, 0));
        assert!((g.vel() - dir(0.0) * g.mph * PX_PER_MPH - g.wind).length() < 0.01);
        let aim = g.impact();
        g.tick(&Input { bomb: true, ..Default::default() }, DT);
        while !g.falling.is_empty() {
            g.tick(&Input::default(), DT);
        }
        let Some(Ev::Blast { pos, .. }) = g.events.iter().find(|e| matches!(e, Ev::Blast { .. })) else { panic!() };
        assert!((*pos - aim).length() < 6.0);
        // Nowhere else is it windy.
        let mut g = Game::new(0, 1);
        g.phase = Phase::Flying;
        g.pos = route(0.8, 0.0);
        g.tick(&Input::default(), DT);
        assert_eq!(g.wind, Vec2::ZERO);
    }

    #[test]
    fn gunboats_keep_to_the_lake_and_carry_their_guns() {
        let mut g = Game::new(3, 1);
        let lake = &crate::level::layout(3).rivers[0];
        for _ in 0..600 {
            g.ground(1.0);
            for x in g.guns.iter().filter(|x| x.car.is_some()) {
                assert!(lake.gap(x.pos) < -20.0, "aground at {}", x.pos - EISENTAL);
            }
        }
        assert_eq!(g.guns.iter().filter(|x| x.car.is_some()).count(), 3);
        let i = g.sites.iter().position(|s| s.what == What::Gunboat).unwrap();
        g.wound(g.sites[i].pos, 1.0, 9.0);
        for _ in 0..60 {
            g.ground(DT);
        }
        assert_eq!(g.guns.iter().filter(|x| x.car.is_some() && x.alive).count(), 2);
    }

    #[test]
    fn whole_missions() {
        let n = 40;
        for level in 0..BUILT {
            let (mut won, mut lost_unarmed, mut escorts, mut hull) = (0, 0, 0, 0.0);
            let runs: Vec<_> = (0..n).map(|s| std::thread::spawn(move || (Game::new(level, s).escort_at.is_some(), mission(level, s, true), mission(level, s, false)))).collect();
            for (s, r) in runs.into_iter().enumerate() {
                let (e, g, u) = r.join().unwrap();
                println!("{level}/{s}: {:?} air {:.0}s hull {:.2} fuel {:.2} bombs left {} dropped {} hits {} done {:.2} kills {} ground {} flak {} front {} rear {} | unarmed {:?} hull {:.2}", g.phase, g.air_time, g.hull, g.fuel, g.bombs, g.dropped, g.on_target, g.target_done(), g.kills, g.ground_kills, g.flak_kills, g.front, g.rear, u.phase, u.hull);
                assert!(g.air_time <= 600.0);
                won += (g.phase == Phase::Done(End::Won)) as i32;
                lost_unarmed += (u.phase == Phase::Done(End::ShotDown)) as i32;
                escorts += e as i32;
                hull += g.hull / n as f32;
            }
            println!("level {level}: won {won}/{n}, unarmed shot down {lost_unarmed}/{n}, escorts {escorts}/{n}, mean hull left {hull:.2}");
            assert!(won * 10 >= n as i32 * [7, 6, 6, 6][level], "too hard: {won}/{n}");
            assert!(won > n as i32 - lost_unarmed || lost_unarmed > 0, "guns make no difference");
            assert!(escorts > 0 && escorts * 2 < n as i32);
        }
    }
}
