//! What is on the map in each campaign: the country, the target, its
//! defences, and when the fighters come.

use crate::game::{Car, Kind, Site, What};
use crate::build::{works_items, yard_items, Item, DAM};
use crate::util::*;
use crate::world::{Layout, Path, Piece, Town};
use macroquad::prelude::*;
use Kind::*;

/// Campaigns on the landing page: (name, target).
pub const CAMPAIGNS: [(&str, &str); 4] = [
    ("The Iron Road", "Goods yard at Varnholt Junction"),
    ("Night Express", "Armoured train on the Osterling line"),
    ("Smokestacks", "Krellheim engine works"),
    ("High Water", "The Eisental dam"),
];
/// How many of them can be flown so far.
pub const BUILT: usize = 4;
/// Opens every built campaign, won or not. Set to false before shipping.
pub const TESTING: bool = false;

/// Fighters that arrive together once we are this share of the way there:
/// (kind, right of us, behind us).
pub type Wave = (f32, &'static [(Kind, f32, f32)]);

#[derive(Clone, Copy, PartialEq)]
pub enum Prey {
    /// Somewhere fixed; bombs count within `half` of the middle.
    Place { at: Vec2, half: Vec2 },
    /// Every `What::Car` on the map.
    Train,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Sky {
    Day,
    Dusk,
    Night,
    Snow,
}

pub struct Level {
    pub n: usize,
    pub sky: Sky,
    pub prey: Prey,
    /// What there is to wreck at a fixed target, and good places to aim.
    pub items: Vec<Item>,
    pub aims: &'static [Vec2],
    /// Share of the target that must be wrecked to finish.
    pub enough: f32,
    pub guns: Vec<Vec2>,
    /// Lines that sites run along.
    pub tracks: Vec<Path>,
    pub sites: Vec<Site>,
    pub storms: Vec<Vec2>,
    pub balloons: Vec<Vec2>,
    pub waves: &'static [Wave],
    /// Clearing a group of sites earns a crate: (message, crate kind).
    pub groups: &'static [(&'static str, usize)],
    /// The target is a dam, which breaks rather than burns.
    pub dam: bool,
    /// Strongest crosswind, pixels a second.
    pub wind: Vec2,
    /// Group of parked aircraft that take off after us if left alone.
    pub scramble: Option<usize>,
    pub airborne: &'static str,
    pub finished: &'static str,
    /// For the report afterwards.
    pub won: &'static str,
    pub no_bombs: &'static str,
    pub tally: &'static str,
}

impl Level {
    pub fn new(n: usize) -> Self {
        let l = layout(n);
        match n { 0 => yard(l), 1 => train(l), 2 => works(l), _ => dam(l) }
    }
}

/// The country a campaign is flown over.
pub fn layout(n: usize) -> Layout {
    match n { 0 => yard_layout(), 1 => train_layout(), 2 => works_layout(), _ => dam_layout() }
}

// ------------------------------------------ campaign 1, Varnholt Junction

pub const TARGET: Vec2 = Vec2::new(-6500.0, -20500.0);

/// A spot on the way to the target: `t` 0..1 along, `side` to the right.
pub fn route(t: f32, side: f32) -> Vec2 {
    TARGET * t + vec2(-TARGET.y, TARGET.x).normalize() * side
}

fn depots() -> [Vec2; 2] {
    [route(0.30, 330.0), route(0.80, 110.0)]
}
const STRIP: Vec2 = Vec2::new(-2950.0, -10700.0);

const YARD_WAVES: [Wave; 6] = [
    // A pair, one from each side.
    (0.11, &[(Falke, -880.0, -380.0), (Falke, 880.0, -380.0)]),
    // Head-on, in a V.
    (0.27, &[(Falke, 0.0, -950.0), (Falke, -150.0, -1050.0), (Falke, 150.0, -1050.0)]),
    // Two on the tail while one crosses.
    (0.44, &[(Dorn, -220.0, 880.0), (Dorn, 240.0, 960.0), (Falke, 880.0, -450.0)]),
    (0.58, &[(Ace, 300.0, -980.0)]),
    (0.72, &[(Zwilling, -500.0, -900.0), (Zwilling, 500.0, -960.0)]),
    // The last battle, over the target.
    (0.88, &[(Falke, -880.0, -300.0), (Falke, 880.0, -300.0), (Dorn, 0.0, 950.0), (Zwilling, 120.0, -1050.0)]),
];

const YARD_AIMS: [Vec2; 5] = [Vec2::new(-85.0, -30.0), Vec2::new(70.0, -30.0), Vec2::new(-60.0, 45.0), Vec2::new(95.0, 40.0), Vec2::new(0.0, 0.0)];

