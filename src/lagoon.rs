//! A lagoon in the South Seas: palms on a small island, a hut above the water, and the peak of Bora Bora behind.

use crate::art::*;
use crate::stage::*;
use std::f64::consts::PI;

const NIGHT: Key = Key {
    hour: 0., sky: [0x050a20, 0x081230, 0x0c1c44, 0x142c5a, 0x204470], far: 0x1c3c62, near: 0x050c1a,
    cloud: [0x101c3c, 0x2c4670], light: [0.2, 0.29, 0.46],
};
const NOON: Key = Key {
    hour: 10., sky: [0x1a6cc8, 0x2c84d8, 0x4aa2e6, 0x7cc4f0, 0xb8e4f8], far: 0x8cc4e4, near: 0x0c4a50,
    cloud: [0x9cc0dc, 0xffffff], light: [1., 1., 1.],
};
const KEYS: [Key; 10] = [
    NIGHT,
    Key { hour: 5., ..NIGHT },
    Key {
        hour: 6.9, sky: [0x3c5a9c, 0x7484bc, 0xc49cbc, 0xf4b8a8, 0xffe0b0], far: 0xe0aeb0, near: 0x1c3850,
        cloud: [0xa888ac, 0xffdcc4], light: [0.86, 0.74, 0.74],
    },
    Key { hour: 9., ..NOON },
    Key { hour: 15.5, ..NOON },
    Key {
        hour: 18.2, sky: [0x3a5ca4, 0x7a80b4, 0xe09c90, 0xffb864, 0xffe08c], far: 0xf0a878, near: 0x20304c,
        cloud: [0xb07890, 0xffdca0], light: [1., 0.78, 0.6],
    },
    Key {
        hour: 19.8, sky: [0x1a1c4c, 0x40306c, 0x903c78, 0xe45c64, 0xffa058], far: 0x9c4c74, near: 0x101834,
        cloud: [0x4c2c60, 0xf07c70], light: [0.56, 0.44, 0.6],
    },
    Key {
        hour: 20.8, sky: [0x0a1030, 0x141c48, 0x2c2c60, 0x583c70, 0x8c5070], far: 0x44406c, near: 0x080e20,
        cloud: [0x201f46, 0x5c4470], light: [0.3, 0.32, 0.5],
    },
    Key { hour: 22., ..NIGHT },
    Key { hour: 24., ..NIGHT },
];

/// Each run goes from dark to light, but for the water, which goes from shallow to deep.
const PAINTS: [Paint; 57] = [
    Paint::Lit(0xd8f6e0, 0.), Paint::Lit(0xb4f0dc, 0.), Paint::Lit(0x8ce8d8, 0.), Paint::Lit(0x64ded4, 0.), Paint::Lit(0x40d0d0, 0.), Paint::Lit(0x28c0cc, 0.),
    Paint::Lit(0x1cacc4, 0.), Paint::Lit(0x1898bc, 0.), Paint::Lit(0x1684b0, 0.), Paint::Lit(0x1470a4, 0.), Paint::Lit(0x125c94, 0.), Paint::Lit(0x104a84, 0.),
    // The peak: green, then bare rock.
    Paint::Lit(0x0c3438, 0.24), Paint::Lit(0x1a503c, 0.24), Paint::Lit(0x30703e, 0.24), Paint::Lit(0x549444, 0.24), Paint::Lit(0x84b450, 0.24),
    Paint::Lit(0x203038, 0.24), Paint::Lit(0x3c4c50, 0.24), Paint::Lit(0x68746c, 0.24), Paint::Lit(0x9ca090, 0.24),
    // The hills before it.
    Paint::Lit(0x103c34, 0.16), Paint::Lit(0x1c5438, 0.16), Paint::Lit(0x2c703c, 0.16), Paint::Lit(0x48903e, 0.16), Paint::Lit(0x70ac48, 0.16),
    // Sand.
    Paint::Lit(0xb89870, 0.), Paint::Lit(0xdcc498, 0.), Paint::Lit(0xf0dfb8, 0.), Paint::Lit(0xfcf2d8, 0.), Paint::Lit(0xfffcf0, 0.),
    // Leaves.
    Paint::Lit(0x0c3020, 0.), Paint::Lit(0x17502a, 0.), Paint::Lit(0x2c7a30, 0.), Paint::Lit(0x58a436, 0.), Paint::Lit(0x9ccc4c, 0.),
    // Trunks.
    Paint::Lit(0x4a3830, 0.), Paint::Lit(0x7c6450, 0.), Paint::Lit(0xb09878, 0.),
    // Thatch.
    Paint::Lit(0x4c3a30, 0.), Paint::Lit(0x745a40, 0.), Paint::Lit(0x9c7c54, 0.), Paint::Lit(0xc4a270, 0.), Paint::Lit(0xe4c890, 0.),
    // Wood.
    Paint::Lit(0x2c1c1c, 0.), Paint::Lit(0x5c3422, 0.), Paint::Lit(0x94562e, 0.), Paint::Lit(0xc88448, 0.), Paint::Lit(0xecb878, 0.),
    // A window, and a lantern.
    Paint::Lamp(0x3c6470, 0xffc05c), Paint::Lamp(0xf0e4c8, 0xffe8a0),
    // The canoe: hull, its shade, its rim, and the float.
    Paint::Lit(0xe09430, 0.), Paint::Lit(0x9c5420, 0.), Paint::Lit(0xffd890, 0.), Paint::Lit(0xf8f4e8, 0.),
    // Foam.
    Paint::Lit(0xffffff, 0.), Paint::Lit(0x5a4a34, 0.),
];
const WATER: u8 = PAINT;
const DEEP: usize = 12;
const PEAK: u8 = WATER + DEEP as u8;
const ROCK: u8 = PEAK + 5;
const HILLS: u8 = ROCK + 4;
const SAND: u8 = HILLS + 5;
const LEAF: u8 = SAND + 5;
const TRUNK: u8 = LEAF + 5;
const THATCH: u8 = TRUNK + 3;
const WOOD: u8 = THATCH + 5;
const PANE: u8 = WOOD + 5;
const LANTERN: u8 = PANE + 1;
const CANOE: u8 = LANTERN + 1;
const FOAM: u8 = CANOE + 4;
const NUT: u8 = FOAM + 1;

