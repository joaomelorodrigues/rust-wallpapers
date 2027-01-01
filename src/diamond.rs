//! A diamond sword in a hill of grass blocks, in a world of cubes. After Minecraft; drawn from scratch.

use crate::art::*;
use crate::stage::*;
use std::f64::consts::PI;

const NIGHT: Key = Key {
    hour: 0., sky: [0x05070f, 0x080c1a, 0x0d1428, 0x131d38, 0x1b294a], far: 0x18243f, near: 0x060a14,
    cloud: [0x141c30, 0x26324e], light: [0.22, 0.29, 0.46],
};
const NOON: Key = Key {
    hour: 9.5, sky: [0x5f97f4, 0x6ea3f8, 0x82b2fc, 0x9cc4fe, 0xc0daff], far: 0xb8d4fc, near: 0x2c4a24,
    cloud: [0xc4d6ee, 0xffffff], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key {
        hour: 7.2, sky: [0x4a64b0, 0x7a80c0, 0xbc94b8, 0xf4ac90, 0xffd08c], far: 0xf0b8a0, near: 0x2c3440,
        cloud: [0xb890b0, 0xffd8bc], light: [0.98, 0.8, 0.72],
    },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key {
        hour: 18.2, sky: [0x4c74c4, 0x7c90c8, 0xc0a4a8, 0xf8b470, 0xffd070], far: 0xf4bc84, near: 0x3c3428,
        cloud: [0xc49890, 0xffdca4], light: [1.04, 0.86, 0.72],
    },
    Key {
        hour: 19.8, sky: [0x1c2450, 0x343468, 0x68487c, 0xb8586c, 0xf07c4c], far: 0x905870, near: 0x181828,
        cloud: [0x4c3c64, 0xc87078], light: [0.5, 0.42, 0.56],
    },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];

/// What blocks are painted with, each from dark to light.
const RAMPS: [&[u32]; 7] = [
    &[0x28441a, 0x365a20, 0x467028, 0x568630, 0x669c3a, 0x78b046, 0x90c45a],
    &[0x182c10, 0x244216, 0x325a1c, 0x447426, 0x5a9032],
    &[0x3a281b, 0x593d29, 0x79553a, 0x966c4a, 0xb9855c],
    &[0x505054, 0x6c6c6c, 0x868686, 0xa0a0a0],
    &[0x2e2314, 0x4c3d26, 0x745a36, 0x957546],
    &[0xac9c6e, 0xd0c290, 0xe6deb4],
    &[0x305cbc, 0x3c70dc, 0x5c8cec],
];
/// Where each begins, and how many there are in all.
const FIRST: [usize; 7] = [0, 7, 12, 17, 21, 25, 28];
const ALL: usize = 31;
/// Steps of the haze that lies over what is far.
const HAZES: usize = 5;
/// The colours of the item, `a` to `k` in `ITEM`, by day and by the light of the torches.
const GEM: [(u32, u32); 11] = [
    (0x0e3f36, 0x0c3430), (0xa4fdf0, 0x8ce8dc), (0x082520, 0x061c1c), (0x2bc7ac, 0x24a894), (0x33ebcb, 0x2accb4), (0x156355, 0x125048),
    (0x1e8a77, 0x187060), (0x493615, 0x463010), (0x684e1e, 0x644418), (0x896727, 0x845820), (0x281e0b, 0x241a0a),
];
/// Stalk and leaves, a red and a yellow flower; then the stick of a torch.
const SMALL: [u32; 9] = [0x2a6a1c, 0x4c9a2c, 0xee2c2c, 0xa01c1c, 0xffec4c, 0xf0a020, 0xa88654, 0x6d5736, 0x3c2e1a];

const PAINTS: [Paint; ALL * HAZES + GEM.len() * 2 + SMALL.len()] = {
    let mut paints = [const { Paint::Depth(0.) }; ALL * HAZES + GEM.len() * 2 + SMALL.len()];
    let (mut n, mut haze) = (0, 0);
    while haze < HAZES {
        let mut ramp = 0;
        while ramp < RAMPS.len() {
            let mut i = 0;
            while i < RAMPS[ramp].len() {
                paints[n] = Paint::Lit(RAMPS[ramp][i], haze as f64 * 0.21);
                n += 1;
                i += 1;
            }
            ramp += 1;
        }
        haze += 1;
    }
    let mut i = 0;
    while i < GEM.len() {
        let (day, on) = GEM[i];
        paints[n + i] = Paint::Lamp(day, on);
        // Its side, in shade: six tenths of each colour.
        paints[n + GEM.len() + i] = Paint::Lamp(dim(day), dim(on));
        i += 1;
    }
    let mut i = 0;
    while i < SMALL.len() {
        paints[n + GEM.len() * 2 + i] = Paint::Lit(SMALL[i], 0.);
        i += 1;
    }
    paints
};
const SWORD: u8 = PAINT + (ALL * HAZES) as u8;
const PLANT: u8 = SWORD + GEM.len() as u8 * 2;