fn yard(l: Layout) -> Level {
    Level {
        n: 0,
        sky: Sky::Day,
        prey: Prey::Place { at: TARGET, half: vec2(340.0, 170.0) },
        items: yard_items(),
        aims: &YARD_AIMS,
        enough: 0.55,
        tracks: vec![l.roads[0].clone(), l.rails[1].clone()],
        guns: l.guns,
        sites: yard_sites(),
        storms: [(0.21, 430.0), (0.38, -390.0), (0.47, -260.0), (0.62, 420.0), (0.78, 330.0), (0.90, -420.0)].iter().map(|(t, s)| route(*t, *s)).collect(),
        balloons: [(50.0, 480.0), (340.0, 470.0), (-250.0, 470.0), (590.0, 40.0), (-590.0, -20.0), (170.0, -440.0), (-190.0, -460.0)].iter().map(|(x, y)| TARGET + vec2(*x, *y)).collect(),
        waves: &YARD_WAVES,
        groups: &[
            ("Convoy wiped out", 1),
            ("Fuel dump destroyed", 0),
            ("Train wrecked", 3),
            ("Their airstrip is finished", 3),
            ("Convoy wiped out", 1),
            ("Fuel dump destroyed", 0),
        ],
        dam: false,
        wind: Vec2::ZERO,
        scramble: None,
        airborne: "Airborne. The red arrow points to the target",
        finished: "The goods yard is finished",
        won: "Varnholt Junction is out of action.",
        no_bombs: "The yard still works. Spread your hits across it.",
        tally: "Yard wrecked",
    }
}

fn yard_layout() -> Layout {
    let t = TARGET;
    Layout {
        seed: 27,
        forest: 0.44,
        snow: false,
        rivers: vec![
            Path::new(&[(-7000.0, -3300.0, 80.0), (-4000.0, -4300.0, 90.0), (-1400.0, -4500.0, 110.0), (900.0, -5200.0, 110.0), (4000.0, -4700.0, 130.0)]),
            Path::new(&[(-11000.0, -16400.0, 90.0), (-7600.0, -15300.0, 100.0), (-4900.0, -15800.0, 130.0), (-2200.0, -15200.0, 110.0), (2000.0, -15900.0, 120.0)]),
        ],
        roads: vec![
            Path::new(&[(700.0, 900.0, 13.0), (420.0, -700.0, 13.0), (-780.0, -2460.0, 13.0), (-1250.0, -4500.0, 13.0), (-2300.0, -6600.0, 13.0), (-2500.0, -8700.0, 13.0), (-3400.0, -10400.0, 13.0), (-2500.0, -13000.0, 13.0), (-4700.0, -15700.0, 13.0), (-5600.0, -17450.0, 13.0), (-5700.0, -19600.0, 13.0), (-5200.0, -21800.0, 13.0)]),
            Path::new(&[(-7000.0, -2100.0, 11.0), (-3000.0, -2700.0, 11.0), (-780.0, -2460.0, 11.0), (1500.0, -2900.0, 11.0), (5000.0, -2500.0, 11.0)]),
            Path::new(&[(-10500.0, -17900.0, 11.0), (-7500.0, -17200.0, 11.0), (-5600.0, -17450.0, 11.0), (-2500.0, -17100.0, 11.0), (1500.0, -17600.0, 11.0)]),
        ],
        rails: vec![
            Path::new(&[(-15000.0, -19300.0, 20.0), (-11000.0, -20100.0, 20.0), (-8200.0, -20560.0, 20.0), (t.x - 500.0, t.y, 20.0), (t.x, t.y, 20.0), (t.x + 500.0, t.y, 20.0), (-4400.0, -20300.0, 20.0), (-1500.0, -20800.0, 20.0), (3000.0, -20200.0, 20.0)]),
            Path::new(&[(-9000.0, -7700.0, 20.0), (-5000.0, -7650.0, 20.0), (-2300.0, -7350.0, 20.0), (800.0, -7500.0, 20.0), (5000.0, -7300.0, 20.0)]),
        ],
        towns: vec![
            Town { pos: vec2(-780.0, -2460.0), r: 400.0, rot: 0.12, city: false },
            Town { pos: vec2(-2500.0, -8700.0), r: 850.0, rot: -0.2, city: true },
            Town { pos: vec2(-5600.0, -17450.0), r: 430.0, rot: 0.3, city: false },
            Town { pos: vec2(-5250.0, -21000.0), r: 480.0, rot: 0.05, city: true },
        ],
        mountains: vec![(vec2(-5000.0, -12500.0), 2100.0), (vec2(-600.0, -11600.0), 1500.0), (vec2(-9600.0, -22500.0), 2200.0)],
        pieces: vec![(Piece::Airfield, Vec2::ZERO, 0.0), (Piece::RailYard(0), t, 0.0), (Piece::Factory(0), vec2(-3650.0, -9250.0), -0.2), (Piece::Strip, STRIP, 0.0), (Piece::Depot, depots()[0], 0.2), (Piece::Depot, depots()[1], -0.3)],
        guns: vec![
            // Rings with gaps between them, across the direct line.
            route(0.17, 40.0),
            route(0.25, -330.0),
            route(0.36, 120.0),
            route(0.41, -420.0),
            route(0.57, -330.0),
            route(0.66, -60.0),
            route(0.69, 540.0),
            route(0.75, 210.0),
            t + vec2(-310.0, 285.0),
            t + vec2(250.0, 330.0),
            t + vec2(420.0, -230.0),
            t + vec2(-420.0, -250.0),
        ],
    }
}

