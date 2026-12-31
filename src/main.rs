//! Bomber 27: landing page, the flight, and the design sheets it was built from.

mod aircraft;
mod audio;
mod build;
mod fx;
mod game;
mod level;
mod rng;
mod save;
mod ui;
mod util;
mod world;

use aircraft::Aircraft;
use audio::Audio;
use fx::Fx;
use game::{End, Ev, Game, Input, Phase};
use level::{Sky, BUILT, CAMPAIGNS, TESTING};
use macroquad::prelude::*;
use ui::*;
use util::*;
use world::*;

const VW: f32 = 1280.0;
const VH: f32 = 720.0;
/// The scene is drawn at twice the size and scaled down for smooth edges.
const SS: f32 = 2.0;
/// Where the bomber sits on screen: low enough to see what is ahead.
const SEAT: Vec2 = Vec2::new(640.0, 410.0);

fn window_conf() -> Conf {
    Conf { window_title: "Bomber 27".to_owned(), window_width: VW as i32, window_height: VH as i32, ..Default::default() }
}

fn country() -> Layout {
    Layout {
        seed: 27,
        forest: 0.44,
        rivers: vec![Path::new(&[(-4000.0, -1500.0, 80.0), (-2200.0, -1150.0, 90.0), (-900.0, -1420.0, 100.0), (300.0, -1250.0, 110.0), (1500.0, -1650.0, 110.0), (4000.0, -1300.0, 130.0)])],
        roads: vec![
            Path::new(&[(-3500.0, -700.0, 13.0), (-1500.0, -760.0, 13.0), (-500.0, -900.0, 13.0), (60.0, -1900.0, 13.0), (560.0, -2500.0, 13.0), (1000.0, -3600.0, 13.0), (900.0, -5000.0, 13.0)]),
            Path::new(&[(-3000.0, -2700.0, 11.0), (-1200.0, -2300.0, 11.0), (560.0, -2500.0, 11.0), (2200.0, -2150.0, 11.0), (4000.0, -2500.0, 11.0)]),
        ],
        rails: vec![Path::new(&[(-4000.0, -3300.0, 20.0), (-1800.0, -3050.0, 20.0), (-300.0, -3250.0, 20.0), (1200.0, -3000.0, 20.0), (3000.0, -3500.0, 20.0)])],
        towns: vec![
            Town { pos: vec2(560.0, -2500.0), r: 400.0, rot: 0.12, city: false },
            Town { pos: vec2(1000.0, -3900.0), r: 900.0, rot: -0.2, city: true },
        ],
        mountains: vec![(vec2(-2600.0, -5200.0), 2100.0)],
        pieces: vec![(Piece::Airfield, vec2(0.0, 0.0), 0.0), (Piece::RailYard(0), vec2(-1050.0, -3155.0), -0.06)],
        ..Default::default()
    }
}

/// A target on its own patch of country, for the target sheet.
fn proving_ground(p: Piece) -> Layout {
    let mut l = Layout { seed: 40, forest: 0.40, pieces: vec![(p, Vec2::ZERO, 0.0)], ..Default::default() };
    match p {
        Piece::RailYard(_) => l.rails.push(Path::new(&[(-1500.0, 60.0, 20.0), (-700.0, 0.0, 20.0), (0.0, 0.0, 20.0), (700.0, 0.0, 20.0), (1500.0, -60.0, 20.0)])),
        Piece::Factory(_) => l.roads.push(Path::new(&[(-1500.0, 120.0, 13.0), (-500.0, 60.0, 13.0), (0.0, 42.0, 13.0), (500.0, 30.0, 13.0), (1500.0, -60.0, 13.0)])),
        Piece::Dam(s) => {
            l.rivers.push(Path::new(&[(-200.0, -1700.0, 330.0), (90.0, -900.0, 300.0), (-60.0, -420.0, 400.0), (20.0, -170.0, 300.0), (0.0, 34.0, 356.0)]));
            l.rivers.push(Path::new(&[(0.0, 20.0, if s == 2 { 200.0 } else { 90.0 }), (0.0, 200.0, if s == 2 { 170.0 } else { 80.0 }), (90.0, 600.0, 90.0), (-100.0, 1500.0, 90.0)]));
            l.mountains.push((Vec2::ZERO, 1500.0));
        }
        _ => {}
    }
    l
}

/// A flight in progress and the ground beneath it.
struct Play {
    game: Game,
    ground: World,
    lamps: Vec<Lamp>,
    paused: bool,
}

impl Play {
    /// Campaign `n` from the runway, on fresh ground.
    fn new(n: usize, seed: u64, font: &Font) -> Self {
        let ground = World::new(level::layout(n), font);
        let game = Game::new(n, seed);
        Play { lamps: if game.level.sky != Sky::Day { ground.layout.lamps() } else { vec![] }, game, ground, paused: false }
    }
}

struct App {
    page: usize,
    pick: usize,
    t: f32,
    ui: Ui,
    art: Aircraft,
    fx: Fx,
    world: World,
    /// Worlds drawn into panels this frame; kept until the frame is flushed.
    spent: Vec<World>,
    panels: Vec<Spr>,
    panels_for: usize,
    play: Play,
    audio: Audio,
    /// How many campaigns have been won, first to last.
    won: usize,
    auto: bool,
}

impl App {
    /// Ground seen through a window of `w` by `h`, baked once.
    fn view(world: &mut World, w: f32, h: f32, cam: Vec2, heading: f32, zoom: f32) -> Spr {
        bake(w, h, SS, || xf(Vec2::ZERO, 0.0, zoom, || world.draw(cam, heading, vec2(w, h).length() / 2.0 / zoom, true)))
    }

    fn prepare(&mut self) {
        self.spent.clear();
        if self.panels_for == self.page {
            return;
        }
        self.panels_for = self.page;
        self.panels.clear();
        let font = self.ui.b.clone();
        match self.page {
            2 => self.panels.push(Self::view(&mut self.world, 1280.0, 600.0, vec2(-1900.0, -420.0), 0.3, 0.85)),
            3 => self.panels.push(Self::view(&mut self.world, 1280.0, 600.0, vec2(2300.0, -650.0), -0.5, 0.85)),
            4 => {
                for (c, a, z) in [(vec2(-2300.0, -500.0), 0.2, 0.62), (vec2(560.0, -2480.0), 0.35, 0.62), (vec2(1080.0, -3900.0), 0.1, 0.55), (vec2(-2600.0, -5200.0), 0.0, 0.30), (vec2(-220.0, -1330.0), -0.3, 0.8), (vec2(30.0, -60.0), 1.5708, 0.36)] {
                    self.panels.push(Self::view(&mut self.world, 400.0, 280.0, c, a, z));
                }
            }
            5 => {
                for f in [Piece::RailYard as fn(u8) -> Piece, Piece::Factory, Piece::Dam] {
                    for s in 0..3 {
                        let p = f(s);
                        let mut w = World::new(proving_ground(p), &font);
                        let (y, z) = match p { Piece::RailYard(_) => (0.0, 0.56), Piece::Factory(_) => (0.0, 0.62), _ => (15.0, 0.50) };
                        self.panels.push(Self::view(&mut w, 400.0, 188.0, vec2(0.0, y), 0.0, z));
                        self.spent.push(w);
                    }
                }
            }
            6 => {
                self.panels.push(Self::view(&mut self.world, 1000.0, 188.0, vec2(-1700.0, -500.0), 0.4, 0.9));
                self.panels.push(Self::view(&mut self.world, 1000.0, 188.0, vec2(1800.0, -900.0), 0.0, 0.9));
                self.panels.push(Self::view(&mut self.world, 1000.0, 188.0, vec2(-2500.0, -300.0), 1.1, 0.9));
            }
            _ => {}
        }
    }