const fn dim(c: u32) -> u32 {
    ((c >> 16) * 6 / 10) << 16 | ((c >> 8 & 255) * 6 / 10) << 8 | ((c & 255) * 6 / 10)
}

/// The item as the game has it, sixteen by sixteen.
const ITEM: [&[u8; 16]; 16] = [
    b".............aaa", b"............abbc", b"...........abdbc", b"..........abdbc.", b".........abdec..", b"........abdec...", b"..aa...aedec....", b"..afa.aedec.....",
    b"...agcegec......", b"...aggfec.......", b"....afac........", b"...hicaac.......", b"..hjk.ccac......", b"aaik....cc......", b"afc.............", b"ccc.............",
];

/// Small things, a letter for each sixteenth of a block, from `PLANT` on.
const POPPY: &[&str] = &["..cd.", ".cddc", "ccdcd", "cdccd", ".cdc.", "..b..", "..b..", "..a..", "a.b.a", ".aba."];
const DANDELION: &[&str] = &[".ee.", "eefe", "efee", ".ef.", ".bb.", "abb.", ".bba", ".ab."];
const TUFT: &[&str] = &["..b....b.", "b.b..b.b.", "b.bb.b.b.", ".bab.bbb.", ".babbbab.", ".bababab."];
const TORCH: &[&str] = &["gi", "hi", "gi", "gh", "gi", "hi", "gi", "gi"];
/// A chicken, walking, then pecking.
const HEN: [&[&str]; 2] = [&["..rr..", ".wwww.", "wwwwww", ".wwww.", "..w.w."], &["..rr..", ".wwww.", "wwwww.", ".www..", "..w.w."]];

// Kinds of block; what is over 0 is solid. Less one, they are places in RAMPS.
const GRASS: u8 = 1;
const LEAVES: u8 = 2;
const DIRT: u8 = 3;
const STONE: u8 = 4;
const LOG: u8 = 5;
const SAND: u8 = 6;
const WATER: u8 = 7;

/// Blocks across, up and into the distance; and where among them the block with the sword is.
const SIZE: [i32; 3] = [224, 44, 150];
const ORIGIN: [i32; 3] = [112, 18, 14];
/// The top of the lake, from the foot of the sword.
const LEVEL: i32 = -7;
/// Whoever looks: how high over the foot of the sword, how far from it, and how far round to the right.
const EYE: f64 = 1.5;
const AWAY: f64 = 6.6;
const TURN: f64 = 0.42;

struct World {
    cells: Vec<u8>,
    /// The highest block of land in each place, and the highest of all, trees too.
    tops: Vec<i32>,
    high: Vec<i32>,
}

/// One place that the rays of a column of the screen go over: from where to where, the side they come in by,
/// and how steep a ray may be at most to touch what stands there.
struct Step {
    from: f64,
    to: f64,
    side: usize,
    x: i32,
    z: i32,
    slope: f64,
}

impl World {
    fn new() -> Self {
        let mut world = World { cells: vec![0; (SIZE[0] * SIZE[1] * SIZE[2]) as usize], tops: vec![], high: vec![i32::MIN; (SIZE[0] * SIZE[2]) as usize] };
        for z in -ORIGIN[2]..SIZE[2] - ORIGIN[2] {
            for x in -ORIGIN[0]..SIZE[0] - ORIGIN[0] {
                let top = height(x, z);
                world.tops.push(top);
                let kind = if top > 9 + (hash(x as f64, z as f64) * 3.) as i32 { STONE } else if top <= LEVEL + 1 && z > 8 { SAND } else { GRASS };
                for y in -ORIGIN[1]..=top {
                    world.put([x, y, z], if y == top { kind } else if kind == GRASS && y > top - 4 { DIRT } else { STONE });
                }
                for y in top + 1..=LEVEL {
                    world.put([x, y, z], WATER);
                }
            }
        }
        for (x, z, tall) in [(-9, 5, 5), (-10, 14, 6), (11, 5, 4), (22, 11, 5)] {
            world.oak(x, z, tall);
        }
        for i in 0..150 {
            let n = i as f64;
            let (x, z) = ((hash(n, 60.) * 200.) as i32 - 100, 14 + (hash(n, 61.) * 110.) as i32);
            if fractal(x as f64 / 19., z as f64 / 19. + 40.) > 0.5 && (LEVEL + 2..9).contains(&world.top(x, z)) {
                world.oak(x, z, 4 + (hash(n, 62.) * 3.) as i32);
            }
        }
        world
    }