fn yard_sites() -> Vec<Site> {
    let mut v = vec![];
    let mut add = |what, pos, heading, group, track| v.push(Site::new(what, pos, heading, group, track));
    // Convoys on the road that runs near the direct line, leader first.
    for (group, start, n) in [(0, 5600.0, 5), (4, 16800.0, 7)] {
        for i in 0..n {
            add(What::Truck, Vec2::ZERO, 0.0, group, Some((0, start - i as f32 * 48.0)));
        }
    }
    // The train crosses in front of us; a run of its wagons carries fuel.
    for i in 0..9 {
        let what = match i { 0 => What::Loco, 4..=6 => What::Wagon(3), _ => What::Wagon(i % 2) };
        add(what, Vec2::ZERO, 0.0, 2, Some((1, 4300.0 - if i == 0 { 0.0 } else { 26.0 + i as f32 * 54.0 })));
    }
    for (group, c, a) in [(1, depots()[0], 0.2), (5, depots()[1], -0.3)] {
        for (x, y) in [(-48.0, -28.0), (0.0, -28.0), (48.0, -28.0), (-48.0, 28.0), (0.0, 28.0), (48.0, 28.0)] {
            add(What::Tank, c + rot(vec2(x, y), a), a, group, None);
        }
    }
    for i in 0..6 {
        add(What::Parked, STRIP + vec2(-88.0, -250.0 + i as f32 * 84.0), 1.2, 3, None);
    }
    v
}

// --------------------------------------------- campaign 2, the Osterling line

/// The line, from the east to the tunnel in the western mountains.
fn osterling() -> Path {
    Path::new(&[(9000.0, -16200.0, 20.0), (6500.0, -17000.0, 20.0), (4000.0, -17900.0, 20.0), (1500.0, -18200.0, 20.0), (-1000.0, -18000.0, 20.0), (-3500.0, -18500.0, 20.0), (-6000.0, -19600.0, 20.0), (-8500.0, -20000.0, 20.0), (-11000.0, -20900.0, 20.0), (-13600.0, -21600.0, 20.0)])
}

/// The course you fly by following the arrow to a train that is moving:
/// `t` 0..1 along it, `side` to the right.
pub fn chase(t: f32, side: f32) -> Vec2 {
    let p = Path::new(&[(0.0, 0.0, 1.0), (600.0, -1586.0, 1.0), (1675.0, -4214.0, 1.0), (2546.0, -6916.0, 1.0), (3154.0, -9689.0, 1.0), (3401.0, -12516.0, 1.0), (3095.0, -15332.0, 1.0), (1794.0, -17813.0, 1.0)]);
    let (at, a) = p.along(t * p.len());
    at + Vec2::from_angle(a).perp() * side
}

/// A spot beside the line, `d` along it.
fn trackside(d: f32, side: f32) -> Vec2 {
    let (p, a) = osterling().along(d);
    p + Vec2::from_angle(a).perp() * side
}

const TRAIN_WAVES: [Wave; 7] = [
    // Straight in, from in front.
    (0.10, &[(Falke, -700.0, -700.0), (Falke, 0.0, -980.0)]),
    (0.24, &[(Dorn, -260.0, 900.0), (Dorn, 260.0, 960.0), (Falke, -880.0, -400.0)]),
    // The heavy night fighters.
    (0.40, &[(Zwilling, -450.0, -950.0), (Zwilling, 450.0, -950.0)]),
    (0.54, &[(Ace, 300.0, -980.0), (Falke, -850.0, -400.0)]),
    (0.68, &[(Falke, -880.0, -300.0), (Falke, 880.0, -300.0), (Dorn, 0.0, 950.0)]),
    (0.82, &[(Zwilling, 0.0, -1050.0), (Falke, 880.0, 200.0)]),
    // The train's own escort.
    (0.93, &[(Dorn, 300.0, 940.0), (Zwilling, -400.0, -1000.0), (Falke, 880.0, -400.0)]),
];

fn train(l: Layout) -> Level {
    Level {
        n: 1,
        sky: Sky::Night,
        prey: Prey::Train,
        items: vec![],
        aims: &[],
        enough: 0.65,
        tracks: vec![l.roads[0].clone(), l.rails[0].clone()],
        guns: l.guns,
        sites: train_sites(),
        storms: [(0.17, -400.0), (0.33, 420.0), (0.50, 380.0), (0.66, -430.0), (0.84, 440.0)].iter().map(|(t, s)| chase(*t, *s)).chain([trackside(9000.0, 520.0), trackside(12500.0, -520.0)]).collect(),
        balloons: [-420.0, -250.0, -80.0, 90.0, 260.0, 430.0].iter().enumerate().map(|(i, s)| chase(0.60 + 0.006 * (i % 2) as f32, *s)).collect(),
        waves: &TRAIN_WAVES,
        groups: &[
            ("Convoy wiped out", 1),
            ("Fuel dump destroyed", 0),
            ("Their airstrip is finished", 3),
            ("Bomb convoy wiped out", 3),
            ("Fuel dump destroyed", 0),
        ],
        dam: false,
        wind: Vec2::ZERO,
        scramble: None,
        airborne: "Airborne. The arrow follows the train",
        finished: "The armoured train is finished",
        won: "Nothing more will move on the Osterling line.",
        no_bombs: "The train is still running. Hit the shell and fuel cars.",
        tally: "Train wrecked",
    }
}