/// How far away the water is, in so many steps: the farther, the more of the sky lies on it.
const AWAY: usize = 7;
/// How far the ripples go to and fro, at most.
const SWING: i32 = 14;

/// The outline of Otemanu from the lagoon: how far from its top, and how high, both in heights of the peak.
const OTEMANU: [(f64, f64); 38] = [
    (-3.1, 0.), (-2.6, 0.05), (-2.2, 0.14), (-1.74, 0.24), (-1.42, 0.28), (-1.2, 0.29), (-1.1, 0.425), (-0.98, 0.44), (-0.81, 0.45),
    (-0.75, 0.51), (-0.5, 0.61), (-0.48, 0.67), (-0.4, 0.74), (-0.36, 0.755), (-0.33, 0.72), (-0.21, 0.76), (-0.15, 0.82), (-0.08, 0.865),
    (-0.05, 0.84), (-0.04, 0.96), (0., 1.), (0.045, 0.97), (0.087, 0.87), (0.127, 0.77), (0.175, 0.694), (0.325, 0.64), (0.444, 0.55),
    (0.54, 0.45), (0.56, 0.39), (0.66, 0.425), (0.88, 0.39), (1.04, 0.345), (1.1, 0.28), (1.32, 0.22), (1.63, 0.27), (1.99, 0.2), (2.5, 0.06), (2.9, 0.),
];

fn otemanu(x: f64) -> f64 {
    let at = OTEMANU.iter().position(|p| p.0 > x).unwrap_or(0);
    if at == 0 {
        return 0.;
    }
    let (a, b) = (OTEMANU[at - 1], OTEMANU[at]);
    mix(a.1, b.1, (x - a.0) / (b.0 - a.0))
}

/// Where a palm stands and where its crown is, from the middle of the island, how long its leaves are, and its beat.
struct Palm {
    foot: (f64, f64),
    top: (f64, f64),
    leaf: f64,
    beat: f64,
}

struct Cloud {
    x: f64,
    y: f64,
    speed: f64,
    cells: Vec<(i32, i32, u8)>,
}

pub struct Lagoon {
    stage: Stage,
    clouds: Vec<Cloud>,
    /// The Milky Way: which pixels, and how bright.
    dust: Vec<(usize, f64)>,
    /// For each pixel from the horizon down, how deep the water is and how far away; 255 is no water.
    water: Vec<u8>,
    /// Two nets of light on the water, wider than the screen by `SWING` at each side.
    nets: [Vec<u8>; 2],
    /// What stands in the water, upside down: which pixel, which one it shows, how far below, and how clearly.
    mirror: Vec<(usize, usize, i32, f64)>,
    /// The beach where the waves come: x, y, and how far up from the water.
    beach: Vec<(i32, i32, f64)>,
    palms: Vec<Palm>,
    lanterns: Vec<(i32, i32, i32)>,
    canoe: Vec<(i32, i32, u8)>,
    boat: (f64, f64),
    /// Pixels to a pixel of the design, which is 320 high.
    size: f64,
}

/// A cloud with a flat foot and a heap of round heads, `half` wide to each side.
fn heap(half: f64, seed: f64) -> Vec<(i32, i32, u8)> {
    let heads: Vec<(f64, f64, f64)> = (0..54)
        .map(|i| {
            let i = i as f64;
            let x = i / 26.5 - 1.;
            let room = (1. - x * x).powf(0.7) * (0.25 + 0.95 * noise(x * 2.6 + 9., seed * 3.3));
            let r = half * (0.08 + 0.13 * room * (0.5 + hash(i, seed + 2.)));
            (x * half * 0.9, -half * 0.72 * room * (i * 0.618).fract(), r)
        })
        .collect();
    let mut cells = vec![];
    for y in round(-half)..=0 {
        for x in round(-half * 1.2)..=round(half * 1.2) {
            let (px, py) = (x as f64, y as f64);
            let rough = (fractal(px / 5. + seed, py / 4.) - 0.5) * 2.6;
            // Its foot is flat, a little frayed.
            if py > -noise(px / 7., seed) * 3.4 + 0.4 {
                continue;
            }
            let mut best: Option<(f64, f64)> = None;
            for (hx, hy, r) in &heads {
                let (i, j) = ((px - hx + rough) / r, (py - hy + rough) / r);
                let z = 1. - i * i - j * j;
                if z > 0. && best.is_none_or(|b| z.sqrt() * r - hy * 0.5 > b.0) {
                    best = Some((z.sqrt() * r - hy * 0.5, -i * 0.42 - j * 0.72 + z.sqrt() * 0.35));
                }
            }
            if let Some((_, light)) = best {
                let foot = smooth(-half * 0.34, 0., py);
                let v = 2.5 + light * 2.8 - foot * 2.6 + (dither(x, y) - 0.5) * 0.9;
                cells.push((x, y, CLOUD + v.floor().clamp(0., 4.) as u8));
            }
        }
    }
    cells
}

/// Points from `a` to `b`, a pixel apart at most.
fn line(a: (f64, f64), b: (f64, f64)) -> impl Iterator<Item = (f64, f64)> {
    let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().max(1.);
    (0..=n as i32).map(move |i| (mix(a.0, b.0, i as f64 / n), mix(a.1, b.1, i as f64 / n)))
}