    fn top(&self, x: i32, z: i32) -> i32 {
        self.tops[((z + ORIGIN[2]) * SIZE[0] + x + ORIGIN[0]) as usize]
    }
    fn at(&self, [x, y, z]: [i32; 3]) -> u8 {
        let (x, y, z) = (x + ORIGIN[0], y + ORIGIN[1], z + ORIGIN[2]);
        if x < 0 || y < 0 || z < 0 || x >= SIZE[0] || y >= SIZE[1] || z >= SIZE[2] {
            return 0;
        }
        self.cells[((z * SIZE[0] + x) * SIZE[1] + y) as usize]
    }
    fn put(&mut self, [x, y, z]: [i32; 3], kind: u8) {
        let (x, y, z) = (x + ORIGIN[0], y + ORIGIN[1], z + ORIGIN[2]);
        if x >= 0 && y >= 0 && z >= 0 && x < SIZE[0] && y < SIZE[1] && z < SIZE[2] {
            let place = z * SIZE[0] + x;
            self.cells[(place * SIZE[1] + y) as usize] = kind;
            self.high[place as usize] = self.high[place as usize].max(y - ORIGIN[1]);
        }
    }

    /// An oak: two layers of five by five leaves, and two of three by three, some corners gone.
    fn oak(&mut self, x: i32, z: i32, tall: i32) {
        let foot = self.top(x, z) + 1;
        for (layer, half) in [(tall - 3, 2_i32), (tall - 2, 2), (tall - 1, 1), (tall, 1)] {
            for i in -half..=half {
                for k in -half..=half {
                    let corner = i.abs() == half && k.abs() == half;
                    let gone = layer == tall || hash((x + i) as f64, (z + k) as f64 + layer as f64 * 7.) < 0.5;
                    let at = [x + i, foot + layer, z + k];
                    if !(corner && gone) && self.at(at) == 0 {
                        self.put(at, LEAVES);
                    }
                }
            }
        }
        for y in 0..tall {
            self.put([x, foot + y, z], LOG);
        }
    }

    /// The way over the ground, which all rays of one column of the screen share.
    fn path(&self, eye: [f64; 3], ray: [f64; 2]) -> Vec<Step> {
        let from = [eye[0], eye[2]];
        let mut cell = from.map(|v| v.floor() as i32);
        let each = ray.map(|v| 1. / v.abs().max(1e-9));
        let mut next: [f64; 2] = std::array::from_fn(|i| {
            let part = from[i] - from[i].floor();
            each[i] * if ray[i] > 0. { 1. - part } else { part }
        });
        let (mut path, mut far, mut side) = (vec![], 0., 0);
        loop {
            let (x, z) = (cell[0] + ORIGIN[0], cell[1] + ORIGIN[2]);
            if x < 0 || z < 0 || x >= SIZE[0] || z >= SIZE[2] {
                return path;
            }
            let i = (next[1] < next[0]) as usize;
            let over = self.high[(z * SIZE[0] + x) as usize] as f64 + 1. - eye[1];
            path.push(Step { from: far, to: next[i], side, x: cell[0], z: cell[1], slope: over / if over > 0. { far.max(1e-9) } else { next[i] } });
            (far, side) = (next[i], i * 2);
            next[i] += each[i];
            cell[i] += if ray[i] > 0. { 1 } else { -1 };
        }
    }

    /// The first block on a ray that goes `up` so much: how far, which one, and its side: 0 across, 1 up, 2 deep.
    fn meet(&self, path: &[Step], eye: f64, up: f64) -> Option<(f64, [i32; 3], usize)> {
        for s in path {
            if up >= s.slope {
                continue;
            }
            let (mut y, end) = ((eye + up * s.from).floor() as i32, (eye + up * s.to).floor() as i32);
            if self.at([s.x, y, s.z]) != 0 {
                return Some((s.from, [s.x, y, s.z], s.side));
            }
            while y != end {
                y += (end - y).signum();
                if self.at([s.x, y, s.z]) != 0 {
                    let edge = if up > 0. { y } else { y + 1 };
                    return Some(((edge as f64 - eye) / up, [s.x, y, s.z], 1));
                }
            }
        }
        None
    }
}

