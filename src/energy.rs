//! An energy sword on a hill of the ring world. After Halo; drawn from scratch.

use crate::art::*;
use crate::stage::*;
use std::f64::consts::PI;

const NIGHT: Key = Key {
    hour: 0., sky: [0x040614, 0x080c24, 0x0e1638, 0x18264e, 0x263a64], far: 0x22365c, near: 0x060a18,
    cloud: [0x121a3a, 0x2a3a62], light: [0.16, 0.25, 0.42],
};
const NOON: Key = Key {
    hour: 9.5, sky: [0x1c58a8, 0x2e76c0, 0x4c98d4, 0x7cbce2, 0xb4dcea], far: 0x98c8dc, near: 0x24503c,
    cloud: [0xa4c4dc, 0xfcfeff], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key {
        hour: 7.2, sky: [0x34508e, 0x6070ac, 0xa488b4, 0xe8a4a4, 0xffd4a4], far: 0xd8a8b0, near: 0x2c3448,
        cloud: [0xa880a8, 0xffd0b0], light: [1., 0.8, 0.76],
    },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key {
        hour: 18.2, sky: [0x38509a, 0x6c6ea8, 0xb0889c, 0xf0a878, 0xffd488], far: 0xe4ac88, near: 0x3a3438,
        cloud: [0xb07c84, 0xffd49a], light: [1.08, 0.82, 0.62],
    },
    // The dusk of the first landing: brown and violet.
    Key {
        hour: 19.8, sky: [0x1c1c40, 0x342e58, 0x5c4668, 0x90626c, 0xc88c74], far: 0x80607c, near: 0x181630,
        cloud: [0x443658, 0xb07878], light: [0.56, 0.48, 0.64],
    },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];

const PAINTS: [Paint; 46] = [
    // Mountains far off: their snow, their light side and their shade; then the mist at their foot.
    Paint::Lit(0xe8eef4, 0.4), Paint::Lit(0x8098a8, 0.55), Paint::Lit(0x48647c, 0.55), Paint::Depth(0.9),
    // Hills with woods behind the lake.
    Paint::Lit(0x5c8c60, 0.42), Paint::Lit(0x3c6c54, 0.42), Paint::Lit(0x245040, 0.42),
    // Rock, from light to the cracks.
    Paint::Lit(0xecc8ae, 0.06), Paint::Lit(0xcc9c88, 0.08), Paint::Lit(0xa07472, 0.08), Paint::Lit(0x74545e, 0.08), Paint::Lit(0x4c3a4a, 0.08), Paint::Lit(0x2e2636, 0.06),
    // What grows on the rock.
    Paint::Lit(0xa4b850, 0.04), Paint::Lit(0x6e9040, 0.05), Paint::Lit(0x46682e, 0.05), Paint::Lit(0x2a4628, 0.05),
    // The same two on the cliffs behind.
    Paint::Lit(0xd8b4a4, 0.36), Paint::Lit(0xb08c88, 0.36), Paint::Lit(0x84686c, 0.36), Paint::Lit(0x5c4c58, 0.36), Paint::Lit(0x80a058, 0.34), Paint::Lit(0x4c7044, 0.34),
    // Pines, from light to dark.
    Paint::Lit(0x6c9448, 0.03), Paint::Lit(0x44703a, 0.02), Paint::Lit(0x28502e, 0.), Paint::Lit(0x163424, 0.), Paint::Lit(0x0c2018, 0.),
    // The grass of the hill.
    Paint::Lit(0xd0dc68, 0.), Paint::Lit(0xa0c04a, 0.), Paint::Lit(0x74a03a, 0.), Paint::Lit(0x4e802e, 0.), Paint::Lit(0x305e28, 0.), Paint::Lit(0x1c4020, 0.),
    // Metal of the pedestal: its edges, three faces and the grooves; then the lines of light.
    Paint::Lit(0xf4f8fc, 0.), Paint::Lit(0xb4bec8, 0.), Paint::Lit(0x8894a2, 0.), Paint::Lit(0x5a6676, 0.), Paint::Lit(0x363e50, 0.), Paint::Lit(0x1e2434, 0.),
    Paint::Lamp(0x8cf0ff, 0x7ce8ff),
    // The hilt, which its own blades light.
    Paint::Lamp(0xe4f0fc, 0xb4e0fc), Paint::Lamp(0x8c9cb4, 0x5c84b4), Paint::Lamp(0x4c5870, 0x2c4878), Paint::Lamp(0x2a3044, 0x182844), Paint::Lamp(0x141826, 0x0a1024),
];
const PEAK: u8 = PAINT;
const WOOD: u8 = PAINT + 4;
const ROCK: u8 = PAINT + 7;
const MOSS: u8 = PAINT + 13;
const FAR: u8 = PAINT + 17;
const PINE: u8 = PAINT + 23;
const GRASS: u8 = PAINT + 28;
const METAL: u8 = PAINT + 34;
const LINE: u8 = PAINT + 40;
const HILT: u8 = PAINT + 41;
/// A Pelican, far off, crossing the ring.
const PELICAN: &[&str] = &["......####......", "...##########...", "..############..", ".##############.", "################", "...###....###...", "....##....##...."];
/// Water, drawn on every frame.
const WATER: u8 = 0;