    fn take_off(&mut self, n: usize, seed: u64) {
        let old = std::mem::replace(&mut self.play, Play::new(n, seed, &self.ui.b));
        self.spent.push(old.ground);
        self.pick = n;
        self.page = 7;
    }

    /// Built, and everything before it won (or we are testing).
    fn open(&self, n: usize) -> bool {
        n < BUILT && (TESTING || n <= self.won)
    }

    fn keys(&mut self) {
        let hit = is_key_pressed;
        if hit(KeyCode::M) {
            self.audio.muted = !self.audio.muted;
        }
        if hit(KeyCode::Escape) {
            self.page = 1;
        }
        let seed = (macroquad::miniquad::date::now() * 1000.0) as u64;
        match self.page {
            1 => {
                let old = self.pick;
                if hit(KeyCode::Down) {
                    self.pick = (self.pick + 1) % 4;
                }
                if hit(KeyCode::Up) {
                    self.pick = (self.pick + 3) % 4;
                }
                if self.pick != old {
                    self.audio.click();
                }
                if hit(KeyCode::Enter) && self.open(self.pick) {
                    self.audio.click();
                    self.take_off(self.pick, seed);
                }
            }
            7 => match self.play.game.phase {
                Phase::Done(end) => {
                    if hit(KeyCode::Enter) {
                        self.audio.click();
                        let n = self.play.game.level.n;
                        if end != End::Won {
                            self.take_off(n, seed);
                        } else if self.open(n + 1) {
                            self.take_off(n + 1, seed);
                        } else {
                            self.pick = (n + 1) % CAMPAIGNS.len();
                            self.page = 1;
                        }
                    }
                }
                _ => {
                    if hit(KeyCode::P) {
                        self.play.paused = !self.play.paused;
                    }
                }
            },
            _ => {
                if hit(KeyCode::Tab) {
                    self.page = if self.page == 6 { 2 } else { self.page + 1 };
                }
            }
        }
    }

    fn step(&mut self, dt: f32) {
        let mut level = 0.0;
        let mut power = 0.0;
        let (mut front, mut rear) = (false, false);
        let mut others = (0.0f32, 0.0f32);
        if self.page == 7 && !self.play.paused {
            let hit = is_key_pressed;
            let input = if self.auto {
                self.play.game.autopilot()
            } else {
                Input {
                    left: hit(KeyCode::Left),
                    right: hit(KeyCode::Right),
                    up: hit(KeyCode::Up),
                    down: hit(KeyCode::Down),
                    front: is_key_down(KeyCode::Space),
                    rear: is_key_down(KeyCode::R),
                    bomb: hit(KeyCode::B),
                }
            };
            let g = &mut self.play.game;
            g.tick(&input, dt);
            for e in &g.events {
                if let Ev::Blast { pos, yard } = e {
                    self.play.ground.bombed(*pos, *yard);
                }
            }
            self.audio.events(&g.events);
            g.events.clear();
            if g.phase == Phase::Done(End::Won) && g.level.n >= self.won && !self.auto {
                self.won = g.level.n + 1;
                save::store(self.won);
            }
            front = g.front_on;
            rear = g.rear_on;
            // Loudest other aircraft, and whether it is coming or going.
            for f in g.foes.iter().chain(&g.escorts).filter(|f| f.dying == 0.0) {
                let to = g.pos - f.pos;
                let near = (1.0 - to.length() / 1300.0).max(0.0).powf(1.3);
                if near > others.0 {
                    others = (near, (f.vel - g.vel()).dot(to.normalize_or_zero()) / 200.0);
                }
            }
            if matches!(g.phase, Phase::Done(_)) {
                others.0 = 0.0;
            }
            power = ((g.mph - 60.0) / 200.0).clamp(0.0, 1.0);
            level = match g.phase {
                Phase::Runway => if g.want > 0.0 { 1.0 } else { 0.5 },
                Phase::Flying => 1.0,
                Phase::Falling(End::NoFuel, _) => 0.0,
                Phase::Falling(..) => 0.5,
                Phase::Done(_) => 0.0,
            };
        } else if self.page == 1 {
            level = 0.25;
            power = 0.4;
        }
        self.audio.update(dt, level, power, others, front, rear, self.page == 1);
    }

    fn clouds(&self, cam: Vec2, heading: f32, seat: Vec2, height: f32, seed: i64, c: Color) {
        // Clouds sit nearer than the ground, so they slide past faster.
        let at = cam * height;
        let g = 620.0;
        let (ci, cj) = ((at.x / g).floor() as i64, (at.y / g).floor() as i64);
        for j in cj - 2..=cj + 2 {
            for i in ci - 2..=ci + 2 {
                let h = |k: i64| hash2(i * 3 + seed, j * 5 + k, 900);
                if h(0) < 0.42 {
                    let p = vec2(i as f32 + h(1), j as f32 + h(2)) * g;
                    let s = seat + rot(p - at, -heading);
                    let size = vec2(170.0 + 150.0 * h(3), 120.0 + 90.0 * h(4));
                    self.fx.cloud(s, size, (h(5) * 40.0) as usize, h(6) * 6.28 - heading, c);
                }
            }
        }
    }

    fn draw(&mut self) {
        match self.page {
            1 => self.landing(),
            2 => self.sheet_ours(),
            3 => self.sheet_theirs(),
            4 => self.sheet_scenery(),
            5 => self.sheet_targets(),
            6 => self.sheet_hits(),
            _ => self.flight(),
        }
    }