/// The highest block of the land, from the one the sword is in.
fn height(x: i32, z: i32) -> i32 {
    let (px, pz) = (x as f64, z as f64);
    // The hill goes down in steps on all sides.
    let d = (x.abs().max(z.abs()) as f64).max((x.abs() + z.abs()) as f64 * 0.72);
    let hill = if d < 0.5 { 0. } else if d < 2.5 { -1. } else { -1.2 - (d - 1.6) * 0.8 - (noise(px / 2.3 + 9., pz / 2.3 + 4.) - 0.5) * 1.6 };
    if d < 4. {
        return round(hill);
    }
    let rise = fractal(px / 34. + 20., pz / 34. + 7.);
    let sides = smooth(14., 60., (px - pz * 0.4).abs()) * 5.;
    let mut land = -5.3 + (rise - 0.3).max(0.) * 14. * smooth(8., 40., pz) + sides * rise + smooth(60., 110., pz) * (rise * 52. - 11.).max(0.);
    let lake = ((px - 13.) / 13.).hypot((pz - 25.) / 12.) + (noise(px / 5., pz / 5.) - 0.5) * 0.5;
    land = mix(-9.5, land, smooth(0.7, 1.25, lake));
    (round(hill.max(land))).clamp(-ORIGIN[1] + 1, SIZE[1] - ORIGIN[1] - 9)
}

pub struct Diamond {
    stage: Stage,
    /// A pixel of the lake, and where in its waves it is.
    lake: Vec<(u32, f32)>,
    /// What the torches light: a pixel, the light on it, and which torch is next to it.
    warm: Vec<(u32, [f32; 3], u8)>,
    /// The flames: the middle of each, the size of its two by two dots, and which torch it is.
    flames: Vec<(f64, f64, f64, f64)>,
    /// Pixels of the blade that shine, and how far up it they are.
    blade: Vec<(u32, f32)>,
    unit: f64,
    clouds: Vec<bool>,
}

/// Clouds are a map of squares that goes round.
const MAP: i32 = 64;

impl Diamond {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        let unit = floor.min(wide * 1.12);
        let horizon = round(floor * 0.56);
        let mut stage = Stage::new(w, h, horizon, &KEYS, &PAINTS);
        let world = World::new();
        let focal = unit * 1.05;
        let (sin, cos) = TURN.sin_cos();
        let eye = [0.5 - sin * AWAY, 1. + EYE, 0.5 - cos * AWAY];
        // Where a place of the world is on the screen, and how far.
        let see = |p: [f64; 3]| {
            let (x, z) = (p[0] - eye[0], p[2] - eye[2]);
            let deep = x * sin + z * cos;
            (wide * 0.5 + (x * cos - z * sin) / deep * focal, horizon as f64 - (p[1] - eye[1]) / deep * focal, deep)
        };
        let ground = |x: i32, z: i32| world.top(x, z) as f64 + 1.;
        let torches: Vec<[f64; 3]> = [(-1, 1), (2, 1), (-5, 7), (15, 7), (-7, 20), (-14, 40), (36, 36), (8, 44)]
            .iter().map(|(x, z)| [*x as f64 + 0.5, ground(*x, *z), *z as f64 + 0.5]).collect();