// The right half of the sword, measured from a picture of the third game that was turned upright: 0 is
// its middle and the points of its blades, 905 the lowest end. The spread of the lobes is from the art of 2026.
const LOW: f64 = 905.;
const BLADE: Shape = &[
    (35., 0.), (43., 110.), (52., 230.), (64., 370.), (76., 490.), (92., 580.), (116., 650.), (146., 712.), (172., 772.), (196., 862.), (150., 884.), (98., 905.),
    (108., 860.), (112., 822.), (102., 782.), (82., 750.), (54., 728.), (14., 742.), (28., 706.), (36., 650.), (37., 560.), (33., 420.), (32., 250.), (33., 110.),
];
/// The hilt: a bar that bows, a head of bright metal at each end and a beak in the middle that points up.
const BAR: [(u8, Shape); 9] = [
    (HILT + 3, &[(-1., 838.), (40., 836.), (72., 826.), (84., 836.), (84., 868.), (60., 878.), (-1., 884.)]),
    (HILT + 2, &[(-1., 838.), (40., 836.), (72., 826.), (76., 838.), (40., 850.), (-1., 852.)]),
    (HILT + 4, &[(30., 850.), (36., 850.), (36., 884.), (30., 884.)]),
    (HILT + 4, &[(52., 846.), (58., 844.), (58., 880.), (52., 881.)]),
    (HILT + 2, &[(70., 800.), (90., 792.), (106., 804.), (110., 836.), (104., 866.), (86., 876.), (70., 866.)]),
    (HILT + 1, &[(72., 802.), (90., 792.), (102., 802.), (104., 830.), (74., 832.)]),
    (HILT, &[(76., 804.), (88., 798.), (92., 822.), (78., 824.)]),
    (HILT + 3, &[(-1., 778.), (9., 796.), (24., 834.), (16., 872.), (-1., 886.)]),
    (HILT + 1, &[(-1., 778.), (9., 796.), (18., 818.), (-1., 832.)]),
];

/// The pedestal, its right half: 0 is its middle and its top, 100 its foot.
const STAND: [(u8, Shape); 17] = [
    // The slab it stands on.
    (METAL + 3, &[(-1., 74.), (108., 74.), (128., 88.), (128., 106.), (-1., 106.)]),
    (METAL + 1, &[(-1., 74.), (108., 74.), (128., 88.), (122., 88.), (105., 79.), (-1., 79.)]),
    (METAL + 4, &[(-1., 96.), (128., 96.), (128., 106.), (-1., 106.)]),
    // A foot that leans out to the side.
    (METAL + 2, &[(40., 26.), (58., 20.), (70., 30.), (76., 54.), (100., 76.), (40., 76.)]),
    (METAL + 1, &[(58., 20.), (70., 30.), (76., 54.), (100., 76.), (94., 76.), (71., 56.), (65., 32.), (55., 24.)]),
    (METAL + 4, &[(52., 40.), (60., 40.), (64., 60.), (76., 71.), (52., 71.)]),
    // The body between the feet, and what is cut in it.
    (METAL + 3, &[(-1., 14.), (44., 14.), (48., 26.), (48., 76.), (-1., 76.)]),
    (METAL + 2, &[(-1., 14.), (32., 14.), (32., 76.), (-1., 76.)]),
    (METAL + 5, &[(-1., 24.), (24., 24.), (28., 30.), (18., 46.), (-1., 46.)]),
    (LINE, &[(-1., 27.), (20., 27.), (25., 31.), (23., 36.), (17., 32.), (-1., 32.)]),
    (METAL + 2, &[(-1., 38.), (8., 38.), (4., 44.), (-1., 44.)]),
    (METAL + 4, &[(8., 52.), (14., 52.), (14., 76.), (8., 76.)]),
    (METAL + 4, &[(24., 46.), (28., 40.), (28., 76.), (24., 76.)]),
    // Its table.
    (METAL + 1, &[(-1., 0.), (56., 0.), (70., 9.), (64., 18.), (-1., 18.)]),
    (METAL, &[(-1., 0.), (56., 0.), (70., 9.), (64., 9.), (54., 5.), (-1., 5.)]),
    (METAL + 4, &[(-1., 14.), (66., 14.), (64., 18.), (-1., 18.)]),
    (LINE, &[(28., 84.), (92., 84.), (98., 89.), (28., 89.)]),
];

/// The shapes that a row of pixels can touch, or the many looks at them take too long.
fn row(parts: &[(u8, Shape)], y: f64, size: f64) -> Vec<(u8, Shape)> {
    parts.iter().filter(|part| part.1.iter().any(|p| p.1 >= y) && part.1.iter().any(|p| p.1 <= y + size)).copied().collect()
}

fn last(parts: &[(u8, Shape)], x: f64, y: f64) -> u8 {
    parts.iter().rev().find(|part| inside(part.1, x, y)).map_or(0, |part| part.0)
}

fn shade(v: f64, steps: u8, x: i32, y: i32) -> u8 {
    (v * steps as f64 + (dither(x, y) - 0.5) * 0.7).floor().clamp(0., steps as f64 - 1.) as u8
}

fn rgb(pixel: u32) -> Rgb {
    let c = pixel.to_le_bytes();
    [c[0] as f64, c[1] as f64, c[2] as f64]
}