impl Lagoon {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        let horizon = round(floor * 0.56);
        let size = (floor / 294.).min(wide / 350.);
        let mut lagoon = Lagoon {
            stage: Stage::new(w, h, horizon, &KEYS, &PAINTS),
            clouds: vec![],
            dust: vec![],
            water: vec![],
            nets: [vec![], vec![]],
            mirror: vec![],
            beach: vec![],
            palms: vec![],
            lanterns: vec![],
            canoe: vec![],
            boat: (0., 0.),
            size,
        };
        lagoon.sky();
        lagoon.mountain();
        let island = (wide * 0.5 - 50. * size, horizon as f64 + 43. * size);
        lagoon.stage.rect(0, horizon, w, h - horizon, WATER);
        lagoon.island(island);
        lagoon.jetty(island);
        lagoon.sea(island);
        lagoon
    }

    fn sky(&mut self) {
        let (w, horizon) = (self.stage.canvas.width, self.stage.horizon);
        let (wide, deep) = (w as f64, horizon as f64);
        // Small ones low above the sea, and great ones over them.
        let size = (deep / 165.).min(wide / 260.).clamp(0.5, 1.2);
        for (i, (x, y, half)) in [
            (0.05, 0.93, 26.), (0.32, 0.95, 20.), (0.68, 0.94, 24.), (0.93, 0.93, 30.), (0.2, 0.76, 62.), (0.75, 0.72, 74.), (0.53, 0.44, 38.), (1.03, 0.36, 46.),
        ].into_iter().enumerate() {
            let speed = 0.25 + half * 0.012;
            self.clouds.push(Cloud { x: x * (wide + 220.), y: y * deep, speed, cells: heap(half * size, i as f64 * 7. + 3.) });
        }
        // The Milky Way stands on the sea and leans over the peak, with a dark rift along it.
        for y in 0..horizon {
            for x in 0..w {
                let (px, py) = (x as f64 / deep, y as f64 / deep);
                let along = 1. - py;
                let off = px - wide / deep * 0.5 - 0.8 + along * 1.35 + (noise(along * 4., 3.) - 0.5) * 0.1;
                let half = 0.27 - along * 0.07;
                let glow = (-(off / half).powi(2)).exp() * (0.45 + fractal(px * 9., py * 9.) * 0.95);
                let rift = (-((off + 0.02 - (noise(along * 7., 8.) - 0.5) * 0.14) / 0.05).powi(2)).exp() * smooth(0.3, 0.6, fractal(px * 14., py * 14.) + 0.12);
                let v = (glow * (1. - rift * 0.75) - 0.2) * smooth(0., 0.25, along);
                let v = (v * 6. + dither(x, y)).floor() / 6.;
                if v > 0. {
                    self.dust.push(((y * w + x) as usize, v));
                }
            }
        }
    }

    fn mountain(&mut self) {
        let (w, horizon) = (self.stage.canvas.width, self.stage.horizon);
        let (wide, deep) = (w as f64, horizon as f64);
        let high = (deep * 0.66).min(wide * 0.42);
        let top = wide * 0.5 + 52. * self.size;
        // Low islands on the reef, far away.
        for x in 0..w {
            let px = x as f64;
            let isle = noise(px / 60., 21.) - 0.34;
            if isle > 0. {
                let tall = 1. + (isle * 9.).min(2.) + hash(px, 22.) * 2.;
                self.stage.rect(x, round(deep - tall), 1, round(tall), HILLS + (hash(px, 23.) * 2.) as u8);
                self.stage.set(x, horizon - 1, SAND + 3);
            }
        }
        for x in 0..w {
            let px = (x as f64 - top) / high;
            let rough = (noise(x as f64 / 3., 4.) - 0.5) * 0.025;
            let peak = (otemanu(px) + rough * smooth(0.05, 0.2, otemanu(px))) * high;
            for d in 0..round(peak) {
                let y = horizon - round(peak) + d;
                let up = (horizon - y) as f64 / high;
                // Ribs come down from the top, wider and wider.
                let fall = 1.12 - up;
                let rib = |x: f64| fractal(x / fall * 3.2 + 40., up * 2.4 + 7.);
                let light = (rib(px) - rib(px - 0.035)) * 10. + (0.5 - fractal(px * 14., up * 22.)) * 2.4;
                // Walls of bare rock: the spire, and the steps on either side of it.
                let edge = (noise(px * 9., 60.) - 0.5) * 0.09;
                let wall = (up > 0.6 + edge && px > -0.55 && px < 0.24 && up < 0.95) || (up > 0.33 + edge && up < 0.41 + edge && px.abs() > 0.4 && px.abs() < 1.05);
                let tint = dither(x, y) - 0.5;
                let bush = fractal(px * 20. + 5., up * 11.) > 0.56;
                let cell = if wall && !bush {
                    let streak = noise(px * high / 2.2, up * high / 13.) * 2.6 + if px < 0.03 { 0.9 } else { -0.2 } + light * 0.3;
                    ROCK + (streak + tint).floor().clamp(0., 3.) as u8
                } else {
                    let side = 0.2 - smooth(0., 0.06, px + light * 0.01) * smooth(0.42, 0.24, px) * smooth(0.42, 0.62, up);
                    PEAK + (1.9 + side + light + if d < 2 { 0.9 } else { 0. } + tint).floor().clamp(0., 4.) as u8
                };
                self.stage.set(x, y, cell);
            }
        }
        // Foothills with woods, one row before the other, down to a pale line of beach.
        for (row, (tall, step, seed)) in [(0.25, 0.34, 3.), (0.15, 0.24, 11.), (0.075, 0.16, 19.)].into_iter().enumerate() {
            for x in 0..w {
                let px = (x as f64 - top) / high;
                let ends = smooth(-2.3, -1.2, px) * smooth(2.5, 1.5, px);
                let ridge = |px: f64| tall * high * (0.45 + fractal(px / step + seed, seed) * 1.0);
                let head = (ridge(px) + noise(x as f64 / 2.5, seed) * 2.5) * ends;
                for d in 0..round(head) {
                    let y = horizon - round(head) + d;
                    let crowns = noise(x as f64 / 2.6 + d as f64 * 0.3, y as f64 / 1.7 + seed) * 2.6;
                    let lean = (ridge(px + 0.05) - ridge(px - 0.05)) / high * 9.;
                    let v = 0.9 + crowns + lean - d as f64 / head * 1.7 + dither(x, y) * 0.8 - row as f64 * 0.2;
                    self.stage.set(x, y, HILLS + v.floor().clamp(0., 4.) as u8);
                }
                if head > 2. && row == 2 && noise(x as f64 / 9., 71.) > 0.42 {
                    self.stage.set(x, horizon - 1, SAND + 2);
                }
            }
        }
    }

    fn island(&mut self, (cx, cy): (f64, f64)) {
        let s = self.size;
        let (half, front, crest) = (112. * s, 21. * s, 13. * s);
        let edge = |x: f64| (1. - ((x - cx) / half).powi(2)).max(0.);
        for x in round(cx - half)..=round(cx + half) {
            let px = x as f64;
            let bay = (noise(px / (26. * s), 5.) - 0.5) * 7. * s * edge(px);
            let low = cy + front * edge(px).powf(0.55) + bay;
            let high = cy - crest * edge(px).powf(0.8) - noise(px / (17. * s), 8.) * 2. * s * edge(px);
            for y in round(high)..=round(low) {
                let v = (y as f64 - high) / (low - high).max(1.);
                let drift = fractal(px / (15. * s), y as f64 / (3.4 * s) + 2.);
                let shade = 3.9 - 1.1 * smooth(0.3, 0., v) - (drift - 0.42).max(0.) * 5. - 1.6 * smooth(0.86, 1., v) + (dither(x, y) - 0.5) * 0.9;
                self.stage.set(x, y, SAND + shade.floor().clamp(0., 4.) as u8);
                let up = low - y as f64;
                if up < 9. * s.max(0.5) {
                    self.beach.push((x, y, up));
                }
            }
        }
        // Bushes along its back, in round heaps, and their shade on the sand.
        for i in 0..34 {
            let n = i as f64;
            let at = (hash(n, 30.) * 2. - 1.) * 0.8;
            let r = (4. + hash(n, 31.) * 5.5) * s * (1. - at.abs() * 0.5);
            let (x, y) = (cx + at * half - 10. * s, cy - crest * edge(cx + at * half).powf(0.8) + (hash(n, 32.) * 5. - 1.) * s);
            for j in round(-r)..=round(r * 0.55) {
                for i in round(-r * 1.5)..=round(r * 1.5) {
                    let (u, v) = (i as f64 / (r * 1.5), j as f64 / r);
                    let (px, py) = (round(x) + i, round(y) + j);
                    if u * u + v * v > 0.7 + hash(px as f64, py as f64) * 0.35 {
                        continue;
                    }
                    let light = 1.9 - v * 1.7 - u * 0.7 + (noise(px as f64 / 1.7, py as f64 / 1.4) - 0.5) * 2.4;
                    self.stage.set(px, py, LEAF + light.floor().clamp(0., 4.) as u8);
                }
            }
        }
        for (x, y, dx, tall, leaf, beat) in [(52., 1., 20., 48., 25., 1.), (-14., -2., 30., 118., 38., 2.4), (-52., 0., -36., 62., 28., 4.), (-34., 5., -28., 96., 36., 5.3)] {
            let foot = (cx + x * s, cy + y * s);
            self.palms.push(Palm { foot, top: (foot.0 + dx * s, foot.1 - tall * s), leaf: leaf * s, beat });
            // Shade of the crown, on the sand to the right.
            for j in round(-3. * s)..=round(3. * s) {
                for i in round(-leaf * 0.6 * s)..=round(leaf * 0.6 * s) {
                    let (px, py) = (round(foot.0 + 16. * s) + i, round(foot.1 + 7. * s) + j);
                    let v = (i as f64 / (leaf * 0.6 * s)).powi(2) + (j as f64 / (3.2 * s)).powi(2);
                    let at = (py * self.stage.canvas.width + px) as usize;
                    if v < noise(px as f64 / 2.2, py as f64) * 1.3 && self.stage.back.get(at).is_some_and(|c| (SAND + 1..LEAF).contains(c)) {
                        self.stage.set(px, py, SAND + 1);
                    }
                }
            }
        }
    }

    fn jetty(&mut self, (cx, cy): (f64, f64)) {
        let s = self.size;
        let at = |v: f64| round(v * s).max(1);
        // The hut stands on its deck, `deck` over the water at `foot`.
        let (hut, foot) = (round(cx + 182. * s), round(cy + 5. * s));
        let deck = foot - round(13. * s);
        let (from, to) = (round(cx + 74. * s), hut - round(30. * s));
        let stage = &mut self.stage;
        // Posts, farther ones first.
        let mut x = from + round(20. * s);
        while x < to {
            stage.rect(x + at(3.), deck, 1, foot - deck - at(2.), WOOD);
            stage.rect(x, deck, at(2.), foot - deck, WOOD + 1);
            stage.rect(x, deck, 1, foot - deck, WOOD + 2);
            x += round(17. * s).max(6);
        }
        for x in from..to {
            let rise = round(smooth(16. * s, 0., (x - from) as f64) * 5. * s);
            stage.set(x, deck + rise - 1, if x % 3 == 0 { WOOD + 3 } else { WOOD + 4 });
            stage.rect(x, deck + rise, 1, at(2.), if x % 7 == 0 { WOOD + 1 } else { WOOD + 2 });
        }
        for i in 0..3 {
            let x = from + round((14. + i as f64 * 25.) * s);
            stage.rect(x, deck - at(10.), 1, at(10.), WOOD + 1);
            let big = at(2.4);
            stage.rect(x - big / 2, deck - at(10.) - big, big, big + 1, LANTERN);
            stage.set(x, deck - at(10.) - big - 1, WOOD);
            self.lanterns.push((x, deck - at(10.) - big / 2, foot));
        }

        // Its legs, deck and rail.
        let (wall, eave) = (25. * s, 34. * s);
        for (k, i) in [-26., -13., 0., 13., 26.].into_iter().enumerate() {
            let x = hut + round(i * s);
            stage.rect(x + at(4.), deck, at(1.6), foot - deck - at(3.), WOOD);
            stage.rect(x - at(1.), deck, at(2.6), foot - deck, WOOD + 1);
            stage.rect(x - at(1.), deck, 1, foot - deck, if k < 3 { WOOD + 3 } else { WOOD + 2 });
        }
        let (left, right) = (hut - round(33. * s), hut + round(32. * s));
        stage.rect(left, deck - 1, right - left, 1, WOOD + 4);
        stage.rect(left, deck, right - left, at(2.6), WOOD + 2);
        stage.rect(left, deck + at(2.6), right - left, 1, WOOD);
        let head = deck - round(17. * s);
        // Boards, a wide window, a door, and a porch in the shade at its left.
        for x in round(hut as f64 - wall)..=round(hut as f64 + wall) {
            for y in head..deck - 1 {
                let u = (x - hut) as f64 / s;
                let v = (deck - y) as f64 / s;
                let board = WOOD + if x % at(3.) == 0 && s > 0.4 { 1 } else { 2 };
                let cell = if u < -13. {
                    if v > 9. || u < -23.5 { WOOD + 1 } else { WOOD }
                } else if (-10. ..-3.).contains(&u) {
                    if u > -4.2 || v > 13. { WOOD + 1 } else { PANE }
                } else if (3. ..20.).contains(&u) && (5. ..12.5).contains(&v) {
                    if (u - 11.5).abs() < 0.7 || (u - 7.).abs() < 0.4 || (u - 16.).abs() < 0.4 { WOOD + 1 } else { PANE }
                } else {
                    board
                };
                stage.set(x, y, cell);
            }
        }
        stage.rect(left, deck - at(7.), round(20. * s), 1, WOOD + 3);
        for i in 0..5 {
            stage.rect(left + round(i as f64 * 5. * s), deck - at(7.), 1, at(7.), WOOD + 3);
        }
        // Thatch: a hipped roof, a bit hollow, with a small gable at each end of the ridge.
        let ridge = head - round(23. * s);
        let low = head + round(3. * s);
        for y in ridge..=low {
            let v = (y - ridge) as f64 / (low - ridge) as f64;
            let half = mix(9. * s, eave, v.powf(0.86));
            for x in round(hut as f64 - half)..=round(hut as f64 + half) {
                let u = (x - hut) as f64 / half;
                if v > 0.88 && hash(x as f64, 12.) > 1.7 - (v - 0.88) * 9. {
                    continue;
                }
                let straw = hash((u * 40. * s.max(0.5)).floor(), (v * 5.).floor());
                let layer = if (v * 5.).fract() > 0.78 { -0.7 } else { 0. };
                let light = 2.9 - smooth(0.42, 0.5, u) * 1.5 + smooth(-0.55, -0.9, u) * 0.6 + (straw - 0.5) * 1.7 + layer - smooth(0.85, 1., v) * 1.4;
                stage.set(x, y, THATCH + light.floor().clamp(0., 4.) as u8);
            }
        }
        stage.rect(hut - round(10. * s), ridge - 1, round(20. * s), at(1.6), THATCH + 1);
        for d in 0..round(5. * s) {
            stage.rect(hut + round(9. * s), ridge + 1 + d, 1 + round(d as f64 * 0.7), 1, THATCH);
        }
        let lamp = (left + at(3.), head + at(6.));
        stage.rect(lamp.0, lamp.1, at(2.), at(2.6), LANTERN);
        self.lanterns.push((lamp.0, lamp.1, foot));
        // A ladder into the water.
        for i in [0, at(4.)] {
            stage.rect(right - at(6.) + i, deck - at(4.), 1, foot - deck + at(4.), WOOD + 4);
        }
        for y in (deck..foot).step_by(at(3.) as usize) {
            stage.rect(right - at(6.), y, at(4.), 1, WOOD + 4);
        }

        // An outrigger canoe: a hull with raised ends, two arms, and the float on this side of it.
        let long = 24. * s;
        self.boat = (cx + 117. * s, cy + 22. * s);
        let deep = (4.2 * s).max(2.);
        for x in round(-long)..=round(long) {
            let u = x as f64 / long;
            let rim = -deep - u.abs().powi(4) * 3.4 * s;
            let keel = -deep * 0.9 * u.abs().powi(5);
            for y in round(rim)..=round(keel) {
                let cell = if y == round(rim) { CANOE + 2 } else if y as f64 > -deep * 0.45 { CANOE + 1 } else { CANOE };
                self.canoe.push((x, y, cell));
            }
        }
        for i in [-0.42, 0.42] {
            let x = i * long;
            self.canoe.extend(line((x, -deep - 1.), (x + 3. * s, 5.5 * s)).map(|(x, y)| (round(x), round(y), WOOD + 3)));
        }
        for x in round(-long * 0.68)..=round(long * 0.8) {
            let end = x == round(-long * 0.68) || x == round(long * 0.8);
            self.canoe.push((x, round(6. * s) - end as i32, CANOE + 3));
            if s > 0.7 && !end {
                self.canoe.push((x, round(6. * s) + 1, SAND + 1));
            }
        }
    }

    fn sea(&mut self, (cx, cy): (f64, f64)) {
        let (w, h, horizon, s) = (self.stage.canvas.width, self.stage.canvas.height, self.stage.horizon, self.size);
        let deep = (h - LIFT - horizon) as f64;
        self.water = vec![255; (w * (h - horizon)) as usize];
        for y in horizon..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if self.stage.back[i] != WATER {
                    continue;
                }
                let (px, py) = (x as f64, (y - horizon) as f64);
                let v = py / deep;
                // Long bands: blue outside, bright over the sand, blue again in the channel, and then the shallows.
                let wave = v + (fractal(px / (90. * s) + 3., v * 7.) - 0.45) * 0.16 * smooth(0., 0.2, v);
                let mut level = 10.5 - 5. * smooth(0.02, 0.05, wave) + 3.6 * smooth(0.09, 0.2, wave) - 4.6 * smooth(0.3, 0.62, wave) - 1.2 * smooth(0.75, 1.1, wave);
                // Coral, in dark heads near by.
                let garden = smooth(0.5, 0.62, noise((px - cx) / (95. * s) + 31.3, v * 3.2 + 5.)) * smooth(0.08, 0.3, (px / w as f64 - 0.5).abs());
                let reef = fractal(px / (15. * s) + 50., py / (4.6 * s) + 4.);
                level += 4.4 * smooth(0.46, 0.6, reef) * garden * smooth(0.5, 0.72, v);
                // The sand of the island goes on under water.
                let (i1, j1) = ((px - cx - 6. * s) / (118. * s), (y as f64 - cy - 3. * s) / (24. * s));
                let off = i1.hypot(j1) + (fractal(px / (20. * s), py / (6. * s)) - 0.5) * 0.5;
                level = level.min(0.3 + (off - 0.95).max(0.) * 6.5);
                let step = (level + dither(x, y) - 0.5).round().clamp(0., DEEP as f64 - 1.);
                let away = ((1. - v).max(0.).powf(1.6) * (AWAY - 1) as f64 + dither(x + 2, y + 1)).floor();
                self.water[i - (horizon * w) as usize] = step as u8 + DEEP as u8 * away.clamp(0., AWAY as f64 - 1.) as u8;
            }
        }
        let row = w + 2 * SWING;
        for (n, net) in self.nets.iter_mut().enumerate() {
            let seed = n as f64 * 37.;
            for y in 0..h - horizon {
                let far = 1. + y as f64 / deep * 2.6;
                let line = (1. + y as f64 / deep * 2.6).ln() * deep / 5.;
                for x in 0..row {
                    let v = noise((x - row / 2) as f64 / (5.5 * far) + 400. + seed, line / (1.1 + 0.3 * n as f64) + seed);
                    net.push(((1. - (v * 2. - 1.).abs()) * 127.) as u8);
                }
            }
        }

        // What stands in the water shows in it, and so does the mountain.
        let foot = round(cy + 5. * s);
        for y in horizon..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if self.stage.back[i] != WATER {
                    continue;
                }
                let d = y - foot;
                let over = foot - d * 5 / 4 - 1;
                if d >= 0 && d < round(46. * s) && over > 0 && (THATCH..CANOE).contains(&self.stage.back[(over * w + x) as usize]) {
                    self.mirror.push((i, (over * w + x) as usize, d, 0.62 - d as f64 / (100. * s)));
                } else if y - horizon < round(deep * 0.2) {
                    let d = y - horizon;
                    let over = ((horizon - 1 - d * 4) * w + x) as usize;
                    if d * 4 < horizon && (PEAK..SAND).contains(&self.stage.back[over]) {
                        self.mirror.push((i, over, d, 0.42 * (1. - d as f64 / (deep * 0.2))));
                    }
                }
            }
        }
    }
}