        // Light goes from block to block, and loses the same with each: how much is left, and of which torch.
        let torchlight = |p: [f64; 3]| {
            let mut most = (0., 0);
            for (n, t) in torches.iter().enumerate() {
                let v = 1. - ((p[0] - t[0]).abs() + (p[1] - t[1] - 0.5).abs() + (p[2] - t[2]).abs()) / 8.5;
                if v > most.0 {
                    most = (v, n as u8);
                }
            }
            (most.0.powf(1.5), most.1)
        };
        let mut depth = vec![f64::MAX; (w * h) as usize];
        let (mut lake, mut warm) = (vec![], vec![]);
        for x in 0..w {
            let across = (x as f64 + 0.5 - wide * 0.5) / focal;
            let (rx, rz) = (sin + across * cos, cos - across * sin);
            let path = world.path(eye, [rx, rz]);
            for y in 0..h {
                let up = (horizon as f64 - y as f64 - 0.5) / focal;
                let ray = [rx, up, rz];
                let Some((far, cell, side)) = world.meet(&path, eye[1], up) else { continue };
                let i = (y * w + x) as usize;
                depth[i] = far;
                let hit: [f64; 3] = std::array::from_fn(|j| eye[j] + ray[j] * far - cell[j] as f64);
                let mut front = cell;
                front[side] -= if ray[side] > 0. { 1 } else { -1 };
                // Across the side, and down it.
                let (u, v) = match side { 0 => (hit[2], 1. - hit[1]), 1 => (hit[0], hit[2]), _ => (hit[0], 1. - hit[1]) };
                let (u, v) = (u.clamp(0., 0.999), v.clamp(0., 0.999));
                let kind = world.at(cell);
                let (ramp, tone) = block(kind, side, cell, (u, v), focal / far);
                // Corners between blocks are darker, and so is what is under a tree.
                let axes = match side { 0 => (2, 1), 1 => (0, 2), _ => (0, 1) };
                let near = |a: i32, b: i32| {
                    let mut p = front;
                    p[axes.0] += a;
                    p[axes.1] += b;
                    (world.at(p) != 0) as i32 as f64
                };
                let (tu, tv) = (((u * 8.).floor() + 0.5) / 8., ((if side == 1 { v } else { 1. - v } * 8.).floor() + 0.5) / 8.);
                let (a, b) = (if tu < 0.5 { -1 } else { 1 }, if tv < 0.5 { -1 } else { 1 });
                let (ka, kb) = ((tu - 0.5).abs() * 2., (tv - 0.5).abs() * 2.);
                // Too small to be seen from far.
                let close = far < 45.;
                let shut = if close { (near(a, 0) * ka).max(near(0, b) * kb).max(near(a, b) * ka * kb) } else { 0. };
                let roof = close && (1..7).any(|n| world.at([front[0], front[1] + n, front[2]]) == LEAVES);
                let light = [0.7, 1., 0.84][side] * (1. - shut * 0.34) * if roof && kind != LEAVES { 0.76 } else { 1. };
                let colours = RAMPS[ramp].len();
                // Water keeps to its middle colour, as its waves are drawn with the one under it and the one over it.
                let step = if kind == WATER { 1 } else { (tone * light * colours as f64).floor().clamp(0., colours as f64 - 1.) as usize };
                // The haze has edges, softened a little.
                let haze = (smooth(12., 100., far) * 4.9 + (dither(x, y) - 0.5) * 0.6).floor().clamp(0., HAZES as f64 - 1.) as usize;
                stage.back[i] = PAINT + (haze * ALL + FIRST[ramp] + step) as u8;
                if kind == WATER {
                    let (px, pz) = (((cell[0] as f64 + u) * 2.).floor() / 2., ((cell[2] as f64 + v) * 4.).floor() / 4.);
                    lake.push((i as u32, (noise(px * 1.1, pz * 1.9) * 3. + noise(px * 0.4, pz * 0.4)) as f32));
                }
                let part = |j: usize| front[j] as f64 + if j == side { 0.5 } else { ((hit[j] * 4.).floor() + 0.5) / 4. };
                let (level, torch) = torchlight([part(0), part(1), part(2)]);
                if level > 0. {
                    let c = hex(RAMPS[ramp][step]);
                    warm.push((i as u32, warmth(c, level * (1. - haze as f64 * 0.18)), torch));
                }
            }
        }