/// A pine whose boughs hang; the light comes from the left.
fn pine(stage: &mut Stage, (x, foot): (f64, f64), tall: f64, seed: f64) {
    let tier = (tall / 12.).max(3.);
    let trunk = round(tall * 0.011);
    for d in 0..round(tall) {
        let (y, k) = (round(foot - tall) + d, d as f64 / tall);
        let wide = tall * (0.008 + 0.2 * k.powf(0.8));
        let start = [seed, seed + 9.].map(|side| hash(side, 1.) + noise(d as f64 / tier * 0.7, side) * 0.8);
        for i in -round(wide * 1.3)..=round(wide * 1.3) {
            let px = round(x) + i;
            let (side, start, out) = if i < 0 { (seed, start[0], -i as f64) } else { (seed + 9., start[1], i as f64) };
            // Each side has boughs of its own, of all lengths, that hang lower the farther out they are.
            let at = (d as f64 - out * 0.42) / tier + start;
            let (n, t) = (at.floor(), at.fract());
            let long = wide * (0.62 + 0.62 * hash(n, side)) * (0.35 + 0.65 * t.sqrt()) - hash((px / 2) as f64, d as f64 + side) * tier * 0.3;
            if out > long.max(0.3) || k > 0.93 {
                if i.abs() <= trunk && k > 0.1 {
                    stage.set(px, y, PINE + 4);
                }
                continue;
            }
            let needles = hash((px + d / 2) as f64, (d / 2) as f64 + seed) * 0.3;
            let v = 0.3 + t * 0.5 + i as f64 / wide * 0.17 + needles - 0.12 * out / wide;
            stage.set(px, y, PINE + shade(v, 5, px, y));
        }
    }
}

/// A cloud with a flat foot, out of round heaps: its pixels from its middle, each with a colour from `CLOUD` on.
fn heap(seed: f64, long: f64) -> Vec<(i32, i32, u8)> {
    let puffs: Vec<_> = (0..14).map(|i| {
        let n = i as f64;
        let x = (hash(n, seed) * 2. - 1.) * 0.84;
        let r = long * (0.1 + 0.2 * (1. - x * x) * (0.5 + 0.5 * hash(n, seed + 1.)));
        (x * long, -r * (0.35 + 0.9 * hash(n, seed + 2.) * (1. - x * x)), r)
    }).collect();
    let mut cells = vec![];
    for y in -round(long * 0.6)..=round(long * 0.07) {
        for x in -round(long * 1.2)..=round(long * 1.2) {
            let (px, py) = (x as f64, y as f64);
            let rough = (noise(px / 4. + seed, py / 3.) - 0.5) * long * 0.05;
            // The heap that is nearest to us here, and how high on it we are.
            let near = puffs.iter().map(|(a, b, r)| ((px - a).hypot((py - b) * 1.15) + rough - r, (py - b) / r + (px - a) / r * 0.5))
                .fold((9e9, 0.), |a, b| if b.0 < a.0 { b } else { a });
            if near.0 < 0. && py < long * 0.05 + rough {
                let v = 0.62 - near.1 * 0.2 - (py / long + 0.16) * 1.3;
                cells.push((x, y, CLOUD + 4 - shade(1. - v, 5, x, y)));
            }
        }
    }
    cells
}

/// What lies in the sky and is not of the sky: the ring, and a planet.
struct Far {
    at: usize,
    colour: Rgb,
    /// How much of it can be seen, and how high up the ring it is; the planet is over it.
    thick: f64,
    up: f64,
}

/// A pixel of the sword, from its middle and its lowest row.
struct Bit {
    x: i32,
    y: i32,
    /// A colour of the hilt, or 0 where it is plasma.
    cell: u8,
    /// Whether nothing is beside it.
    rim: bool,
    /// How far across its blade.
    across: f64,
}

pub struct Energy {
    stage: Stage,
    clouds: Vec<Vec<(i32, i32, u8)>>,
    far: Vec<Far>,
    /// Where there is water: the pixel, and how far it is from the farther shore.
    water: Vec<(i32, i32, i32)>,
    /// The waterfall: a pixel, and how far across and down.
    fall: Vec<(usize, f64, f64)>,
    pool: (f64, f64),
    sword: Vec<Bit>,
    /// The air close to the blades, with how much of their blue is in it.
    aura: Vec<(i32, i32, f64)>,
    /// Ground that the blades light: the pixel, and how much.
    lit: Vec<(usize, f64)>,
    reeds: Vec<(f64, f64, f64, u8)>,
    foot: (i32, i32),
    tall: f64,
    floor: f64,
}

impl Energy {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        // What is in the middle keeps its shape on a narrow or a very wide screen.
        let unit = wide.min(floor * 1.72);
        let mid = |x: f64| wide * 0.5 + x * unit;
        let size = floor.min(unit * 1.15);
        let (tall, level, stand) = (size * 0.53, floor * 0.6, floor * 0.93);
        let reach = wide / unit * 0.5;
        let mut stage = Stage::new(w, h, round(level), &KEYS, &PAINTS);