    fn landing(&mut self) {
        let t = self.t;
        let heading = 0.5 + (t * 0.09).sin() * 0.45;
        let cam = vec2(-1250.0 + (t * 0.05).sin() * 900.0, -1180.0 - (t * 0.031).sin() * 300.0);
        let seat = vec2(900.0, 335.0);
        xf(seat, 0.0, 1.0, || self.world.draw(cam, heading, 1000.0, false));
        let sh = rot(SUN, -heading) * 150.0;
        self.art.bomber.draw(seat + sh, 0.0, 1.0, Color::new(0.0, 0.02, 0.06, 0.42));
        self.clouds(cam * 2.0 + vec2(0.0, -t * 60.0), heading, seat, 1.4, 3, alpha(WHITE, 0.85));
        for (p, k) in [(vec2(1140.0, 575.0), 0.0), (vec2(1040.0, 650.0), 2.0)] {
            let q = p + vec2((t * 0.7 + k).sin() * 7.0, (t * 0.9 + k).cos() * 6.0);
            self.art.draw_fighter(&self.art.escort, q, 0.0, 1.35, t);
        }
        self.art.draw_bomber(seat + vec2((t * 0.5).sin() * 5.0, (t * 0.37).cos() * 5.0), 2.0, (t * 0.09).cos() * 0.3, 0, t, 0.0, (t * 0.6).sin() * 0.3);

        let n = hex(NAVY);
        draw_rectangle(0.0, 0.0, 360.0, VH, alpha(n, 0.93));
        gradient_h(360.0, 0.0, 330.0, VH, alpha(n, 0.93), alpha(n, 0.0));
        gradient_v(0.0, 590.0, VW, 130.0, alpha(n, 0.0), alpha(n, 0.9));
        let (cream, red) = (hex(CREAM), hex(SIGNAL));
        stencil("BOMBER", 64.0, 62.0, 84.0, cream);
        stencil("27", 64.0, 164.0, 168.0, red);

        let dim = alpha(cream, 0.72);
        let ui = &self.ui;
        ui.cond("Four engines, five bombs, one compass.", 312.0, 312.0, 19.0, cream);
        ui.cond("Find the target and flatten it.", 312.0, 332.0, 19.0, cream);

        for (i, (name, what)) in CAMPAIGNS.iter().enumerate() {
            let y = 372.0 + i as f32 * 52.0;
            let on = i == self.pick;
            if on {
                rrect(56.0, y - 4.0, 448.0, 48.0, 6.0, if self.open(i) { red } else { alpha(cream, 0.16) });
            }
            let open = self.open(i);
            let c = if open { cream } else { alpha(cream, 0.62) };
            ui.text(&format!("{}", i + 1), 72.0, y + 29.0, 26.0, c);
            ui.text(name, 106.0, y + 17.0, 18.0, c);
            ui.cond(what, 106.0, y + 35.0, 14.0, c);
            let state = if i < self.won { "Won" } else if open { "" } else if i >= BUILT && (TESTING || i <= self.won) { "Not built yet" } else { "Locked" };
            ui.right(state, 488.0, y + 26.0, 13.0, alpha(cream, if open { 0.9 } else { 0.55 }));
        }
        let w = ui.key(64.0, 614.0, "ENTER");
        ui.text(if self.open(self.pick) { "Take off" } else if self.pick >= BUILT && (TESTING || self.pick <= self.won) { "This campaign is not built yet" } else { "Finish the campaign before it first" }, 64.0 + w + 12.0, 614.0, 18.0, cream);

        let mut x = 64.0;
        for (keys, what) in [(&["LEFT", "RIGHT"][..], "turn"), (&["UP", "DOWN"][..], "airspeed"), (&["SPACE"][..], "front guns"), (&["R"][..], "tail turret"), (&["B"][..], "drop bomb"), (&["P"][..], "pause"), (&["M"][..], "mute")] {
            for k in keys {
                x += ui.key(x, 672.0, k) + 5.0;
            }
            ui.text(what, x + 3.0, 672.0, 14.0, cream);
            x += ui.width(what, 14.0) + 26.0;
        }
        ui.cond("© Gideon Vos 2026", 64.0, 704.0, 13.0, dim);
    }

    fn header(&self, title: &str, note: &str) {
        clear_background(hex(NAVY));
        self.ui.text(title, 28.0, 42.0, 28.0, hex(CREAM));
        self.ui.cond(note, 28.0, 66.0, 16.0, alpha(hex(CREAM), 0.8));
        self.ui.right(&format!("{} of 6", self.page), 1252.0, 40.0, 14.0, alpha(hex(CREAM), 0.7));
        self.ui.right("Tab for the next sheet", 1252.0, 62.0, 13.0, alpha(hex(CREAM), 0.7));
    }

    fn label(&self, x: f32, y: f32, name: &str, note: &str) {
        let w = self.ui.width(name, 15.0).max(measure_text(note, Some(&self.ui.c), 26, 0.5).width) + 22.0;
        let h = if note.is_empty() { 26.0 } else { 42.0 };
        self.ui.plate(x - w / 2.0, y, w, h);
        self.ui.mid(name, x, y + 18.0, 15.0, hex(CREAM));
        if !note.is_empty() {
            let nw = measure_text(note, Some(&self.ui.c), 26, 0.5).width;
            self.ui.cond(note, x - nw / 2.0, y + 34.0, 13.0, alpha(hex(CREAM), 0.85));
        }
    }

    fn shadowed(&self, s: &Spr, p: Vec2, a: f32, k: f32) {
        s.draw(p + vec2(16.0, 22.0), a, k, Color::new(0.0, 0.02, 0.06, 0.32));
        self.art.draw_fighter(s, p, a, k, self.t);
    }

    fn sheet_ours(&self) {
        self.header("Our side", "Bare metal with red tips, so friends stand out over fields, snow and city");
        self.panels[0].draw(vec2(640.0, 400.0), 0.0, 1.0, WHITE);
        let t = self.t;
        for (i, (n, d)) in [("Bomber 27", "nose guns, tail turret, five bombs"), ("Shot up", "holes in the skin"), ("Barely flying", "engine out and burning")].iter().enumerate() {
            let p = vec2([310.0, 760.0, 1090.0][i], [285.0, 240.0, 240.0][i]);
            let k = [1.85, 1.15, 1.15][i];
            self.art.bomber.draw(p + vec2(30.0, 42.0) * k * 0.7, 0.0, k, Color::new(0.0, 0.02, 0.06, 0.34));
            if i == 2 {
                self.fx.smoke(p + vec2(42.0, -40.0), vec2(0.05, 1.0), 170.0, 13.0, t, 0.9);
            }
            self.art.draw_bomber(p, k, 0.0, i, t, 0.0, (t * 0.8).sin() * 0.4);
            if i == 2 {
                self.fx.flame(p + vec2(42.0, -44.0), vec2(0.0, 1.0), 62.0, 11.0, t);
            }
            self.label(p.x, [508.0, 372.0, 372.0][i], n, d);
        }
        for (x, y) in [(660.0, 520.0), (745.0, 560.0), (830.0, 520.0)] {
            self.shadowed(&self.art.escort, vec2(x, y), 0.0, 1.1);
        }
        self.label(745.0, 630.0, "Escort flight", "turns up now and then to help");
        for (i, n) in ["Repairs", "Bullets", "Fuel"].iter().enumerate() {
            let p = vec2(970.0 + i as f32 * 100.0, 555.0);
            self.ui.crate_icon(p, 1.25, i);
            self.label(p.x, 630.0, n, "");
        }
        self.art.bomb.draw(vec2(560.0, 560.0), 0.0, 2.6, WHITE);
        self.label(560.0, 630.0, "Bomb", "five aboard");
    }