        // Flowers and grass on the hill and round it. They hide the light on what is behind them, and have their own.
        let mut covered = vec![false; (w * h) as usize];
        let mut lit = vec![];
        let mut small = |rows: &[&str], p: [f64; 3], depth: &[f64]| {
            let (x, y, deep) = see(p);
            let dot = focal / deep / 16.;
            let (level, torch) = torchlight([p[0], p[1] + 0.3, p[2]]);
            if deep < 1. || dot < 0.6 {
                return;
            }
            let (half, tall) = (rows[0].len() as f64 * dot / 2., rows.len() as f64 * dot);
            for j in round(y - tall).max(0)..round(y).min(h) {
                for i in round(x - half).max(0)..round(x + half).min(w) {
                    let (a, b) = ((i as f64 + 0.5 - x + half) / dot, (j as f64 + 0.5 - y + tall) / dot);
                    let row = rows[(b.max(0.) as usize).min(rows.len() - 1)].as_bytes();
                    let c = row[(a.max(0.) as usize).min(row.len() - 1)];
                    let at = (j * w + i) as usize;
                    if c != b'.' && depth[at] > deep - 0.6 {
                        stage.back[at] = PLANT + c - b'a';
                        covered[at] = true;
                        lit.push((at, warmth(hex(SMALL[(c - b'a') as usize]), level), torch));
                    }
                }
            }
        };
        // From far to near.
        let mut plants = vec![];
        for i in 0..260 {
            let n = i as f64;
            let (x, z) = ((hash(n, 50.) * 44.) as i32 - 22, (hash(n, 51.) * 30.) as i32 - 4);
            let p = [x as f64 + 0.3 + hash(n, 52.) * 0.4, ground(x, z), z as f64 + 0.3 + hash(n, 53.) * 0.4];
            if (x, z) != (0, 0) && world.at([x, p[1] as i32 - 1, z]) == GRASS && world.at([x, p[1] as i32, z]) == 0 {
                plants.push(([TUFT, POPPY, TUFT, DANDELION, TUFT][i % 5], p));
            }
        }
        plants.sort_by(|a, b| see(b.1).2.total_cmp(&see(a.1).2));
        for (rows, p) in plants {
            small(rows, p, &depth);
        }
        let mut flames = vec![];
        for (n, t) in torches.iter().enumerate() {
            small(TORCH, *t, &depth);
            let (x, y, deep) = see([t[0], t[1] + 0.56, t[2]]);
            let at = (round(x), round(y));
            if at.0 >= 0 && at.0 < w && at.1 >= 0 && at.1 < h && depth[(at.1 * w + at.0) as usize] > deep - 0.6 {
                flames.push((x, y, focal / deep / 16., n as f64));
            }
        }

        // The sword.
        let (x0, y0, _) = see([0.5, 1., 0.5]);
        let (x0, y0) = (round(x0), round(y0));
        let mut blade = vec![];
        // Turned so that its point is down, a dot of the item is a square on its corner, `k` from middle to corner.
        let k = round(unit * 0.6 / 32.).max(2);
        let texel = |dx: i32, up: i32| -> u8 {
            // Its point is in the ground.
            let (a, b, k) = (up as f64 + 0.5 + 3. * k as f64, dx as f64, 2. * k as f64);
            let (i, j) = (16. - (a - b) / k, (a + b) / k);
            if i < 0. || j < 0. || i >= 16. || j >= 16. { b'.' } else { ITEM[j as usize][i as usize] }
        };
        // Held in a hand, the item is one dot thick: that is its side, to the right.
        let thick = round(k as f64 * 0.9);
        for up in 0..32 * k {
            for dx in -10 * k..=10 * k {
                let c = texel(dx, up);
                let (px, py) = (x0 + dx, y0 - up);
                if c != b'.' {
                    stage.set(px, py, SWORD + c - b'a');
                    if matches!(c, b'b' | b'd' | b'e') && px >= 0 && px < w && py >= 0 {
                        blade.push(((py * w + px) as u32, up as f32 / unit as f32));
                    }
                } else if let Some(c) = (1..=thick).map(|n| texel(dx - n, up)).find(|c| *c != b'.') {
                    stage.set(px, py, SWORD + GEM.len() as u8 + c - b'a');
                }
            }
        }
        flames.retain(|(x, y, ..)| !(SWORD..PLANT).contains(&stage.back[(round(*y) * w + round(*x)) as usize]));
        warm.retain(|(i, ..)| !covered[*i as usize]);
        // Where two stand before each other, the last is seen.
        for (at, c, torch) in lit.into_iter().rev() {
            if std::mem::take(&mut covered[at]) {
                warm.push((at as u32, c, torch));
            }
        }
        warm.retain(|(i, ..)| stage.back[*i as usize] < SWORD || stage.back[*i as usize] >= PLANT);
        lake.retain(|(i, _)| stage.back[*i as usize] < SWORD);

        let clouds = (0..MAP * MAP).map(|i| {
            let (x, z) = ((i % MAP) as f64, (i / MAP) as f64);
            let f = |x: f64, z: f64| noise(x / 4.2, z / 4.2 + 3.) * 0.75 + noise(x / 1.7, z / 1.7 + 50.) * 0.25;
            let m = MAP as f64;
            let row = |z: f64| mix(f(x, z), f(x - m, z), smooth(m - 8., m, x));
            mix(row(z), row(z - m), smooth(m - 8., m, z)) > 0.57
        }).collect();
        Diamond { stage, lake, warm, flames, blade, unit, clouds }
    }
}