fn rgb(pixel: u32) -> Rgb {
    let c = pixel.to_le_bytes();
    [c[0] as f64, c[1] as f64, c[2] as f64]
}

/// A turtle from above, swimming to the right: `s` its shell, `d` the seams of it, `l` its limbs.
const TURTLE: [[&str; 11]; 2] = [
    [
        "....ll..........", "....lll.........", ".....lsss.......", ".l.ssdssdss.....", "..ssssdssssslll.", "..sdsssdsssslll.",
        "..ssssdssssslll.", ".l.ssdssdss.....", ".....lsss.......", "....lll.........", "....ll..........",
    ],
    [
        "................", ".........ll.....", ".....sssll......", "l..ssdssdss.....", ".lssssdssssslll.", "..sdsssdsssslll.",
        ".lssssdssssslll.", "l..ssdssdss.....", ".....sssll......", ".........ll.....", "................",
    ],
];

impl Scene for Lagoon {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        self.stage.meteor();
        let s = self.size;
        let Stage { canvas, back, lut, now, night, lamps, horizon, .. } = &mut self.stage;
        let (now, night, lamps, horizon) = (*now, *night, *lamps, *horizon);
        let (w, wide) = (canvas.width, canvas.width as f64);
        if night > 0. {
            for (i, v) in &self.dust {
                if is_sky(back, *i) {
                    canvas.add(*i, [v * night * 104., v * night * 104., v * night * 132.]);
                }
            }
        }
        canvas.sun(back, horizon, 0.8, h, None);
        for cloud in &self.clouds {
            let x = ((cloud.x + now * cloud.speed) % (wide + 220.) - 110.).round();
            for (i, j, cell) in &cloud.cells {
                canvas.put_in_sky(back, x + *i as f64, cloud.y + *j as f64, lut[*cell as usize]);
            }
        }