fn dumps() -> [(Vec2, f32); 2] {
    [(chase(0.29, -300.0), 0.3), (chase(0.77, 170.0), -0.2)]
}

fn train_layout() -> Layout {
    let line = osterling();
    let (mouth, a) = line.along(line.len());
    let mut guns: Vec<Vec2> = [(0.21, -350.0), (0.24, 330.0), (0.36, 130.0), (0.42, -440.0), (0.47, 300.0), (0.65, 80.0), (0.71, -480.0), (0.74, 420.0), (0.85, -110.0)].iter().map(|(t, s)| chase(*t, *s)).collect();
    // Posts along the line, on alternate sides, with quiet stretches between.
    guns.extend([(7200.0, 330.0), (11600.0, -320.0), (15600.0, -330.0), (18200.0, 300.0), (20800.0, -260.0)].iter().map(|(d, s)| trackside(*d, *s)));
    Layout {
        seed: 63,
        forest: 0.47,
        snow: false,
        rivers: vec![
            Path::new(&[(-6000.0, -3900.0, 90.0), (-2500.0, -3300.0, 100.0), (400.0, -3500.0, 110.0), (3000.0, -2900.0, 110.0), (7000.0, -3400.0, 130.0)]),
            Path::new(&[(-9000.0, -14800.0, 120.0), (-4000.0, -14000.0, 130.0), (600.0, -14600.0, 150.0), (3300.0, -13700.0, 140.0), (8000.0, -14500.0, 150.0)]),
            // Under the line further west.
            Path::new(&[(-4000.0, -14000.0, 90.0), (-4500.0, -16500.0, 90.0), (-4300.0, -19000.0, 100.0), (-5200.0, -22500.0, 110.0)]),
        ],
        roads: vec![
            Path::new(&[(700.0, 900.0, 13.0), (330.0, -900.0, 13.0), (1000.0, -2100.0, 13.0), (1500.0, -4300.0, 13.0), (2750.0, -6300.0, 13.0), (2500.0, -8200.0, 13.0), (3500.0, -10200.0, 13.0), (3000.0, -12300.0, 13.0), (3500.0, -14400.0, 13.0), (2500.0, -16500.0, 13.0), (1500.0, -18600.0, 13.0), (1700.0, -21000.0, 13.0)]),
            Path::new(&[(-5000.0, -6500.0, 11.0), (-1000.0, -6900.0, 11.0), (2650.0, -7300.0, 11.0), (6000.0, -6900.0, 11.0), (9000.0, -7400.0, 11.0)]),
            Path::new(&[(-12000.0, -18600.0, 11.0), (-8300.0, -19300.0, 11.0), (-5000.0, -18700.0, 11.0), (-1800.0, -17500.0, 11.0), (1500.0, -18600.0, 11.0), (5000.0, -18700.0, 11.0)]),
        ],
        rails: vec![line],
        towns: vec![
            Town { pos: vec2(1400.0, -4500.0), r: 420.0, rot: 0.2, city: false },
            Town { pos: vec2(2700.0, -7500.0), r: 800.0, rot: -0.15, city: true },
            Town { pos: vec2(1500.0, -18700.0), r: 900.0, rot: 0.1, city: true },
            Town { pos: vec2(-8300.0, -19500.0), r: 430.0, rot: 0.3, city: false },
        ],
        mountains: vec![(vec2(6400.0, -10800.0), 2300.0), (vec2(200.0, -11400.0), 1900.0), (vec2(-14300.0, -21800.0), 2900.0), (vec2(-9800.0, -23000.0), 2100.0)],
        pieces: vec![(Piece::Airfield, Vec2::ZERO, 0.0), (Piece::Strip, chase(0.53, 440.0), 0.1), (Piece::Depot, dumps()[0].0, dumps()[0].1), (Piece::Depot, dumps()[1].0, dumps()[1].1), (Piece::Factory(0), vec2(3700.0, -7900.0), -0.15), (Piece::Tunnel, mouth, a)],
        guns,
    }
}

fn train_sites() -> Vec<Site> {
    let mut v = vec![];
    // The target. Nothing earns a crate for it, so its group is off the list.
    use Car::*;
    for (i, c) in [Engine, Flak, Armour, Shells, Armour, Flak, Fuel, Armour, Shells, Armour, Flak].into_iter().enumerate() {
        v.push(Site::new(What::Car(c), Vec2::ZERO, 0.0, usize::MAX, Some((1, 1400.0 - if i == 0 { 0.0 } else { 8.0 + i as f32 * 54.0 }))));
    }
    for (group, start, n) in [(0, 4300.0, 6), (3, 9900.0, 6)] {
        for i in 0..n {
            v.push(Site::new(What::Truck, Vec2::ZERO, 0.0, group, Some((0, start - i as f32 * 48.0))));
        }
    }
    for (group, (c, a)) in [(1, dumps()[0]), (4, dumps()[1])] {
        for (x, y) in [(-48.0, -28.0), (0.0, -28.0), (48.0, -28.0), (-48.0, 28.0), (0.0, 28.0), (48.0, 28.0)] {
            v.push(Site::new(What::Tank, c + rot(vec2(x, y), a), a, group, None));
        }
    }
    for i in 0..6 {
        v.push(Site::new(What::Parked, chase(0.53, 440.0) + rot(vec2(-88.0, -250.0 + i as f32 * 84.0), 0.1), 1.3, 2, None));
    }
    v
}