/// What a torch adds to a colour.
fn warmth(c: Rgb, v: f64) -> [f32; 3] {
    [c[0] * v, c[1] * v * 0.72, c[2] * v * 0.4].map(|c| c as f32)
}

/// The ramp of a block's side, and how bright it is there, from 0 to 1. `size` is how many pixels a block takes.
fn block(kind: u8, side: usize, cell: [i32; 3], (u, v): (f64, f64), size: f64) -> (usize, f64) {
    // Far away the dots of a block are larger and more alike, or it would all be noise.
    let dots = if size > 24. { 16. } else if size > 12. { 8. } else if size > 6. { 4. } else { 1. };
    let (i, j) = ((u * dots).floor(), (v * dots).floor());
    let seed = (cell[0] * 31 + cell[2] * 57 + side as i32 * 11) as f64 * 16.;
    let dot = hash(seed + i, cell[1] as f64 * 16. + j);
    let vary = (dot - 0.5) * (size / 30.).clamp(0.3, 1.);
    match kind {
        // The green hangs over the side by three or four dots of the sixteen.
        GRASS if side != 1 && j / dots * 16. >= 2. + (hash(seed + i, 3.) * 3.).floor() => (2, 0.56 + vary * 0.62),
        GRASS => (0, 0.72 + vary * 0.42),
        DIRT => (2, 0.56 + vary * 0.62),
        STONE => (3, 0.6 + (hash(seed + (i / 3.).floor(), cell[1] as f64 * 16. + j) - 0.5) * 0.4),
        LOG => (4, 0.56 + (hash(seed + i, (j / 5.).floor()) - 0.5) * 0.6),
        SAND => (5, 0.74 + vary * 0.4),
        WATER => (6, 0.6),
        _ => (1, 0.6 + vary * 0.9),
    }
}

/// A square light in the sky with a square halo in steps. `dots` are the eight by eight of its face.
fn square(canvas: &mut Canvas, back: &[u8], (x, y): (i32, i32), dot: i32, halo: Rgb, face: impl Fn(i32, i32) -> Rgb) {
    let (half, reach) = (dot * 4, dot * 14);
    for py in (y - reach).max(0)..(y + reach).min(canvas.height) {
        for px in (x - reach).max(0)..(x + reach).min(canvas.width) {
            let at = (py * canvas.width + px) as usize;
            if !is_sky(back, at) {
                continue;
            }
            let (i, j) = ((px - x + half).div_euclid(dot), (py - y + half).div_euclid(dot));
            if (0..8).contains(&i) && (0..8).contains(&j) {
                canvas.pixels[at] = pack(face(i, j));
            } else {
                let out = (-i).max(i - 7).max(-j).max(j - 7) as f64;
                let v = (1. - out / 11.).max(0.).powi(2);
                canvas.add(at, halo.map(|c| c * v));
            }
        }
    }
}

impl Scene for Diamond {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        let Stage { canvas, back, now, night, lamps, horizon, .. } = &mut self.stage;
        let (now, night, lamps, horizon) = (*now, *night, *lamps, *horizon);
        let (wide, unit) = (canvas.width as f64, self.unit);

        // The sun by day and the moon by night, each on its way across.
        let dot = round(unit / 98.).max(1);
        let place = |part: f64| (round(wide * mix(0.08, 0.92, part)), round(horizon as f64 * (1.04 - (part * PI).sin() * 0.95)));
        let part = (h - 6.) / 14.2;
        if (0. ..=1.).contains(&part) {
            let low = 1. - (part * PI).sin();
            let halo = [110., mix(90., 50., low), mix(40., 10., low)];
            square(canvas, back, place(part), dot, halo, |i, j| match i.min(7 - i).min(j).min(7 - j) {
                0 => hex(0xffd54a),
                1 => hex(0xfff48c),
                _ => hex(0xffffd8),
            });
        }
        let part = (h + 24. - 19.4) % 24. / 10.4;
        if part <= 1. {
            // Its face is grey to the right and below, as if it were a ball.
            square(canvas, back, place(part), dot, [40. * night, 48. * night, 76. * night], |i, j| {
                let spot = (hash(i as f64 + 3., j as f64 + 21.) * 3.).floor();
                hex(if i > 5 || j > 5 { [0x5f677a, 0x747d93, 0x5f677a] } else { [0xd9e4ff, 0xafb8cc, 0xd9e4ff] }[spot as usize])
            });
        }
        self.drift();
        let Stage { canvas, back, lut, .. } = &mut self.stage;