        // The colours of the water: the farther, the more of the sky is on it, and most when the sun is low.
        let low = smooth(9., 6.8, h) + smooth(16., 18.4, h);
        let shine = 0.3 + 0.5 * low.min(1.);
        let tones: [u32; AWAY * DEEP] = std::array::from_fn(|i| {
            let away = (i / DEEP) as f64 / (AWAY - 1) as f64;
            let sky = rgb(lut[round(mix(16., 45., away)) as usize]);
            // It keeps its blue in the red light of a low sun.
            let own = rgb(lut[WATER as usize + i % DEEP]);
            let own = [own[0], own[1] * (1. + 0.06 * low.min(1.)), own[2] * (1. + 0.4 * low.min(1.) * (1. - night))];
            pack(mix3(own, sky, shine * (0.36 + 0.64 * away)).map(|c| c.min(255.)))
        });
        let part = (h - 6.2) / 14.;
        let path = if (0. ..=1.).contains(&part) { low.min(1.) } else { 0. };
        let sun = wide * mix(0.1, 0.9, part);
        let gold = mix3(rgb(lut[SKY]), [255., 244., 200.], 0.5);
        let bright = pack(mix3(rgb(lut[SKY]), rgb(lut[FOAM as usize]), 0.6));
        let row = (w + 2 * SWING) as usize;
        for (y, line) in self.water.chunks_exact(w as usize).enumerate() {
            let near = y as f64 / (self.water.len() / w as usize) as f64;
            let swing = |speed: f64, beat: f64| (SWING as f64 + (now * speed + beat + near * 2.).sin() * (2. + near * (SWING - 3) as f64)).round() as usize;
            let (a, b) = (&self.nets[0][y * row + swing(0.21, 0.)..], &self.nets[1][y * row + swing(0.17, 2.)..]);
            let pixels = &mut canvas.pixels[(horizon as usize + y) * w as usize..][..w as usize];
            let spread = 9. + y as f64 * 0.3;
            // Rows far apart in a net, side by side: short flat dashes for the path of the sun.
            let rows = self.water.len() / w as usize;
            let dash = &self.nets[0][y * 13 % rows * row + swing(0.4, 1.)..];
            for (x, ((pixel, cell), (a, b))) in pixels.iter_mut().zip(line).zip(a.iter().zip(b)).enumerate() {
                if *cell == 255 {
                    continue;
                }
                let (light, level) = (*a as i32 + *b as i32, *cell as usize % DEEP);
                // In the shallows the nets of light lie on the sand; over the deep only their knots are seen.
                let up = (light > 206) as usize + (light > 230) as usize;
                let down = (light < 92 && level < DEEP - 1) as usize;
                *pixel = if light > 243 { bright } else { tones[*cell as usize - up.min(level) + down] };
                if path > 0. {
                    let off = (x as f64 - sun).abs() / spread;
                    if off < 1. && dash[x] as f64 > 127. - (1. - off) * 62. * path {
                        *pixel = pack(mix3(rgb(*pixel), gold, 0.8 * path));
                    }
                }
            }
        }
        for (i, over, d, k) in &self.mirror {
            let sway = ((*d as f64 * 2.3 - now * 1.3).sin() * (0.45 + *d as f64 * 0.03)).round() as i32;
            let from = (*over as i32 + sway).max(0) as usize;
            if back[from] > CLOUD + 4 {
                canvas.pixels[*i] = pack(mix3(rgb(canvas.pixels[*i]), rgb(canvas.pixels[from]), *k));
            }
        }