// ---------------------------------------------- campaign 3, the Krellheim works

pub const WORKS: Vec2 = Vec2::new(-15500.0, -15500.0);

/// A spot on the direct line to the works, as `route`.
fn west(t: f32, side: f32) -> Vec2 {
    WORKS * t + vec2(-WORKS.y, WORKS.x).normalize() * side
}

fn stands() -> [(Vec2, f32); 2] {
    [(west(0.35, -310.0), 0.4), (west(0.83, -200.0), -0.3)]
}

/// The strip whose fighters come after us, and how it is turned.
fn field() -> (Vec2, f32) {
    (west(0.70, -60.0), -0.5)
}

const WORKS_WAVES: [Wave; 8] = [
    (0.09, &[(Falke, -880.0, -380.0), (Falke, 880.0, -380.0)]),
    // From ahead and behind at once.
    (0.20, &[(Falke, 0.0, -980.0), (Dorn, 0.0, 940.0)]),
    (0.33, &[(Zwilling, -450.0, -950.0), (Zwilling, 450.0, -950.0)]),
    (0.45, &[(Dorn, 260.0, 960.0), (Falke, -880.0, -400.0)]),
    (0.56, &[(Ace, 300.0, -980.0), (Falke, -850.0, -400.0)]),
    (0.67, &[(Falke, -880.0, 0.0), (Falke, 880.0, 0.0)]),
    (0.84, &[(Zwilling, 0.0, -1050.0), (Dorn, 200.0, 940.0)]),
    // The works' own guard.
    (0.94, &[(Falke, -880.0, -300.0), (Falke, 880.0, -300.0), (Zwilling, 300.0, -1050.0)]),
];

/// Between the halls, twice; the tanks; mill and stores; the foundry; then
/// the power house.
const WORKS_AIMS: [Vec2; 7] = [Vec2::new(-260.0, -102.0), Vec2::new(-260.0, -102.0), Vec2::new(222.0, -56.0), Vec2::new(-131.0, 118.0), Vec2::new(-30.0, -170.0), Vec2::new(-28.0, -26.0), Vec2::new(-28.0, -26.0)];

fn works(l: Layout) -> Level {
    Level {
        n: 2,
        sky: Sky::Dusk,
        prey: Prey::Place { at: WORKS, half: vec2(440.0, 290.0) },
        items: works_items(),
        aims: &WORKS_AIMS,
        enough: 0.5,
        tracks: vec![l.roads[0].clone(), l.rails[1].clone(), l.rivers[0].clone()],
        guns: l.guns,
        sites: works_sites(),
        storms: [(0.15, -380.0), (0.28, 400.0), (0.41, 360.0), (0.52, -420.0), (0.64, -330.0), (0.78, -400.0), (0.90, 430.0)].iter().map(|(t, s)| west(*t, *s)).collect(),
        balloons: [(-540.0, -120.0), (-540.0, 170.0), (560.0, -190.0), (560.0, 90.0), (-250.0, -400.0), (130.0, -410.0), (-120.0, 420.0), (300.0, 430.0)].iter().map(|(x, y)| WORKS + vec2(*x, *y)).collect(),
        waves: &WORKS_WAVES,
        groups: &[
            ("Convoy wiped out", 1),
            ("Fuel dump destroyed", 0),
            ("Train wrecked", 3),
            ("Their airstrip is finished", 3),
            ("Coal barges sunk", 0),
            ("Fuel dump destroyed", 1),
            ("The smoke screen is lifting", 3),
        ],
        dam: false,
        wind: Vec2::ZERO,
        scramble: Some(3),
        airborne: "Airborne. The red arrow points to the engine works",
        finished: "The engine works is finished",
        won: "Krellheim will build no more engines.",
        no_bombs: "The works is still running. The big halls take two.",
        tally: "Works wrecked",
    }
}