        // The ring goes up from the horizon, over the sword and out of sight. How it narrows is measured
        // from the first game: half as wide halfway up, a quarter at the top.
        let mut far = vec![];
        for y in 0..round(level) {
            let t = 1. - y as f64 / level;
            let half = 0.0236 * unit / (t + 0.35);
            let x = mid(-0.25 + 0.3 * t.powf(1.9));
            // It leans, so a row cuts it on a slant.
            let half = half * (1. + (0.57 * t.powf(0.9) * unit / level).powi(2)).sqrt();
            for px in round(x - half)..=round(x + half) {
                let u = (px as f64 - x) / half;
                if px < 0 || px >= w || u.abs() > 1. {
                    continue;
                }
                let land = fractal(u * 1.1 + 5.3, t * 6.5 + 3.) + (dither(px, y) - 0.5) * 0.03;
                let cloud = fractal(u * 1.4 + t * 5. + 40., t * 13. + 7.) + (dither(px, y) - 0.5) * 0.06;
                let edge = (1. - u.abs()) * half;
                let colour = if edge < 1. {
                    0xe8f0f8
                } else if edge < 2. && half > 7. {
                    0x5c7494
                } else if cloud > 0.65 {
                    0xffffff
                } else if cloud > 0.6 {
                    0xd4e4f0
                } else if land > 0.64 {
                    0xc8b48c
                } else if land > 0.57 {
                    0x88a870
                } else if land > 0.51 {
                    0x5c9068
                } else if land > 0.485 {
                    0x68b4cc
                } else {
                    0x1e5c9c
                };
                let fade = smooth(-0.1, 0.16, t) * (1. - smooth(0.7, 1., t) * 0.75);
                far.push(Far { at: (y * w + px) as usize, colour: hex(colour), thick: fade, up: t + u * 0.09 });
            }
        }
        // The planet, with bands of cloud that lean.
        let r = (0.17 * floor).min(0.15 * unit);
        let (cx, cy) = (mid(0.33), floor * 0.19);
        for y in round(cy - r)..=round(cy + r) {
            for x in round(cx - r)..=round(cx + r) {
                let (u, v) = ((x as f64 - cx) / r, (y as f64 - cy) / r);
                let d = u.hypot(v);
                if d > 1. || x < 0 || x >= w || y < 0 {
                    continue;
                }
                let (along, over) = (u * 0.85 + v * 0.5, v * 0.85 - u * 0.5);
                let band = noise(over * 5.5 + (fractal(along * 2., over * 3.) - 0.5) * 2.2, 3.) + (dither(x, y) - 0.5) * 0.14;
                let colour = if d > 1. - 1.4 / r { 0xffe8e4 } else if band > 0.66 { 0xf0c8dc } else if band > 0.46 { 0xc89ccc } else if band > 0.28 { 0xa07cbc }
                    else { 0x7c68b0 };
                // Its night side is lost in the sky.
                let day = ((0.62 - (u * 0.75 + v * 0.55)) * 1.5 + (dither(x, y) - 0.5) * 0.2).clamp(0., 1.);
                far.push(Far { at: (y * w + x) as usize, colour: hex(colour), thick: (day * 6.).round() / 6. * 0.8, up: 9. });
            }
        }

        // Mountains across the lake, with sharp crests: a light side and one in shade for each ridge.
        for x in 0..w {
            let px = x as f64 / unit;
            let sharp = |q: f64, seed: f64| 1. - (noise(q, seed) * 2. - 1.).abs();
            let high = |px: f64| 0.03 + 0.11 * noise(px * 5. + 1.7, 2.) + 0.1 * sharp(px * 9., 4.) + 0.03 * sharp(px * 27., 6.);
            let top = level - high(px) * floor;
            for y in round(top)..round(level) + 1 {
                let k = (y as f64 - top) / (level - top).max(1.);
                // Ridges run down on a slant, and part on the way.
                let q = px + (k - 0.2) * 0.02 * (noise(px * 14., 7.) - 0.5) * 4.;
                let slope = high(q + 0.004) - high(q - 0.004) + (sharp(q * 40. + k * 3., 8.) - 0.6) * 0.006;
                let snow = high(px) - 0.13 - k * 0.1 + (noise(px * 50., k * 5.) - 0.5) * 0.05;
                let cell = if k > 0.55 + dither(x, y) * 0.45 { 3 } else if slope < 0. { 2 } else if snow > 0. { 0 } else { 1 };
                stage.set(x, y, PEAK + cell);
            }
        }
        // Water, and the woods on its farther shore.
        stage.land(|_| level, WATER);
        for x in 0..w {
            let px = x as f64 / unit;
            let top = level - floor * (0.02 + 0.05 * noise(px * 9., 12.) * smooth(0.02, 0.3, (px - wide / unit * 0.5).abs()) + 0.022 * hash((x / 2) as f64, 13.));
            for y in round(top)..=round(level + floor * 0.004) {
                let v = (y as f64 - top) / (level - top) * 0.6 + noise(x as f64 / 3., y as f64 / 2.) * 0.5;
                stage.set(x, y, WOOD + shade(v, 3, x, y));
            }
        }