        // Waves come up the beach and leave it wet; at night they shine blue.
        let blue = [40., 190., 255.];
        for (x, y, up) in &self.beach {
            let i = (y * w + x) as usize;
            if *x < 0 || *x >= w || !(SAND..LEAF).contains(&back[i]) {
                continue;
            }
            let turn = now * 0.1 + noise(*x as f64 / (22. * s), 3.) * 0.5;
            // Lowest where one wave ends and the next, of another shape, begins.
            let reach = |t: f64| (0.3 + (1. - (t * 2. * PI).cos()) * (1.5 + noise(*x as f64 / (6. * s) + 5., t.floor()) * 1.2)) * s.max(0.5);
            let edge = reach(turn);
            if *up < edge - 1. {
                canvas.pixels[i] = tones[if (*x + *y) % 2 == 0 { 1 } else { 0 }];
            } else if *up < edge {
                canvas.pixels[i] = lut[FOAM as usize];
            } else if *up < 5.2 * s.max(0.5) {
                canvas.pixels[i] = pack(mix3(rgb(canvas.pixels[i]), rgb(lut[SAND as usize]), 0.55));
            }
            if night > 0. && *up < edge {
                let patch = smooth(0.25, 0.7, fractal(*x as f64 / (13. * s) + now * 0.05, *y as f64 / 5. + 60.));
                let k = night * patch * if *up >= edge - 1. { 1. } else { 0.55 - (edge - *up) * 0.08 };
                canvas.add(i, blue.map(|c| c * k));
            }
        }
        if night > 0. {
            // Plankton in the shallows round the island, one speck after another.
            let (cx, cy) = (wide * 0.5 - 44. * s, horizon as f64 + 47. * s);
            for n in 0..260 {
                let n = n as f64;
                let (turn, far) = (hash(n, 90.) * 2. * PI, 1. + hash(n, 91.).powi(2) * 0.5);
                let (x, y) = (round(cx + turn.cos() * 116. * s * far), round(cy + turn.sin() * 23. * s * far));
                let i = (y * w + x) as usize;
                if x < 0 || x >= w || y < horizon || y >= canvas.height || back[i] != WATER {
                    continue;
                }
                let v = (now * (0.4 + hash(n, 92.) * 0.5) + hash(n, 93.) * 6.3).sin().max(0.) * night * (1.7 - far);
                canvas.add(i, blue.map(|c| c * v));
                if x > 0 && x < w - 1 {
                    canvas.add(i - 1, blue.map(|c| c * v * 0.4));
                    canvas.add(i + 1, blue.map(|c| c * v * 0.4));
                }
            }
        }