fn works_layout() -> Layout {
    let t = WORKS;
    let mut guns: Vec<Vec2> = [(0.14, 60.0), (0.22, -380.0), (0.25, 310.0), (0.38, 150.0), (0.44, -300.0), (0.50, 330.0), (0.59, -90.0), (0.66, -470.0), (0.79, 330.0), (0.89, -90.0)].iter().map(|(t, s)| west(*t, *s)).collect();
    guns.extend([(-540.0, 330.0), (540.0, 310.0), (540.0, -330.0), (-540.0, -340.0)].iter().map(|(x, y)| t + vec2(*x, *y)));
    Layout {
        seed: 88,
        forest: 0.42,
        snow: false,
        rivers: vec![
            Path::new(&[(-12000.0, -4300.0, 120.0), (-9500.0, -5900.0, 130.0), (-7400.0, -7300.0, 150.0), (-5600.0, -8900.0, 140.0), (-3800.0, -11000.0, 150.0), (-2500.0, -14000.0, 160.0)]),
            Path::new(&[(-19500.0, -11300.0, 90.0), (-16500.0, -12900.0, 100.0), (-13400.0, -13900.0, 110.0), (-12000.0, -16500.0, 120.0), (-12500.0, -20500.0, 130.0)]),
        ],
        roads: vec![
            Path::new(&[(700.0, 900.0, 13.0), (330.0, -900.0, 13.0), (-900.0, -1800.0, 13.0), (-2700.0, -2300.0, 13.0), (-4100.0, -4500.0, 13.0), (-6100.0, -5700.0, 13.0), (-7600.0, -8000.0, 13.0), (-9700.0, -9300.0, 13.0), (-11300.0, -11700.0, 13.0), (-13500.0, -13000.0, 13.0), (-14700.0, -14700.0, 13.0), (-15000.0, -16200.0, 13.0), (-17000.0, -16700.0, 13.0), (-20000.0, -17500.0, 13.0)]),
            Path::new(&[(-3500.0, 1500.0, 11.0), (-2900.0, -600.0, 11.0), (-2700.0, -2300.0, 11.0), (-1900.0, -4200.0, 11.0), (-1300.0, -8000.0, 11.0)]),
            Path::new(&[(-13500.0, -6500.0, 11.0), (-11200.0, -8000.0, 11.0), (-9700.0, -9300.0, 11.0), (-8300.0, -11400.0, 11.0), (-7700.0, -15000.0, 11.0)]),
        ],
        rails: vec![
            Path::new(&[(-24000.0, -14700.0, 20.0), (-19500.0, -15000.0, 20.0), (t.x - 1000.0, t.y + 225.0, 20.0), (t.x - 420.0, t.y + 225.0, 20.0), (t.x + 420.0, t.y + 225.0, 20.0), (t.x + 1000.0, t.y + 225.0, 20.0), (-12000.0, -14900.0, 20.0), (-8000.0, -16300.0, 20.0), (-3000.0, -16000.0, 20.0)]),
            Path::new(&[(-9000.0, -1300.0, 20.0), (-6000.0, -2900.0, 20.0), (-4000.0, -4000.0, 20.0), (-1500.0, -5700.0, 20.0), (2500.0, -6500.0, 20.0)]),
        ],
        towns: vec![
            Town { pos: vec2(-2700.0, -2300.0), r: 420.0, rot: 0.3, city: false },
            Town { pos: vec2(-9700.0, -9300.0), r: 850.0, rot: 0.65, city: true },
            Town { pos: vec2(-13500.0, -13000.0), r: 430.0, rot: 0.6, city: false },
            Town { pos: vec2(-17200.0, -16700.0), r: 1050.0, rot: 0.2, city: true },
        ],
        mountains: vec![(vec2(-3900.0, -9600.0), 1900.0), (vec2(-11600.0, -5200.0), 2000.0), (vec2(-20500.0, -20000.0), 2600.0)],
        pieces: vec![(Piece::Airfield, Vec2::ZERO, 0.0), (Piece::Works, t, 0.0), (Piece::Strip, field().0, field().1), (Piece::Depot, stands()[0].0, stands()[0].1), (Piece::Depot, stands()[1].0, stands()[1].1)],
        guns,
    }
}

fn works_sites() -> Vec<Site> {
    let mut v = vec![];
    for i in 0..7 {
        v.push(Site::new(What::Truck, Vec2::ZERO, 0.0, 0, Some((0, 2700.0 - i as f32 * 48.0))));
    }
    for i in 0..10 {
        let what = match i { 0 => What::Loco, 3..=5 => What::Wagon(3), _ => What::Wagon(i % 2 * 2) };
        v.push(Site::new(what, Vec2::ZERO, 0.0, 2, Some((1, 4300.0 - if i == 0 { 0.0 } else { 26.0 + i as f32 * 54.0 }))));
    }
    for i in 0..5 {
        v.push(Site::new(What::Barge, Vec2::ZERO, 0.0, 4, Some((2, 4300.0 - i as f32 * 105.0))));
    }
    for (group, (c, a)) in [(1, stands()[0]), (5, stands()[1])] {
        for (x, y) in [(-48.0, -28.0), (0.0, -28.0), (48.0, -28.0), (-48.0, 28.0), (0.0, 28.0), (48.0, 28.0)] {
            v.push(Site::new(What::Tank, c + rot(vec2(x, y), a), a, group, None));
        }
    }
    let (c, a) = field();
    for i in 0..6 {
        v.push(Site::new(What::Parked, c + rot(vec2(-88.0, -250.0 + i as f32 * 84.0), a), 1.2 + a, 3, None));
    }
    for (x, y) in [(-455.0, -150.0), (-455.0, 130.0), (-40.0, 300.0), (455.0, 160.0), (455.0, -130.0), (40.0, -300.0)] {
        v.push(Site::new(What::Smoker, WORKS + vec2(x, y), 0.0, 6, None));
    }
    v
}