        // Cliffs on both sides, the ones behind first.
        let at_fall = 0.285;
        let cliffs = [
            // Side, where it begins, how far to its full height, its foot, its height, its seed.
            (-1., 0.17, 0.2, 0.635, 0.26, 21.), (1., 0.13, 0.2, 0.64, 0.24, 33.), (-1., 0.27, 0.17, 0.73, 0.49, 4.), (1., 0.21, 0.16, 0.72, 0.4, 9.),
        ];
        let mut fall = vec![];
        let mut pool = (0., 0.);
        for (n, (side, gap, run, foot, high, seed)) in cliffs.into_iter().enumerate() {
            let near = n > 1;
            let top = |px: f64| {
                let away = px * side - gap;
                // It climbs in steps.
                let climb = smooth(0., run, away + (noise(px * 40., seed) - 0.5) * 0.03);
                let step = (climb * 4.).floor() / 4.;
                let rise = mix(climb, step, 0.45) * (0.82 + 0.3 * noise(px * 11., seed + 1.)) + 0.05 * (noise(px * 60., seed) - 0.3);
                (foot - (rise * high).max(0.)) * floor
            };
            for x in 0..w {
                let px = (x as f64 - wide * 0.5) / unit;
                if px * side < gap {
                    continue;
                }
                let edge = top(px);
                let base = floor * (foot + 0.03 * smooth(gap, gap + 0.3, px * side) + 0.01 * noise(px * 30., seed));
                let cap = floor * (0.012 + 0.035 * noise(px * 50., seed + 6.) * noise(px * 13., seed + 7.) * 2.);
                for y in round(edge)..=round(base) {
                    let (fx, fy) = (px * floor * 1.72, y as f64 * 294. / floor);
                    let fx = fx * 294. / floor;
                    let down = y as f64 - edge;
                    // Buttresses, wider below, lit from the left; ledges across them, and cracks.
                    let lean = fx + side * fy * 0.16;
                    let wall = |q: f64| noise(q / 17., fy / 70. + seed) + 0.5 * noise(q / 6.5, fy / 26. + seed) + 0.25 * noise(q / 2.8, fy / 9.);
                    let slope = wall(lean + 1.6) - wall(lean - 1.6);
                    let ledge = noise(fx / 22. + seed, fy / 5. + fx * 0.012);
                    let crack = (noise(lean / 7., fy / 22. + seed * 2.) - 0.5).abs() < 0.035;
                    let v = 0.4 - slope * 1.15 - (ledge - 0.5) * 0.3 + (y as f64 - edge) / (base - edge) * 0.12 + if crack { 0.28 } else { 0. };
                    let grown = noise(fx / 15. + 3., fy / 7. + seed) + if ledge > 0.6 { 0.1 } else { 0. };
                    let cell = if down < cap || grown > 0.77 {
                        let light = 0.32 + (hash((x / 2) as f64, (y / 2) as f64) - 0.5) * 0.5
                            + if down < cap { down / cap * 0.45 - 0.1 } else { 0.3 };
                        MOSS + shade(light, 4, x, y)
                    } else {
                        ROCK + shade(v, 6, x, y)
                    };
                    // What is behind is paler.
                    stage.set(x, y, match cell {
                        _ if near => cell,
                        MOSS..FAR => FAR + 4 + (cell - MOSS) / 2,
                        _ => FAR + (cell - ROCK) * 2 / 3,
                    });
                }
            }
            if n == 3 {
                // The waterfall has cut itself a way.
                let (from, to) = (top(at_fall) + floor * 0.015, floor * (foot + 0.012));
                pool = (mid(at_fall), to);
                for y in round(from)..=round(to) {
                    let k = (y as f64 - from) / (to - from);
                    let half = size * (0.009 + 0.012 * k + 0.004 * noise(k * 9., 3.));
                    let x = mid(at_fall) + (noise(k * 3., 8.) - 0.5) * size * 0.02;
                    for px in round(x - half) - 1..=round(x + half) + 1 {
                        let u = (px as f64 - x) / half;
                        if px < 0 || px >= w {
                            continue;
                        }
                        if u.abs() > 1. {
                            stage.set(px, y, ROCK + 4);
                        } else {
                            fall.push(((y * w + px) as usize, u, k));
                        }
                    }
                }
            }
            // Pines on top and at the foot.
            for i in 0..round((reach - gap) / 0.02).max(0) {
                let i = i as f64;
                let px = side * (gap + 0.03 + (i + hash(i, seed)) * 0.02);
                let high = size * (if near { 0.07 } else { 0.045 } + 0.06 * hash(i, seed + 1.)) * if near { 1. } else { 0.7 };
                if hash(i, seed + 2.) < 0.62 && ((px - at_fall).abs() > 0.035 || !near) {
                    pine(&mut stage, (mid(px), top(px) + 2.), high, i + seed);
                }
                if near && hash(i, seed + 3.) < 0.8 && (px - at_fall).abs() > 0.03 {
                    pine(&mut stage, (mid(px), floor * (foot + 0.035)), high * 1.1, i + seed + 50.);
                }
            }
        }