    fn sheet_theirs(&self) {
        self.header("Their side", "Dark paint and yellow noses. Each type asks for a different answer");
        self.panels[0].draw(vec2(640.0, 400.0), 0.0, 1.0, WHITE);
        let a = &self.art;
        for (s, x, n, d) in [(&a.falke, 220.0, "Falke", "fast and fragile, dives from the side"), (&a.dorn, 600.0, "Dorn", "radial engine, cannon, soaks up hits"), (&a.zwilling, 1010.0, "Zwilling", "twin engines, has its own tail gunner")] {
            self.shadowed(s, vec2(x, 215.0), 0.0, 2.2);
            self.label(x, 345.0, n, d);
        }
        let g = vec2(220.0, 540.0);
        xf(g, 0.0, 1.9, || {
            build::sandbags(24.0);
            xf(Vec2::ZERO, 0.5, 1.0, build::flak_gun);
        });
        self.fx.muzzle(g + vec2(0.5f32.sin(), -0.5f32.cos()) * 64.0, vec2(0.5f32.sin(), -0.5f32.cos()), 17.0);
        self.label(g.x, 630.0, "Flak gun", "rings the target, bomb it to silence it");
        xf(vec2(600.0, 540.0), 0.0, 1.9, || {
            build::sandbags(24.0);
            build::flak_wreck();
        });
        self.label(600.0, 630.0, "Flak gun, bombed", "stays knocked out");
        for (i, k) in [0.05, 0.25, 0.6].iter().enumerate() {
            self.fx.flak(vec2(880.0 + i as f32 * 130.0, 540.0), *k, 34.0, 8 + i as u64);
        }
        self.label(1010.0, 630.0, "Flak burst", "a flash, then smoke that thins and drifts");
    }

    fn sheet_scenery(&self) {
        self.header("Scenery", "One continuous seeded landscape, seen here through six windows");
        for (i, n) in ["Farmland", "Village", "City", "Snowy mountains", "Rivers and bridges", "Home airfield"].iter().enumerate() {
            let c = vec2(228.0 + (i % 3) as f32 * 412.0, 226.0 + (i / 3) as f32 * 306.0);
            self.panels[i].draw(c, 0.0, 1.0, WHITE);
            self.label(c.x - 192.0 + self.ui.width(n, 15.0) / 2.0 + 19.0, c.y + 106.0, n, "");
        }
    }

    fn sheet_targets(&self) {
        self.header("Targets", "Intact, damaged, destroyed. What you hit stays hit when you come round again");
        for i in 0..9 {
            let c = vec2(228.0 + (i % 3) as f32 * 412.0, 178.0 + (i / 3) as f32 * 200.0);
            self.panels[i].draw(c, 0.0, 1.0, WHITE);
            if i % 3 > 0 {
                let k = (i % 3) as f32;
                for j in 0..(i % 3) * 2 {
                    let p = c + vec2(hash2(i as i64, j as i64, 4) * 130.0 - 65.0, hash2(i as i64, j as i64, 6) * 60.0 - 30.0);
                    if i < 6 {
                        self.fx.smoke(p, vec2(0.5, -0.4), 70.0 + 20.0 * k, 9.0 + 3.0 * k, self.t + j as f32, 0.95);
                        self.fx.flame(p, vec2(0.4, -0.5), 16.0, 6.0, self.t + j as f32);
                    }
                }
            }
            let n = format!("{}, {}", ["Goods yard", "Factory", "Dam"][i / 3], ["intact", "damaged", "destroyed"][i % 3]);
            self.label(c.x - 192.0 + self.ui.width(&n, 15.0) / 2.0 + 19.0, c.y + 60.0, &n, "");
        }
    }

    fn sheet_hits(&self) {
        self.header("Hits", "Three moments, left to right. The game plays them in motion");
        let rows = [("Guns on a fighter", "sparks, fire, break-up"), ("Bomb on a flak gun", "drop, blast, crater"), ("Flak on Bomber 27", "burst, near miss, damage")];
        for (i, (n, d)) in rows.iter().enumerate() {
            let y = 178.0 + i as f32 * 204.0;
            self.panels[i].draw(vec2(752.0, y), 0.0, 1.0, WHITE);
            self.ui.text(n, 28.0, y - 4.0, 19.0, hex(CREAM));
            self.ui.cond(d, 28.0, y + 18.0, 16.0, alpha(hex(CREAM), 0.8));
        }
        let (t, x) = (self.t, |i: usize| 352.0 + i as f32 * 200.0);
        // Fighter: hit, burning, exploding, falling smoke.
        let y = 178.0;
        for i in 0..2 {
            let p = vec2(x(i), y + 8.0);
            if i == 1 {
                self.fx.smoke(p, vec2(0.15, 1.0), 85.0, 11.0, t, 0.95);
            }
            self.art.draw_fighter(&self.art.falke, p, 0.0, 1.3, t);
            if i == 0 {
                for k in 0..3 {
                    self.fx.tracer(p + vec2(-86.0 + k as f32 * 30.0, -58.0 + k as f32 * 19.0), vec2(0.84, 0.54), hex(0xffc94f));
                }
                self.fx.sparks(p + vec2(4.0, -4.0), 17.0, 3);
            } else {
                self.fx.flame(p + vec2(0.0, -26.0), vec2(0.1, 1.0), 62.0, 10.0, t);
            }
        }
        for (i, k) in [0.10, 0.34, 0.72].iter().enumerate() {
            self.fx.explosion(vec2(x(i + 2), y), *k, 46.0, 21);
        }
        // Bomb on flak.
        let y = 382.0;
        for i in 0..5 {
            let p = vec2(x(i), y + 8.0);
            xf(p, 0.0, 1.2, || {
                build::sandbags(24.0);
                if i < 2 { xf(Vec2::ZERO, -0.4, 1.0, build::flak_gun) } else { build::flak_wreck() }
            });
            match i {
                0 => {
                    self.art.bomb.draw(p + vec2(52.0, -10.0), 0.0, 1.0, Color::new(0.0, 0.0, 0.0, 0.35));
                    self.art.bomb.draw(p + vec2(26.0, -46.0), 0.0, 1.8, WHITE);
                }
                4 => self.fx.smoke(p, vec2(0.6, -0.8), 90.0, 13.0, t, 0.9),
                _ => self.fx.ground_blast(p, [0.0, 0.10, 0.32, 0.66][i], 48.0, 5),
            }
        }
        // Flak on us.
        let y = 586.0;
        for (i, k) in [0.05, 0.3].iter().enumerate() {
            self.fx.flak(vec2(x(i), y), *k, 36.0, 4);
        }
        let p = vec2(x(2) + 100.0, y);
        self.art.draw_bomber(p, 0.85, 0.0, 1, t, 0.0, 0.0);
        self.fx.flak(p + vec2(-104.0, -30.0), 0.35, 26.0, 12);
        self.fx.flak(p + vec2(62.0, -6.0), 0.04, 26.0, 13);
        self.fx.sparks(p + vec2(48.0, 0.0), 14.0, 6);
        let p = vec2(x(4) - 6.0, y);
        self.fx.smoke(p + vec2(31.0, -32.0), vec2(0.0, 1.0), 110.0, 10.0, t, 0.9);
        self.art.draw_bomber(p, 0.85, 0.0, 2, t, 0.0, 0.0);
        self.fx.flame(p + vec2(31.0, -36.0), vec2(0.0, 1.0), 46.0, 8.0, t);
    }