// ------------------------------------------------- campaign 4, the Eisental dam

pub const EISENTAL: Vec2 = Vec2::new(7500.0, -21000.0);

/// A spot on the direct line to the dam, as `route`.
fn north(t: f32, side: f32) -> Vec2 {
    EISENTAL * t + vec2(-EISENTAL.y, EISENTAL.x).normalize() * side
}

fn yards() -> [(Vec2, f32); 2] {
    [(north(0.31, -200.0), 0.2), (north(0.74, 230.0), -0.3)]
}

const DAM_WAVES: [Wave; 9] = [
    (0.08, &[(Falke, -880.0, -380.0), (Falke, 880.0, -380.0)]),
    (0.18, &[(Dorn, -260.0, 900.0), (Dorn, 260.0, 960.0), (Falke, 880.0, -400.0)]),
    (0.29, &[(Zwilling, 0.0, -1000.0), (Falke, -880.0, -300.0)]),
    (0.40, &[(Ace, 300.0, -980.0), (Falke, -850.0, -400.0)]),
    (0.51, &[(Falke, 0.0, -950.0), (Falke, -150.0, -1050.0), (Falke, 150.0, -1050.0)]),
    (0.62, &[(Zwilling, -450.0, -950.0), (Zwilling, 450.0, -950.0)]),
    (0.73, &[(Dorn, 0.0, 940.0), (Falke, 880.0, -300.0)]),
    (0.85, &[(Falke, -880.0, 0.0), (Falke, 880.0, 0.0), (Zwilling, 200.0, -1000.0)]),
    // Everything they have left.
    (0.95, &[(Falke, -880.0, -300.0), (Falke, 880.0, -300.0), (Dorn, 100.0, 940.0), (Zwilling, 300.0, -1050.0)]),
];

/// Along the face of the wall, from the middle outwards.
const DAM_AIMS: [Vec2; 7] = [Vec2::new(0.0, 56.0), Vec2::new(50.0, 59.0), Vec2::new(-50.0, 59.0), Vec2::new(85.0, 63.0), Vec2::new(-85.0, 63.0), Vec2::new(25.0, 57.0), Vec2::new(-25.0, 57.0)];

fn dam(l: Layout) -> Level {
    // Six laps of the lake, more than any flight can last.
    let mut laps = vec![];
    for _ in 0..6 {
        laps.extend([(150.0, -700.0), (190.0, -1300.0), (120.0, -2000.0), (-40.0, -2500.0), (-200.0, -2000.0), (-150.0, -1300.0), (-130.0, -700.0), (0.0, -330.0)].map(|(x, y)| (EISENTAL.x + x, EISENTAL.y + y, 1.0)));
    }
    Level {
        n: 3,
        sky: Sky::Snow,
        prey: Prey::Place { at: EISENTAL, half: vec2(440.0, 330.0) },
        items: vec![],
        aims: &DAM_AIMS,
        enough: 1.0,
        tracks: vec![l.roads[0].clone(), l.rails[0].clone(), Path::new(&laps)],
        guns: l.guns,
        sites: dam_sites(),
        storms: [(0.13, 380.0), (0.25, -420.0), (0.37, 400.0), (0.48, -380.0), (0.58, 430.0), (0.70, -430.0), (0.82, 420.0), (0.91, -440.0)].iter().map(|(t, s)| north(*t, *s)).collect(),
        // Strung across the valley below the dam, and over the wall.
        balloons: [(-470.0, 620.0), (-290.0, 660.0), (-110.0, 640.0), (110.0, 670.0), (290.0, 640.0), (470.0, 620.0), (-420.0, -180.0), (420.0, -180.0)].iter().map(|(x, y)| EISENTAL + vec2(*x, *y)).collect(),
        waves: &DAM_WAVES,
        groups: &[
            ("Convoy wiped out", 1),
            ("Fuel dump destroyed", 0),
            ("Train wrecked", 3),
            ("The gunboats are sunk", 3),
            ("Convoy wiped out", 1),
            ("Fuel dump destroyed", 0),
        ],
        dam: true,
        wind: vec2(26.0, 9.0),
        scramble: None,
        airborne: "Airborne. The red arrow points to the dam",
        finished: "The dam is going",
        won: "The Eisental dam is broken. The war in the valley is over.",
        no_bombs: "The wall held. Only hits on the wall count.",
        tally: "Wall broken",
    }
}