        // The hill in front: a shore of grass that rises to the pedestal.
        let crest = |x: f64| {
            let px = (x - wide * 0.5) / unit;
            floor * (0.815 + 0.055 * smooth(0.06, 0.34, px.abs()) - 0.05 * smooth(0.36, 0.75, px.abs())) + (noise(px * 22., 60.) - 0.5) * floor * 0.012
        };
        for x in 0..w {
            for y in round(crest(x as f64))..h {
                let (px, py) = (x as f64, y as f64);
                let near = (py - floor * 0.81) / (h as f64 - floor * 0.81);
                let wave = fractal(px / (14. + near * 30.), py / (4. + near * 9.) + 2.);
                let v = 0.42 + (wave - 0.5) * 0.9 + near * 0.18 + ((px - wide * 0.5) / unit).abs() * 0.22;
                stage.set(x, y, GRASS + shade(v, 6, x, y));
            }
        }
        // Tall pines at the sides, the farther ones first; the sword has its room.
        for i in 0..round(reach / 0.045) {
            let i = i as f64;
            for (side, s) in [(-1., 100.), (1., 200.)] {
                let px = 0.3 + (i + hash(i, s) * 0.7) * 0.045;
                let high = size * (0.16 + 0.1 * hash(i, s + 1.));
                if hash(i, s + 2.) < 0.75 {
                    pine(&mut stage, (mid(side * px), crest(mid(side * px)) + floor * 0.02), high, i + s);
                }
            }
        }
        for (x, foot, high) in [
            (-0.375, 0.93, 0.44), (0.4, 0.95, 0.5), (-0.455, 0.99, 0.74), (0.485, 1.0, 0.82),
            (-0.6, 0.97, 0.6), (0.62, 0.96, 0.62), (-0.74, 1., 0.78), (0.77, 1., 0.7),
        ] {
            pine(&mut stage, (mid(x), foot * floor), high * size, x * 50. + 60.);
        }
        // Tufts of grass, the farthest first.
        let many = round(wide * floor / 38.);
        for i in 0..many {
            let n = i as f64;
            let near = n / many as f64;
            let x = hash(n, 64.) * wide;
            let y = mix(floor * 0.82, h as f64 + 4., near.powf(0.8));
            if y < crest(x) + 1. {
                continue;
            }
            let high = round(1.5 + (1.5 + near * 5.) * hash(n, 65.));
            let light = 0.05 + hash(n, 66.) * 0.55 + (fractal(x / 40., y / 14.) - 0.5) * 0.7;
            let lean = hash(n, 67.) - 0.5;
            for j in 0..high {
                let k = j as f64 / high as f64;
                let (px, py) = (round(x + lean * k * k * high as f64), round(y) - j);
                stage.set(px, py, GRASS + shade(light + (1. - k) * 0.4, 6, px, py));
            }
        }

        // The pedestal.
        let step = 100. / (size * 0.125);
        let half = round(130. / step);
        let top = stand - 100. / step;
        for y in 0..=round(104. / step) {
            let parts = row(&STAND, y as f64 * step, step);
            for x in -half..=half {
                let (px, py) = (if x < 0 { -x } else { x } as f64 - 0.5, y as f64);
                let cell = most(px * step, py * step, step, |a, b| last(&parts, a.abs(), b));
                if cell != 0 {
                    // The side away from the light is a step darker.
                    let dark = x > 0 && (METAL..METAL + 4).contains(&cell);
                    stage.set(w / 2 + x, round(top) + y, cell + dark as u8);
                }
            }
        }
        // Grass grows up against it.
        for x in -half - 3..=half + 3 {
            let high = round(size * (0.006 + 0.022 * hash(x as f64, 90.)));
            for j in 0..high {
                stage.set(w / 2 + x, round(stand + size * 0.008) - j, GRASS + 1 + shade(0.7 - j as f64 / high as f64 * 0.6, 5, x, j));
            }
        }

        // The sword, which stands in the air over it.
        let foot = (w / 2, round(top - size * 0.03));
        let step = LOW / tall;
        let half = round(200. / step) + 1;
        let look = |bar: &[(u8, Shape)], x: i32, y: i32| {
            let (px, py) = (if x < 0 { -x } else { x } as f64 - 0.5, y as f64);
            most(px * step, py * step, step, |a, b| match last(bar, a.abs(), b) {
                0 if inside(BLADE, a, b) => 1,
                cell => cell,
            })
        };
        let rows = round(tall);
        let wide_box = 2 * half + 1;
        let seen: Vec<u8> = (0..rows).flat_map(|y| {
            let bar = row(&BAR, y as f64 * step, step);
            (-half..=half).map(move |x| look(&bar, x, y))
        }).collect();
        let cell = |x: i32, y: i32| if x.abs() > half || !(0..rows).contains(&y) { 0 } else { seen[(y * wide_box + x + half) as usize] };
        let mut sword = vec![];
        for y in 0..rows {
            for x in -half..=half {
                let c = cell(x, y);
                if c == 0 {
                    continue;
                }
                let rim = [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|(i, j)| cell(x + i, y + j) == 0);
                let (mut from, mut to) = (0, 0);
                while c == 1 && cell(x - from, y) == 1 {
                    from += 1;
                }
                while c == 1 && cell(x + to, y) == 1 {
                    to += 1;
                }
                let across = (from - to) as f64 / (from + to).max(1) as f64;
                sword.push(Bit { x, y: y - rows, cell: if c == 1 { 0 } else { c }, rim, across });
            }
        }
        // The nearest pixel of plasma says how much light the air has.
        let mut aura = vec![];
        let far_out = round(size * 0.028).max(3);
        for y in -far_out..rows + far_out {
            for x in -half - far_out..=half + far_out {
                if cell(x, y) != 0 {
                    continue;
                }
                let mut near = 99.;
                for j in -far_out..=far_out {
                    for i in -far_out..=far_out {
                        if cell(x + i, y + j) == 1 {
                            near = f64::min(near, (i as f64).hypot(j as f64));
                        }
                    }
                }
                let v = 1. - (near - 1.) / far_out as f64;
                let v = (v * 4. + dither(x, y + 64) - 0.3).floor() / 4.;
                if v > 0. {
                    aura.push((x, y - rows, v.min(1.)));
                }
            }
        }