        for (i, wave) in &self.lake {
            let v = (*wave as f64 * 2. + now * 0.35).fract();
            // Up and down again, so that nothing jumps.
            let v = 1. - (v * 2. - 1.).abs();
            let cell = back[*i as usize] as usize;
            canvas.pixels[*i as usize] = lut[cell + (v > 0.8) as usize - (v < 0.25) as usize];
        }

        if lamps > 0. {
            let breath: [f32; 8] = std::array::from_fn(|n| (lamps * (0.94 + 0.06 * (now * 2.3 + n as f64 * 2.).sin() * (now * 1.1 + n as f64).cos())) as f32);
            for (i, c, torch) in &self.warm {
                let k = breath[*torch as usize];
                canvas.add(*i as usize, c.map(|c| (c * k) as f64));
            }
        }
        for (x, y, dot, n) in &self.flames {
            let size = dot.max(1.);
            canvas.glow(*x, *y, round(dot * 22.).max(5), [120., 74., 26.], (0.12 + 0.5 * lamps) * (0.95 + 0.05 * (now * 2.3 + n).sin()));
            let swap = noise(now * 1.6, n * 9.) > 0.5;
            for (i, j, c) in [(-1., -1., 0xffd800), (0., -1., 0xff8f00), (-1., 0., 0xffff97), (0., 0., 0xffffff)] {
                let c = if swap && j < 0. { if i < 0. { 0xff8f00 } else { 0xffd800 } } else { c };
                for a in 0..round(size) {
                    for b in 0..round(size) {
                        canvas.put(x + i * size + a as f64, y + j * size + b as f64, pack(hex(c)));
                    }
                }
            }
        }

        // Now and then a light goes up the blade.
        let at = (now % 9.) / 9. * 3.2 - 0.3;
        for (i, up) in &self.blade {
            let v = 1. - (*up as f64 - at).abs() / 0.07;
            if v > 0. {
                let v = (v * 3.).ceil() / 3. * mix(70., 46., night);
                canvas.add(*i as usize, [v, v, v]);
            }
        }

        // A chicken wanders the near grass, pecks, and goes on. At night it stays put.
        let k = (unit / 180.).clamp(1.3, 2.2);
        let walk = if lamps > 0.5 { 0.18 } else { (now * 0.035) % 1. };
        let peck = lamps < 0.5 && (now % 5.) < 0.7;
        let x = wide * (0.12 + walk * 0.2);
        let y = canvas.height as f64 - 28. * k;
        let white = pack(mix3([252., 252., 248.], [176., 180., 196.], night));
        let comb = pack([220., 48., 40.]);
        for (j, row) in HEN[peck as usize].iter().enumerate() {
            for (i, c) in row.bytes().enumerate() {
                if c == b'.' {
                    continue;
                }
                let colour = if c == b'r' { comb } else { white };
                for a in 0..round(k) {
                    for b in 0..round(k) {
                        canvas.put(x + i as f64 * k + a as f64, y + j as f64 * k + b as f64, colour);
                    }
                }
            }
        }
    }
}

impl Diamond {
    /// Flat clouds of squares, twelve blocks wide and four thick, all at one height.
    fn drift(&mut self) {
        let Stage { canvas, back, lut, now, horizon, .. } = &mut self.stage;
        let (under, side) = (lut[CLOUD as usize + 2], lut[CLOUD as usize + 4]);
        let focal = self.unit * 1.05;
        let (sin, cos) = TURN.sin_cos();
        let shift = *now * 0.05;
        let w = canvas.width;
        for y in 0..*horizon - 6 {
            let up = (*horizon - y) as f64 / focal;
            // In squares, from the eye to where the row meets the clouds from below, and at their top.
            let (low, high) = (4.2 / up, 4.55 / up);
            if low > 60. {
                break;
            }
            for x in 0..w {
                let i = (y * w + x) as usize;
                if back[i] as usize > SKY {
                    continue;
                }
                let across = (x as f64 + 0.5 - w as f64 * 0.5) / focal;
                let (rx, rz) = (sin + across * cos, cos - across * sin);
                let is = |far: f64| {
                    let (a, b) = ((rx * far + shift + 640.) as i32, (rz * far + 640.) as i32);
                    self.clouds[((b & (MAP - 1)) * MAP + (a & (MAP - 1))) as usize]
                };
                if is(low) {
                    canvas.pixels[i] = under;
                } else if is(high) || is((low + high) * 0.5) {
                    canvas.pixels[i] = side;
                }
            }
        }
    }
}