fn dam_layout() -> Layout {
    let t = EISENTAL;
    let lake = |x: f32, y: f32, w: f32| (t.x + x * DAM, t.y + y * DAM, w * DAM);
    let on = |k: f32, s: f32, w: f32| { let p = north(k, s); (p.x, p.y, w) };
    let mut guns: Vec<Vec2> = [(0.12, 80.0), (0.19, -360.0), (0.23, 340.0), (0.35, 140.0), (0.42, -330.0), (0.47, 330.0), (0.56, -80.0), (0.65, 360.0), (0.68, -420.0), (0.79, 60.0), (0.88, -350.0)].iter().map(|(t, s)| north(*t, *s)).collect();
    guns.extend([(-560.0, 250.0), (560.0, 230.0), (-480.0, -260.0), (490.0, -300.0)].iter().map(|(x, y)| t + vec2(*x, *y)));
    Layout {
        seed: 104,
        forest: 0.50,
        snow: true,
        rivers: vec![
            // The lake, up to the wall.
            Path::new(&[lake(700.0, -3300.0, 60.0), lake(250.0, -2500.0, 190.0), lake(-60.0, -1700.0, 330.0), lake(40.0, -900.0, 330.0), lake(-40.0, -420.0, 390.0), lake(10.0, -170.0, 330.0), lake(0.0, 34.0, 356.0)]),
            // And the river out of it, down the valley towards home.
            Path::new(&[(t.x, t.y + 34.0, 150.0), (t.x, t.y + 350.0, 135.0), (t.x + 60.0, t.y + 900.0, 110.0), on(0.90, 260.0, 105.0), on(0.80, -380.0, 110.0), on(0.68, 180.0, 115.0), on(0.55, -300.0, 120.0), on(0.44, 100.0, 125.0), on(0.33, 500.0, 130.0), on(0.24, 1500.0, 140.0), (6500.0, -3000.0, 150.0), (10000.0, -1500.0, 160.0)]),
        ],
        roads: vec![
            Path::new(&[(700.0, 900.0, 13.0), (330.0, -900.0, 13.0), (1200.0, -2300.0, 13.0), (1500.0, -4100.0, 13.0), (2750.0, -6200.0, 13.0), (2700.0, -8300.0, 13.0), (4100.0, -10600.0, 13.0), (4000.0, -12500.0, 13.0), (5800.0, -14600.0, 13.0), (6300.0, -16700.0, 13.0), (6900.0, -18700.0, 13.0), (8300.0, -20100.0, 13.0), (8700.0, -21600.0, 13.0)]),
            Path::new(&[(-3500.0, -4700.0, 11.0), (-800.0, -4200.0, 11.0), (1500.0, -4100.0, 11.0), (4500.0, -4700.0, 11.0), (8500.0, -4200.0, 11.0)]),
            Path::new(&[(-1500.0, -13300.0, 11.0), (1500.0, -12600.0, 11.0), (4000.0, -12500.0, 11.0), (7500.0, -12900.0, 11.0)]),
        ],
        rails: vec![Path::new(&[(-6000.0, -9300.0, 20.0), (-2500.0, -9000.0, 20.0), (1000.0, -9500.0, 20.0), (3300.0, -9300.0, 20.0), (6000.0, -8900.0, 20.0), (10000.0, -9500.0, 20.0)])],
        towns: vec![
            Town { pos: vec2(1500.0, -4100.0), r: 430.0, rot: 0.2, city: false },
            Town { pos: vec2(4000.0, -12500.0), r: 700.0, rot: 0.15, city: true },
            Town { pos: vec2(6600.0, -17700.0), r: 400.0, rot: 0.5, city: false },
        ],
        mountains: vec![(vec2(-900.0, -7000.0), 2000.0), (vec2(7200.0, -7400.0), 2100.0), (vec2(1600.0, -15300.0), 2300.0), (vec2(8800.0, -15500.0), 2200.0), (t + vec2(-1650.0, -300.0), 2300.0), (t + vec2(1700.0, -200.0), 2300.0), (t + vec2(-2200.0, -4200.0), 2700.0), (t + vec2(2700.0, -3700.0), 2700.0)],
        pieces: vec![(Piece::Airfield, Vec2::ZERO, 0.0), (Piece::HighDam, t, 0.0), (Piece::Depot, yards()[0].0, yards()[0].1), (Piece::Depot, yards()[1].0, yards()[1].1)],
        guns,
    }
}

fn dam_sites() -> Vec<Site> {
    let mut v = vec![];
    for (group, start, n) in [(0, 3300.0, 7), (4, 14300.0, 8)] {
        for i in 0..n {
            v.push(Site::new(What::Truck, Vec2::ZERO, 0.0, group, Some((0, start - i as f32 * 48.0))));
        }
    }
    for i in 0..10 {
        let what = match i { 0 => What::Loco, 4..=6 => What::Wagon(3), _ => What::Wagon(i % 2) };
        v.push(Site::new(what, Vec2::ZERO, 0.0, 2, Some((1, 6300.0 - if i == 0 { 0.0 } else { 26.0 + i as f32 * 54.0 }))));
    }
    for i in 0..3 {
        v.push(Site::new(What::Gunboat, Vec2::ZERO, 0.0, 3, Some((2, 1260.0 + i as f32 * 1400.0))));
    }
    for (group, (c, a)) in [(1, yards()[0]), (5, yards()[1])] {
        for (x, y) in [(-48.0, -28.0), (0.0, -28.0), (48.0, -28.0), (-48.0, 28.0), (0.0, 28.0), (48.0, 28.0)] {
            v.push(Site::new(What::Tank, c + rot(vec2(x, y), a), a, group, None));
        }
    }
    v
}