        let mut water = vec![];
        for y in round(level)..h {
            for x in 0..w {
                if stage.back[(y * w + x) as usize] == WATER {
                    water.push((x, y, y - round(level)));
                }
            }
        }
        let mut lit = vec![];
        for y in round(level)..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                let away = ((x - foot.0) as f64 / size / 0.52).hypot((y as f64 - stand) / size / 0.17);
                let v = ((1. - away) * 6. + dither(x, y)).floor() / 6.;
                if stage.back[i] >= GRASS && v > 0. {
                    lit.push((i, if stage.back[i] < METAL { v } else { v * 0.5 }));
                }
            }
        }
        let reeds = (0..w).map(|i| i as f64).map(|i| {
            let x = hash(i, 80.) * wide;
            // Lower where the pedestal is.
            let y = h as f64 - hash(i, 81.) * LIFT as f64 * 0.8;
            (x, y, (5. + hash(i, 82.) * 9.) * (0.5 + 0.5 * floor / 294.), GRASS + 1 + (hash(i, 83.) * 5.) as u8)
        }).collect();
        let clouds = (0..6).map(|n| n as f64).map(|n| heap(n * 7. + 5., unit * (0.045 + 0.05 * hash(n, 31.)))).collect();
        Energy { stage, clouds, far, water, fall, pool, sword, aura, lit, reeds, foot, tall, floor }
    }
}

impl Scene for Energy {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        let (now, night, lamps, horizon) = (self.stage.now, self.stage.night, self.stage.lamps, self.stage.horizon);
        let (floor, tall) = (self.floor, self.tall);
        let w = self.stage.canvas.width;
        let wide = w as f64;
        {
            let Stage { canvas, back, lut, .. } = &mut self.stage;
            // The sun rises on the right, stands over the picture at noon, and sets on the left of the ring.
            let part = (h - 6.2) / 14.;
            if (0. ..=1.).contains(&part) {
                let up = (part * PI).sin();
                canvas.disc(back, Disc {
                    x: round(wide * mix(0.92, 0.08, part)), y: round(horizon as f64 * (1. - up * 1.5)), r: round(floor * 0.032),
                    colour: pack(mix3([255., 224., 160.], [255., 252., 236.], up)), reach: round(floor * 0.32),
                    halo: mix3([230., 110., 40.], [150., 120., 80.], up), power: 0.7, rings: None, crescent: false,
                });
            }
            // By day the air is before the ring. At night its foot is in the shade of the world, and the rest still in the sun.
            let hue = rgb(lut[CLOUD as usize + 4]);
            let shadow = mix(-0.3, 0.3, night);
            for Far { at, colour, thick, up } in &self.far {
                if !is_sky(back, *at) {
                    continue;
                }
                let sky = rgb(lut[back[*at] as usize]);
                let sun = smooth(shadow - 0.05, shadow + 0.05, *up);
                let colour = mix3(mix3(colour.map(|c| c * mix(1., 0.8, night)), hue, 0.26 * (1. - night)), mix3(sky, *colour, 0.3), 1. - sun);
                canvas.pixels[*at] = pack(mix3(sky, colour, thick * mix(0.88, 0.92, night)));
            }
        }
        for (n, cloud) in self.clouds.iter().enumerate() {
            let n = n as f64;
            // Evenly apart, the low ones slower; they go round behind the edges.
            let round_trip = wide * 1.5 + 60.;
            let x = ((n + 0.6 * hash(n, 32.)) / 6. * round_trip + now * (0.5 + 0.3 * hash(n, 33.))) % round_trip - wide * 0.25 - 30.;
            let y = horizon as f64 * (0.86 - 0.5 * hash(n, 34.));
            for (i, j, c) in cloud {
                self.stage.canvas.put_in_sky(&self.stage.back, x + *i as f64, y + *j as f64, self.stage.lut[*c as usize]);
            }
        }
        let Stage { canvas, back, lut, .. } = &mut self.stage;
        if night < 0.1 {
            canvas.birds(back, horizon - round(floor * 0.02), now, lut[WOOD as usize + 2]);
        }