    fn flight(&mut self) {
        let t = self.t;
        let g = &self.play.game;
        // Laid over the ground after dark, before the lights.
        let dark = match g.level.sky {
            Sky::Day => None,
            Sky::Dusk => Some(Color::new(0.17, 0.06, 0.15, 0.46)),
            Sky::Night => Some(Color::new(0.015, 0.035, 0.12, 0.66)),
            Sky::Snow => Some(Color::new(0.20, 0.27, 0.42, 0.30)),
        };
        let (cam, h, alt) = (g.pos, g.heading, g.alt);
        // Knocks shake the view, never the aircraft's heading.
        let seat = SEAT + vec2((t * 71.0).sin(), (t * 57.0).cos()) * g.shake * g.shake * 5.0;
        let at = |p: Vec2| seat + rot(p - cam, -h);
        let on = |s: Vec2, m: f32| s.x > -m && s.x < VW + m && s.y > -m && s.y < VH + m;
        xf(seat, 0.0, 1.0, || self.play.ground.draw(cam, h, 1080.0, false));

        for site in &g.sites {
            let s = at(site.pos);
            if !on(s, 90.0) || site.flown {
                continue;
            }
            match site.what {
                game::What::Parked => {
                    if site.dead {
                        xf(s, site.heading - h, 1.0, || build::ruin(-14.0, -14.0, 28.0, 28.0, hex(0x5b676c), 5));
                    } else {
                        self.art.falke.draw(s + rot(SUN, -h) * 5.0, site.heading - h, 0.62, Color::new(0.0, 0.02, 0.06, 0.4));
                        self.art.falke.draw(s, site.heading - h, 0.62, Color::new(0.86, 0.86, 0.86, 1.0));
                    }
                }
                // Drawn last, over the lights, so it can always be made out.
                game::What::Car(_) => {}
                what => xf(s, -h, 1.0, || {
                    xf(Vec2::ZERO, site.heading, 1.0, || match what {
                        game::What::Truck => build::truck(site.dead),
                        game::What::Loco if site.dead => build::wagon(2, true),
                        game::What::Loco => build::loco(),
                        game::What::Wagon(k) => build::wagon(k, site.dead),
                        game::What::Barge => build::barge(site.dead),
                        game::What::Smoker => build::smoker(site.dead),
                        game::What::Gunboat => build::gunboat(site.dead),
                        _ => build::tank(0.0, 0.0, 19.0, site.dead),
                    })
                }),
            }
            if site.what == game::What::Loco && !site.dead {
                let a = site.heading - h;
                self.fx.smoke(s + Vec2::from_angle(a) * 28.0, Vec2::from_angle(a + 2.8), 130.0, 13.0, t, 0.0);
            }
        }
        // By day the rings lie under the guns; by night, over the dark.
        let rings = || g.guns.iter().filter(|g| g.alive).for_each(|gun| self.flak_ring(g, gun, at(gun.pos)));
        if dark.is_none() {
            rings();
        }
        for gun in g.guns.iter().filter(|g| g.car.is_none()) {
            let s = at(gun.pos);
            if on(s, 60.0) {
                xf(s, -h, 1.0, || {
                    build::sandbags(24.0);
                    if gun.alive { xf(Vec2::ZERO, gun.aim, 1.0, build::flak_gun) } else { build::flak_wreck() }
                });
            }
        }
        if let Some(c) = dark {
            draw_rectangle(0.0, 0.0, VW, VH, c);
            self.lights(g, &at, &on);
            self.haze(g, &at);
            rings();
        }
        for site in g.sites.iter().filter(|s| on(at(s.pos), 90.0)) {
            if let game::What::Car(c) = site.what {
                xf(at(site.pos), -h, 1.0, || xf(Vec2::ZERO, site.heading, 1.0, || build::armoured(c, site.dead)));
            }
        }
        if let Some(e) = g.sites.iter().find(|s| s.what == game::What::Car(game::Car::Engine) && !s.dead && on(at(s.pos), 160.0)) {
            let a = e.heading - h;
            self.fx.smoke(at(e.pos) + Vec2::from_angle(a) * 22.0, Vec2::from_angle(a + 2.8), 130.0, 12.0, t, 0.35);
        }
        for gun in g.guns.iter().filter(|g| g.car.is_some() && g.alive && on(at(g.pos), 60.0)) {
            xf(at(gun.pos), -h, 1.0, || xf(Vec2::ZERO, gun.aim, 0.8, build::flak_gun));
        }
        for gun in g.guns.iter().filter(|g| g.flash > 0.0 && on(at(g.pos), 60.0)) {
            let d = dir2(gun.aim - h);
            self.fx.muzzle(at(gun.pos) + d * 32.0, d, 12.0);
        }
        let wind = rot(vec2(0.78, -0.62), -h);
        for (i, (p, k)) in g.fires.iter().enumerate() {
            let s = at(*p);
            if on(s, 260.0) {
                self.fx.smoke(s, wind, 230.0 * k, 22.0 * k, t * 0.6 + i as f32 * 0.37, 0.95);
                self.fx.flame(s, wind, 30.0 * k, 13.0 * k, t + i as f32);
            }
        }
        for (i, p) in g.stacks().enumerate() {
            let s = at(p);
            if on(s, 320.0) {
                self.fx.smoke(s, wind, 300.0, 24.0, t * 0.45 + i as f32 * 0.37, 0.8);
            }
        }
        // The train carries its fires along, trailing back over it.
        for (i, site) in g.sites.iter().enumerate().filter(|(_, s)| s.dead && matches!(s.what, game::What::Car(_))) {
            let s = at(site.pos);
            if on(s, 260.0) {
                let back = (wind - rot(site.vel, -h) / 60.0).normalize_or_zero();
                self.fx.smoke(s, back, 150.0, 14.0, t * 0.7 + i as f32 * 0.37, 0.95);
                self.fx.flame(s, back, 30.0, 12.0, t + i as f32);
            }
        }
        self.bombsight(g, at(g.impact()));
        self.effects(g, &at, |e| e.fx == game::Fx::Ground);

        // Shadows lie on the ground, so they swing round as we turn.
        let scale = 0.62 + 0.30 * alt;
        let fall = rot(SUN, -h) * (14.0 + 106.0 * alt);
        self.art.bomber.draw2(seat + fall, 0.0, vec2(0.62 * (1.0 - 0.1 * g.bank.abs()), 0.62), Color::new(0.0, 0.02, 0.06, 0.40));
        for f in g.foes.iter().chain(&g.escorts) {
            let s = at(f.pos) + rot(SUN, -h) * 120.0;
            if on(s, 60.0) {
                self.sprite(f.kind).draw(s, f.heading - h, 0.62, Color::new(0.0, 0.02, 0.06, 0.34));
            }
        }
        for b in &g.falling {
            let (s, k) = (at(b.pos()), 1.0 - b.depth());
            self.art.bomb.draw(s + rot(SUN, -h) * 110.0 * k, b.heading - h, 0.7, Color::new(0.0, 0.0, 0.0, 0.35));
            self.art.bomb.draw(s, b.heading - h, 0.75 + 0.75 * k, WHITE);
        }
        for (i, b) in g.balloons.iter().enumerate().filter(|(_, b)| b.alive) {
            let s = at(b.pos);
            if on(s, 160.0) {
                // Moored to the ground well below, so the cable runs to its shadow.
                let foot = s + rot(SUN, -h) * 105.0;
                let nose = 0.5 + (t * 0.5 + i as f32).sin() * 0.12 - h;
                xf(foot, nose, 0.7, || fill_convex(&(0..20).map(|k| vec2((k as f32 * 0.314).cos() * 15.0, (k as f32 * 0.314).sin() * 35.0)).collect::<Vec<_>>(), Color::new(0.0, 0.02, 0.06, 0.34)));
                draw_line(s.x, s.y, foot.x, foot.y, 1.1, Color::new(0.1, 0.1, 0.1, 0.7));
                xf(s, nose, 1.0, build::balloon);
            }
        }
        self.clouds(cam, h, seat, 1.5, 11, match g.level.sky {
            Sky::Day => alpha(WHITE, 0.42 * alt),
            Sky::Dusk => Color::new(0.86, 0.62, 0.58, 0.40 * alt),
            Sky::Night => Color::new(0.30, 0.36, 0.50, 0.36 * alt),
            Sky::Snow => Color::new(0.88, 0.92, 1.0, 0.42 * alt),
        });
        for c in &g.crates {
            let s = at(c.pos);
            // Blinks before it is gone for good.
            if on(s, 60.0) && (c.life > 5.0 || (t * 6.0).fract() < 0.6) {
                self.ui.crate_icon(s, 1.15, c.kind);
            }
        }
        self.effects(g, &at, |e| matches!(e.fx, game::Fx::Smoke | game::Fx::Flak));
        for f in g.foes.iter().chain(&g.escorts) {
            let s = at(f.pos);
            if on(s, 90.0) {
                let k = 0.92 * (1.0 - 0.18 * f.dying);
                self.art.draw_fighter(self.sprite(f.kind), s, f.heading - h, k, t);
                if f.dying > 0.0 {
                    let d = -dir2(f.heading - h);
                    self.fx.flame(s - d * 16.0, d, 58.0, 11.0, t);
                }
            }
        }
        for b in &g.shots {
            let s = at(b.pos);
            if on(s, 20.0) {
                // Streaks lie along the path seen from our cockpit.
                let v = rot(b.vel - g.vel(), -h).normalize_or_zero();
                self.fx.tracer(s, v, if b.ours { hex(0xffc94f) } else { hex(0xff6a3c) });
            }
        }
        for m in &g.storms {
            self.storm(m, at(m.pos), h, 0.93);
        }
        let falling = matches!(g.phase, Phase::Falling(End::ShotDown, _));
        let hurt = if falling { 2 } else { g.hurt() };
        let k = scale / 0.92;
        if hurt == 2 {
            self.fx.smoke(seat + vec2(34.0, -34.0) * k, vec2(0.0, 1.0), 190.0, 12.0, t, 0.9);
        }
        self.art.draw_bomber(seat, scale, g.bank, hurt, if g.phase == Phase::Runway && g.mph < 1.0 && g.want < 1.0 { t * 0.25 } else { t }, g.front_aim, g.rear_aim);
        if hurt == 2 {
            self.fx.flame(seat + vec2(34.0, -38.0) * k, vec2(0.0, 1.0), 52.0, 9.0, t);
        }
        let flick = (t * 23.0).fract() < 0.6;
        if g.front_on && flick {
            let d = dir2(g.front_aim);
            self.fx.muzzle(seat + vec2(0.0, -77.0) + d * 14.0, d, 9.0);
        }
        if g.rear_on && flick {
            let d = dir2(g.rear_aim + std::f32::consts::PI);
            self.fx.muzzle(seat + vec2(0.0, 85.0) + d * 14.0, d, 8.0);
        }
        self.effects(g, &at, |e| matches!(e.fx, game::Fx::Boom | game::Fx::Sparks));

        if g.level.sky == Sky::Snow {
            self.snow(g, seat);
        }
        // A thin veil over us as well once we are inside.
        for m in g.storms.iter().filter(|_| g.hidden) {
            self.storm(m, at(m.pos), h, 0.30);
        }
        if g.bolt > 0.0 {
            self.fx.lightning(seat + vec2((g.time.floor() * 37.0).sin() * 260.0, -150.0), g.bolt, g.time as u64);
            draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.8, 0.86, 1.0, 0.16 * g.bolt * g.bolt));
        }

        let to = g.target() - cam;
        self.ui.hud(&self.art, &Hud {
            heading: h, bearing: to.x.atan2(-to.y), mph: g.mph, front: g.front, rear: g.rear,
            bombs: g.bombs, fuel: g.fuel, hull: g.hull, target: g.target_done(),
            miles: g.miles(), way: g.way(), tunnel: g.tunnel(),
        });
        if let Some((m, _)) = g.message {
            let w = self.ui.width(m, 14.0) + 24.0;
            self.ui.plate(640.0 - w / 2.0, 8.0, w, 24.0);
            self.ui.mid(m, 640.0, 25.0, 14.0, hex(CREAM));
        }
        if self.audio.muted {
            self.ui.right("Muted", 1268.0, 22.0, 12.0, hex(CREAM));
        }
        match g.phase {
            Phase::Done(end) => self.debrief(g, end),
            _ if self.play.paused => {
                draw_rectangle(0.0, 0.0, VW, VH, alpha(hex(NAVY), 0.55));
                self.ui.mid("Paused", 640.0, 340.0, 44.0, hex(CREAM));
                self.ui.mid("P to carry on, Esc to leave the flight", 640.0, 376.0, 18.0, hex(CREAM));
            }
            _ => {}
        }
    }

    /// Flakes blown past us. They hang in the air, so they stream by as we
    /// fly and lean with the wind.
    fn snow(&self, g: &Game, seat: Vec2) {
        let blow = g.level.wind * 3.0;
        let c = g.pos * 1.15 - blow * self.t;
        let cell = 84.0;
        let (ci, cj) = ((c.x / cell).floor() as i64, (c.y / cell).floor() as i64);
        let lean = rot(blow - g.vel() * 1.15, -g.heading) * 0.045;
        for j in cj - 10..=cj + 10 {
            for i in ci - 10..=ci + 10 {
                let p = (vec2(i as f32, j as f32) + vec2(hash2(i, j, 61), hash2(i, j, 62))) * cell;
                let s = seat + rot(p - c, -g.heading);
                if s.x > -20.0 && s.x < VW + 20.0 && s.y > -20.0 && s.y < VH + 20.0 {
                    let k = hash2(i, j, 63);
                    draw_line(s.x, s.y, s.x - lean.x, s.y - lean.y, 1.2 + 1.6 * k, Color::new(1.0, 1.0, 1.0, 0.35 + 0.4 * k));
                }
            }
        }
    }

    /// The smoke screen over a target, thinning as each pot goes out.
    fn haze(&self, g: &Game, at: &impl Fn(Vec2) -> Vec2) {
        for (n, p, k) in g.haze.iter().filter(|h| h.2 > 0.0) {
            for i in 0..7 {
                let h = |m: i64| hash2(*n as i64 * 13 + i, m, 47);
                let a = i as f32 * 0.9 + h(1) + self.t * 0.03;
                let o = if i == 0 { Vec2::ZERO } else { Vec2::from_angle(a) * (60.0 + 80.0 * h(2)) };
                let swell = 1.0 + 0.07 * (self.t * 0.5 + h(3) * 6.0).sin();
                let c = 0.60 + 0.12 * h(4);
                self.fx.murk(at(*p + o), vec2(150.0, 125.0) * swell * (0.5 + 0.5 * k), i as usize, h(5) * 6.28 - g.heading, Color::new(c, c * 0.92, c * 0.90, 0.60 * k));
            }
        }
        // A thick white plume at every pot still burning.
        for (n, _, k) in &g.haze {
            let s = &g.sites[*n];
            if !s.dead && *k > 0.0 {
                let to = rot(g.target() - s.pos, -g.heading).normalize_or_zero();
                self.fx.smoke(at(s.pos) + to * 14.0, to, 150.0 * k, 24.0, self.t * 0.8 + *n as f32 * 0.3, -0.2);
            }
        }
    }

    /// Everything that shines from the ground at night.
    fn lights(&self, g: &Game, at: &impl Fn(Vec2) -> Vec2, on: &impl Fn(Vec2, f32) -> bool) {
        let flick = 0.85 + 0.15 * (self.t * 13.0).sin() * (self.t * 7.3).sin();
        let mut v: Vec<Lamp> = self.play.lamps.iter().map(|(p, r, c)| (at(*p), *r, *c)).filter(|l| on(l.0, l.1)).collect();
        for (p, k) in &g.fires {
            v.push((at(*p), 170.0 * k * flick, Color::new(1.0, 0.45, 0.14, 0.55)));
        }
        for s in g.sites.iter().filter(|s| on(at(s.pos), 200.0)) {
            let (p, d) = (at(s.pos), dir2(s.heading + std::f32::consts::FRAC_PI_2 - g.heading));
            let mut put = |o: f32, r: f32, c: Color| v.push((p + d * o, r, c));
            match s.what {
                game::What::Car(_) if s.dead => put(0.0, 120.0 * flick, Color::new(1.0, 0.45, 0.14, 0.6)),
                game::What::Car(game::Car::Engine) => {
                    // Firebox behind, headlamp in front.
                    put(-34.0, 74.0 * flick, Color::new(1.0, 0.42, 0.12, 0.9));
                    put(42.0, 22.0, Color::new(1.0, 0.95, 0.8, 1.0));
                    self.fx.beam(p + d * 42.0, d, 230.0, Color::new(1.0, 0.95, 0.75, 0.45));
                }
                // Enough moon to tell the cars apart.
                game::What::Car(_) => put(0.0, 52.0, Color::new(0.50, 0.58, 0.72, 0.34)),
                game::What::Truck if !s.dead => {
                    put(18.0, 13.0, Color::new(1.0, 0.95, 0.75, 0.9));
                    self.fx.beam(p + d * 18.0, d, 95.0, Color::new(1.0, 0.95, 0.75, 0.4));
                }
                game::What::Tank | game::What::Parked | game::What::Smoker | game::What::Barge | game::What::Gunboat if !s.dead => put(0.0, 44.0, Color::new(0.62, 0.62, 0.55, 0.30)),
                _ => {}
            }
        }
        self.fx.lamps(&v);
    }

    /// The reach of a flak gun, with its searchlight. Inside, the light finds us.
    fn flak_ring(&self, g: &Game, gun: &game::Gun, s: Vec2) {
        let r = game::FLAK_REACH;
        if s.x < -r || s.x > VW + r || s.y < -r || s.y > VH + r {
            return;
        }
        let c = hex(SIGNAL);
        draw_poly(s.x, s.y, 72, r, 0.0, alpha(c, if gun.hot { 0.16 } else { 0.10 }));
        let turn = self.t * 0.12 - g.heading;
        for i in 0..48 {
            let a = turn + i as f32 * 0.1309;
            let (p, q) = (s + Vec2::from_angle(a) * r, s + Vec2::from_angle(a + 0.075) * r);
            draw_line(p.x, p.y, q.x, q.y, 4.5, alpha(c, if gun.hot { 1.0 } else { 0.85 }));
        }
        for k in 0..2 {
            let side = k as f32 * 2.0 - 1.0;
            let a = if gun.hot { gun.aim - g.heading + side * 0.07 } else { self.t * 0.5 * side + gun.pos.x + k as f32 * 2.0 - g.heading };
            self.fx.beam(s, dir2(a), r, Color::new(1.0, 0.97, 0.8, if gun.hot { 0.5 } else { 0.32 }));
        }
    }

    fn storm(&self, m: &game::Storm, s: Vec2, h: f32, a: f32) {
        if s.x < -m.r * 1.6 || s.x > VW + m.r * 1.6 || s.y < -m.r * 1.6 || s.y > VH + m.r * 1.6 {
            return;
        }
        for i in 0..11 {
            let k = |n: i64| hash2(m.r as i64 + i, n, 41);
            let o = if i == 0 { Vec2::ZERO } else { Vec2::from_angle(i as f32 * 0.628 + k(1)) * m.r * (0.35 + 0.35 * k(2)) };
            let size = vec2(0.62 + 0.2 * k(3), 0.52 + 0.2 * k(4)) * m.r;
            let g = 0.34 + 0.16 * k(5);
            self.fx.murk(s + rot(o, -h), size, i as usize, k(6) * 6.28 - h, Color::new(g, g * 1.05, g * 1.18, a));
        }
    }

    /// Where a bomb let go now would land.
    fn bombsight(&self, g: &Game, s: Vec2) {
        if g.phase != Phase::Flying || g.alt < 0.6 || g.bombs == 0 || g.won.is_some() {
            return;
        }
        let c = alpha(hex(CREAM), 0.75);
        draw_poly_lines(s.x, s.y, 40, 20.0, 0.0, 1.6, c);
        for i in 0..4 {
            let d = Vec2::from_angle(i as f32 * 1.5708);
            draw_line(s.x + d.x * 13.0, s.y + d.y * 13.0, s.x + d.x * 27.0, s.y + d.y * 27.0, 1.6, c);
        }
    }

    fn sprite(&self, k: game::Kind) -> &Spr {
        match k {
            game::Kind::Falke => &self.art.falke,
            game::Kind::Dorn => &self.art.dorn,
            game::Kind::Zwilling => &self.art.zwilling,
            game::Kind::Ace => &self.art.ace,
            game::Kind::Escort => &self.art.escort,
        }
    }

    fn effects(&self, g: &Game, at: &impl Fn(Vec2) -> Vec2, pick: impl Fn(&game::Effect) -> bool) {
        for e in g.effects.iter().filter(|e| pick(e)) {
            let (s, k) = (at(e.pos), e.age / e.dur);
            if s.x < -200.0 || s.x > VW + 200.0 || s.y < -200.0 || s.y > VH + 200.0 {
                continue;
            }
            match e.fx {
                game::Fx::Boom => self.fx.explosion(s, k, e.size, e.seed),
                game::Fx::Ground => self.fx.ground_blast(s, k, e.size, e.seed),
                game::Fx::Flak => self.fx.flak(s, k, e.size, e.seed),
                game::Fx::Sparks => self.fx.sparks(s, e.size, e.seed),
                game::Fx::Smoke => self.fx.puff(s, e.size * (0.6 + k), e.seed as usize, Color::new(0.16, 0.15, 0.15, 0.7 * (1.0 - k))),
            }
        }
    }

    fn debrief(&self, g: &Game, end: End) {
        draw_rectangle(0.0, 0.0, VW, VH, alpha(hex(NAVY), 0.5));
        rrect(400.0, 176.0, 480.0, 366.0, 10.0, alpha(hex(NAVY), 0.95));
        let (title, why) = match end {
            End::Won => ("Target destroyed", g.level.won),
            End::ShotDown => ("Shot down", "Repair crates help. So does turning away from flak."),
            End::NoFuel => ("Out of fuel", "The compass is the short way. Fuel crates buy time."),
            End::NoBombs => ("Out of bombs", g.level.no_bombs),
            End::Escaped => ("It got away", "It reached its tunnel. Wreck the engine to stop it."),
        };
        let cream = hex(CREAM);
        self.ui.text(title, 432.0, 226.0, 34.0, if end == End::Won { hex(BRASS) } else { hex(SIGNAL) });
        self.ui.cond(why, 432.0, 254.0, 18.0, cream);
        let secs = g.air_time as u32;
        let rows = [
            ("Time in the air", format!("{}:{:02}", secs / 60, secs % 60)),
            (g.level.tally, format!("{:.0}% of what was needed", g.target_done() * 100.0)),
            ("Bombs on target", format!("{} of {} dropped", g.on_target, g.dropped)),
            ("Fighters shot down", g.kills.to_string()),
            ("Ground targets", g.ground_kills.to_string()),
            ("Flak guns knocked out", g.flak_kills.to_string()),
        ];
        for (i, (k, v)) in rows.iter().enumerate() {
            let y = 292.0 + i as f32 * 33.0;
            self.ui.text(k, 432.0, y, 17.0, alpha(cream, 0.8));
            self.ui.right(v, 848.0, y, 17.0, cream);
            draw_line(432.0, y + 11.0, 848.0, y + 11.0, 1.0, alpha(cream, 0.15));
        }
        let w = self.ui.key(432.0, 510.0, "ENTER");
        let x = 432.0 + w + 10.0;
        let last = g.level.n + 1 == CAMPAIGNS.len();
        let next = if end != End::Won { "Fly it again" } else if last { "Finish" } else { "Next campaign" };
        self.ui.text(next, x, 510.0, 17.0, cream);
        let x = x + self.ui.width(next, 17.0) + 30.0;
        let w = self.ui.key(x, 510.0, "ESC");
        self.ui.text("Menu", x + w + 10.0, 510.0, 17.0, cream);
    }
}