        // Now and then a turtle comes by, and at other times some fish, deep enough to be only half seen.
        let (cx, floor) = (wide * 0.5, (canvas.height - LIFT) as f64);
        let mut swim = |x: f64, y: f64, cell: u8, k: f64| {
            let (x, y) = (round(x), round(y));
            let i = (y * w + x) as usize;
            if x >= 0 && x < w && y >= 0 && y < canvas.height && back[i] == WATER {
                canvas.pixels[i] = pack(mix3(rgb(canvas.pixels[i]), rgb(lut[cell as usize]), k));
            }
        };
        let (turn, t) = ((now / 48.).floor(), now % 48. / 48.);
        let shown = |from: f64, to: f64| smooth(from, from + 0.06, t) * smooth(to, to - 0.06, t);
        let y = floor - (15. + hash(turn, 95.) * 9.) * s.max(0.6) + (t * 30.).sin();
        let k = shown(0., 0.55);
        if k > 0. {
            let x = cx - 110. * s + t * 330. * s;
            for (j, row) in TURTLE[(now * 1.1).sin().is_sign_positive() as usize].iter().enumerate() {
                for (i, c) in row.bytes().enumerate() {
                    if c != b'.' {
                        swim(x + i as f64 + 4., y + j as f64 + 4., WATER + 9, 0.3 * k);
                    }
                }
                for (i, c) in row.bytes().enumerate() {
                    let cell = match c { b's' => LEAF + 1, b'd' => LEAF + 4, b'l' => LEAF + 2, _ => continue };
                    swim(x + i as f64, y + j as f64 - 2., cell, 0.8 * k);
                }
            }
        }
        let k = shown(0.58, 1.);
        if k > 0. {
            for n in 0..7 {
                let n = n as f64;
                let x = cx + 100. * s - (t - 0.58) * 400. * s + hash(n, 96.) * 34. * s + (now * 0.7 + n).sin() * 2.;
                let y = y - 4. + hash(n, 97.) * 13. * s + (now * 0.5 + n * 2.).sin();
                let tail = ((now * 5. + n).sin() > 0.) as i32 as f64;
                for (i, j) in [(0., 0.), (1., 0.), (2., 0.), (3., 0.), (1., 1.), (2., 1.), (4., tail)] {
                    swim(x + i, y + j, WATER + 10, 0.75 * k);
                }
            }
        }

        for palm in &self.palms {
            palm.draw(canvas, lut, now, s);
        }