        // The lake has the sky in it, upside down, and what stands behind it.
        for (x, y, d) in &self.water {
            let deep = *d as f64;
            let sway = round((deep * 0.8 - now * 1.3).sin() * (0.5 + deep * 0.05));
            let over = ((horizon - 1 - d * 2).max(0) * w + (x + sway).clamp(0, w - 1)) as usize;
            let glint = noise(*x as f64 / (6. + deep * 0.3) + now * 0.15, deep * 1.7 - now * 0.5);
            let k = if glint > 0.76 { 1.2 } else if glint < 0.22 { 0.72 } else { 0.86 };
            canvas.pixels[(y * w + x) as usize] = pack(rgb(canvas.pixels[over]).map(|c| c * k));
        }
        // Threads of water, that fall faster the lower they are.
        let foam = [CLOUD + 4, CLOUD + 4, CLOUD + 3, CLOUD + 1].map(|c| lut[c as usize]);
        for (i, u, k) in &self.fall {
            let v = noise(u * 2.6 + 20., (k.sqrt() * 13. - now * 2.4) * 1.2) * 0.75 + u.abs() * 0.3;
            canvas.pixels[*i] = foam[(v * 4.) as usize % 4];
        }
        let spray = rgb(lut[CLOUD as usize + 4]).map(|c| c * 0.4);
        for i in 0..5 {
            let i = i as f64;
            let breath = 0.6 + 0.3 * (now * 0.9 + i * 1.9).sin();
            canvas.glow(self.pool.0 + (i - 2.) * tall * 0.03, self.pool.1 - tall * 0.02, round(tall * 0.07), spray, breath);
        }

        // The blades light the ground around them, most of all at night.
        let beat = 0.92 + 0.08 * (now * 1.3).sin();
        let power = mix(0.12, 1., lamps) * beat;
        for (i, v) in &self.lit {
            let c = rgb(canvas.pixels[*i]);
            let v = v * power;
            canvas.pixels[*i] = pack([c[0] * (1. + v * 0.5) + v * 6., c[1] * (1. + v * 1.7) + v * 24., c[2] * (1. + v * 1.9) + v * 46.]);
        }
        for (x, foot, high, cell) in &self.reeds {
            let lean = (noise(x / 50. - now * 0.7, 2.) - 0.3) * high * 0.7;
            for j in 0..round(*high) {
                let k = j as f64 / high;
                canvas.put(x + lean * k * k, foot - j as f64, lut[*cell as usize]);
            }
        }

        // It rises and sinks a little, as if it breathed.
        let (cx, cy) = (self.foot.0, self.foot.1 + round((now * 0.7).sin() * tall * 0.011));
        canvas.glow(cx as f64, cy as f64 - tall * 0.42, round(tall * 0.62), [20., 70., 130.], lamps * 0.55 * beat);
        let near = |x: i32, y: i32| {
            let (x, y) = (cx + x, cy + y);
            (x >= 0 && x < w && y >= 0 && y < canvas.height).then(|| (y * w + x) as usize)
        };
        for (x, y, v) in &self.aura {
            if let Some(i) = near(*x, *y) {
                canvas.pixels[i] = pack(mix3(rgb(canvas.pixels[i]), [24., 96., 232.], v * 0.62));
            }
        }
        const PLASMA: [Rgb; 5] = [[252., 255., 255.], [196., 242., 255.], [120., 212., 255.], [76., 160., 252.], [84., 112., 232.]];
        let plasma = PLASMA.map(pack);
        for Bit { x, y, cell, rim, across } in &self.sword {
            let Some(i) = near(*x, *y) else { continue };
            if *cell != 0 {
                canvas.pixels[i] = lut[*cell as usize];
                continue;
            }
            // Veins of light climb the blades, and are thickest in their middle.
            let up = *y as f64 * 147. / tall;
            let side = x.signum() as f64 * 30.;
            let flow = noise(across * 1.7 + side + up / 34., up / 11. + now * 1.1);
            let sway = (noise(up / 9. + now * 1.1, side) - 0.5) * 1.1;
            let vein = ((flow - 0.5).abs() * 13. + across.abs() * 1.2).min((across - sway).abs() * 8.);
            let v = if *rim { 1. + (flow > 0.62) as u8 as f64 } else { vein + (dither(*x, *y) - 0.5) * 0.5 };
            canvas.pixels[i] = plasma[v.clamp(0., 4.) as usize];
        }

        // Now and then a thread of light creeps up between the blades, comes softly and goes softly.
        let t = (now / 7.).fract();
        let there = smooth(0.08, 0.2, t) * (1. - smooth(0.6, 0.75, t));
        if there > 0. {
            let y = -tall * mix(0.32, 0.8, t);
            let half = round(tall * 0.036);
            for x in -half..=half {
                let bend = (noise(x as f64 / 5. + now * 1.5, 5.) - 0.5) * tall * 0.05 * (1. - (x as f64 / half as f64).powi(2));
                if let Some(i) = near(x, round(y + bend)) {
                    canvas.pixels[i] = pack(mix3(rgb(canvas.pixels[i]), PLASMA[1], there * 0.85));
                }
            }
        }

        // A Pelican comes in over the lake, the way they did on the first day.
        let t = now % 38.;
        if t < 12. {
            let s = (floor / 220.).clamp(1.2, 2.);
            let x = -28. + t / 12. * (wide + 56.);
            let y = horizon as f64 * 0.36 + (t * 0.7).sin() * 3.;
            let hull = lut[METAL as usize + 2];
            for (j, row) in PELICAN.iter().enumerate() {
                for (i, c) in row.bytes().enumerate() {
                    if c != b'#' {
                        continue;
                    }
                    for a in 0..round(s) {
                        for b in 0..round(s) {
                            canvas.put_in_sky(back, x + i as f64 * s + a as f64, y + j as f64 * s + b as f64, hull);
                        }
                    }
                }
            }
        }
    }
}