fn dir2(a: f32) -> Vec2 {
    game::dir(a)
}

#[macroquad::main(window_conf)]
async fn main() {
    let (mut page, mut shot, mut frames, mut auto, mut seed, mut skip) = (1, None, 40u32, false, 1u64, 0.0f32);
    let mut campaign = 1usize;
    let won = save::load();
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--page" => page = it.next().and_then(|s| s.parse().ok()).unwrap_or(1),
            "--frames" => frames = it.next().and_then(|s| s.parse().ok()).unwrap_or(40),
            "--auto" => auto = true,
            "--seed" => seed = it.next().and_then(|s| s.parse().ok()).unwrap_or(1),
            "--skip" => skip = it.next().and_then(|s| s.parse().ok()).unwrap_or(0.0),
            "--shot" => shot = it.next(),
            "--campaign" => campaign = it.next().and_then(|s| s.parse().ok()).unwrap_or(1),
            _ => {}
        }
    }
    let mut b = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/Ubuntu-B.ttf")).expect("font");
    let mut c = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/Ubuntu-C.ttf")).expect("font");
    b.set_filter(FilterMode::Linear);
    c.set_filter(FilterMode::Linear);
    let scene = render_target((VW * SS) as u32, (VH * SS) as u32);
    scene.texture.set_filter(FilterMode::Linear);
    let mut app = App {
        page: page.clamp(1, 7),
        pick: won.min(BUILT - 1),
        t: 3.0,
        art: Aircraft::new(&b),
        fx: Fx::new(),
        world: World::new(country(), &b),
        spent: vec![],
        panels: vec![],
        panels_for: 0,
        play: Play::new(campaign.clamp(1, BUILT) - 1, seed, &b),
        audio: Audio::new().await,
        won,
        auto,
        ui: Ui { b, c },
    };
    // Test help: fly the first `skip` seconds without drawing them.
    let mut early = 0.0;
    while early < skip {
        let i = app.play.game.autopilot();
        app.play.game.tick(&i, 1.0 / 60.0);
        for e in std::mem::take(&mut app.play.game.events) {
            if let Ev::Blast { pos, yard } = e {
                app.play.ground.bombed(pos, yard);
            }
        }
        early += 1.0 / 60.0;
    }
    next_frame().await;
    let mut frame = 0;
    let mut worst = 0.0f32;
    let mut late = 0;
    loop {
        let dt = if shot.is_some() { 1.0 / 60.0 } else { get_frame_time().min(0.05) };
        app.keys();
        app.t += dt;
        app.step(dt);
        let t0 = std::time::Instant::now();
        app.prepare();
        set_camera(&Camera2D { render_target: Some(scene.clone()), ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, VW, VH)) });
        clear_background(hex(0x7f9654));
        use_layer();
        app.draw();
        set_default_camera();
        gl_use_default_material();
        if frame > 10 {
            late += (get_frame_time() > 0.025) as u32;
            worst = worst.max(t0.elapsed().as_secs_f32() * 1000.0);
        }
        clear_background(BLACK);
        let k = (screen_width() / VW).min(screen_height() / VH);
        let d = vec2(VW, VH) * k;
        draw_texture_ex(&scene.texture, (screen_width() - d.x) / 2.0, (screen_height() - d.y) / 2.0, WHITE, DrawTextureParams { dest_size: Some(d), flip_y: true, ..Default::default() });
        frame += 1;
        if let Some(p) = &shot {
            if frame >= frames {
                get_screen_data().export_png(p);
                println!("saved {} (slowest frame {:.1} ms, {} of {} frames late)", p, worst, late, frame);
                std::process::exit(0);
            }
        }
        next_frame().await
    }
}