        if lamps > 0. {
            let warm = [255., 170., 70.];
            for (n, (x, y, foot)) in self.lanterns.iter().enumerate() {
                let n = n as f64;
                let live = lamps * (0.9 + 0.1 * noise(now * 1.6, n * 9.));
                canvas.glow(*x as f64, *y as f64, round(17. * s).max(7), warm, 0.42 * live);
                for d in 1..round(30. * s) {
                    let v = 1. - d as f64 / (30. * s);
                    let sway = round((d as f64 * 0.7 - now * 1.4 + n).sin() * 0.9);
                    for i in sway..=sway + (d % 3 == 0) as i32 {
                        let (px, py) = (x + i, foot + d);
                        let at = (py * w + px) as usize;
                        if px >= 0 && px < w && py < canvas.height && back[at] == WATER {
                            canvas.add(at, warm.map(|c| c * v * 0.62 * live));
                        }
                    }
                }
            }
        }

        // The canoe lies at its rope, and rises and falls a little.
        let (x, y) = (self.boat.0 + ((now * 0.23).sin() * 1.4).round(), self.boat.1 + ((now * 0.8).sin() * 0.8).round());
        for (i, j, _) in self.canoe.iter().filter(|c| c.2 >= CANOE && (c.0 as f64).abs() < 19. * s) {
            let (px, py) = (round(x) + i + 1, round(y - *j as f64 * 0.8 + 3.));
            let at = (py * w + px) as usize;
            if px >= 0 && px < w && py < canvas.height && back[at] == WATER {
                canvas.pixels[at] = pack(mix3(rgb(canvas.pixels[at]), rgb(lut[WATER as usize + 9]), 0.5));
            }
        }
        let (bow, post) = ((x + 23. * s, y - 6. * s), (self.boat.0 + 28. * s, self.boat.1 - 27. * s));
        for (px, py) in line(bow, post) {
            let k = (py - bow.1) / (post.1 - bow.1);
            canvas.put(px + (k * PI).sin() * 3. * s, py, lut[THATCH as usize + 4]);
        }
        for (i, j, cell) in &self.canoe {
            canvas.put(x + *i as f64, y + *j as f64, lut[*cell as usize]);
        }
    }
}

impl Palm {
    fn draw(&self, canvas: &mut Canvas, lut: &[u32], now: f64, s: f64) {
        let wind = (now * 0.55 + self.beat).sin() * 0.6 + (now * 0.23 + self.beat * 2.).sin() * 0.4;
        let ((fx, fy), (tx, ty)) = (self.foot, self.top);
        let tx = tx + wind * 1.4 * s;
        // It leans out low, and then grows up to the light.
        let tall = fy - ty;
        for d in 0..=round(tall) {
            let t = d as f64 / tall;
            let x = fx + (tx - fx) * (1. - (1. - t).powf(1.7));
            let thick = ((2.2 + 2.4 * (1. - t).powi(6) + 0.9 * (1. - t)) * s).max(1.);
            for i in 0..round(thick).max(1) {
                let ring = (d as f64 / s.max(0.6)) as i32 % 5 == 0;
                let cell = if i == 0 && !ring { 2 } else if i + 1 >= round(thick) && thick > 1.6 || ring { 0 } else { 1 };
                canvas.put(x - thick / 2. + i as f64, fy - d as f64, lut[(TRUNK + cell) as usize]);
            }
        }
        // Leaves like feathers, those at the back first: each rises, bends over, and lets its fingers hang.
        const FRONDS: [(f64, f64, u8); 15] = [
            (2.0, 0.72, 0), (1.2, 0.75, 0), (3.5, 0.8, 0), (-0.35, 0.8, 0), (2.7, 0.9, 1), (0.45, 0.9, 1), (3.9, 0.66, 1), (-0.8, 0.66, 1),
            (1.65, 0.8, 2), (2.35, 0.94, 2), (0.85, 0.94, 2), (3.05, 1., 2), (0.12, 1., 2), (3.35, 0.86, 1), (-0.15, 0.88, 1),
        ];
        for (n, (turn, long, tone)) in FRONDS.into_iter().enumerate() {
            let n = n as f64;
            let turn = turn + (hash(n, self.beat * 10.) - 0.5) * 0.24;
            let (long, side) = (long * self.leaf, turn.cos());
            let blow = wind * 0.06 + (now * 1.1 + n * 1.9 + self.beat).sin() * 0.025;
            let steps = (long * 1.15).ceil();
            for d in 0..=steps as i32 {
                let t = d as f64 / steps;
                let x = tx + long * t * (side * (1. - 0.16 * t * t) + blow * t * 2.);
                let y = ty - long * (t * turn.sin() * 1.05 - t.powf(2.3) * (0.3 + 0.38 * side.abs()) - blow * t * t * side);
                // Fingers, longest in the middle, a gap after each pair.
                let hang = self.leaf * 0.21 * (t * 5.).min(1.) * (1. - t * t * 0.75);
                if d % 3 != 2 || s < 0.6 && d % 2 == 0 {
                    for j in 1..=round(hang) {
                        let v = j as f64 / hang;
                        let cell = (tone as f64 + 1.4 - v * 1.5 + if side < 0. { 0.5 } else { 0. }).clamp(0., 3.) as u8;
                        canvas.put(x + side.signum() * v * v * hang * 0.35, y + j as f64, lut[(LEAF + cell) as usize]);
                    }
                }
                canvas.put(x, y, lut[(LEAF + 2 + tone.min(2)) as usize]);
                // And some that stand up, where the leaf is still level.
                if d % 3 == 0 && t < 0.8 {
                    let up = hang * 0.42 * (1. - t);
                    for j in 1..=round(up) {
                        canvas.put(x + side.signum() * j as f64, y - j as f64, lut[(LEAF + 1 + tone) as usize]);
                    }
                }
            }
        }
        for (i, j) in [(-2.5, 2.), (0.5, 3.), (2.8, 1.6), (-0.8, 1.)] {
            let r = round(1.8 * s).max(1);
            for a in 0..r {
                for b in 0..r {
                    canvas.put(tx + i * s + a as f64, ty + j * s + b as f64, lut[if a + b == 0 { TRUNK + 1 } else { NUT } as usize]);
                }
            }
        }
    }
}
