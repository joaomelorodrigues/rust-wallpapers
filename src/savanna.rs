//! An umbrella acacia on the savanna: elephants go by, giraffes look up, and Kilimanjaro stands in the haze.

use crate::art::*;
use crate::stage::*;

const NIGHT: Key = Key {
    hour: 0., sky: [0x070a1e, 0x0c1430, 0x152448, 0x22385e, 0x3a5470], far: 0x34506c, near: 0x0a1424,
    cloud: [0x14203c, 0x26385a], light: [0.24, 0.33, 0.58],
};
const NOON: Key = Key {
    hour: 9.5, sky: [0x2470b8, 0x3c8cca, 0x6cb0da, 0xa8d2e2, 0xe0ead8], far: 0xb4cfd6, near: 0x3c5a78,
    cloud: [0xc0d4dc, 0xffffff], light: [1., 1., 1.],
};
const KEYS: [Key; 10] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key {
        hour: 7., sky: [0x4a64a4, 0x8088bc, 0xc4a4c0, 0xf4c0a8, 0xffe6b0], far: 0xe8bcb0, near: 0x5c5480,
        cloud: [0xc89cb4, 0xffdcc0], light: [0.96, 0.76, 0.7],
    },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key {
        hour: 18., sky: [0x5c2c54, 0x9c3a4c, 0xd85838, 0xf6862c, 0xffbc48], far: 0xf09a4c, near: 0x6c2c44,
        cloud: [0xa03c44, 0xff9c48], light: [0.98, 0.58, 0.32],
    },
    Key {
        hour: 19.6, sky: [0x301e54, 0x6a2858, 0xb43a4c, 0xec5c36, 0xffa040], far: 0xd05c40, near: 0x38183c,
        cloud: [0x54203f, 0xe05c3c], light: [0.66, 0.34, 0.28],
    },
    Key {
        hour: 20.5, sky: [0x161638, 0x2c1e4c, 0x5a2c5a, 0x943c54, 0xd0603f], far: 0x7c3c54, near: 0x201434,
        cloud: [0x2e1c40, 0x8c3c50], light: [0.42, 0.27, 0.34],
    },
    Key { hour: 22., ..NIGHT },
    Key { hour: 24., ..NIGHT },
];
const PAINTS: [Paint; 47] = [
    // Kilimanjaro: rock from its foot in the haze up, and snow in the shade and in the light.
    Paint::Depth(0.97), Paint::Depth(0.88), Paint::Depth(0.78), Paint::Depth(0.68), Paint::Depth(0.58), Paint::Depth(0.48),
    Paint::Lit(0xb8cce0, 0.3), Paint::Lit(0xffffff, 0.12),
    // Far woods.
    Paint::Depth(0.74), Paint::Depth(0.58),
    // Grass, from its roots to its tips.
    Paint::Lit(0x54381c, 0.), Paint::Lit(0x7a5424, 0.), Paint::Lit(0x9c7030, 0.), Paint::Lit(0xba8c3c, 0.), Paint::Lit(0xd2a84c, 0.),
    Paint::Lit(0xe6c466, 0.), Paint::Lit(0xf6dc8a, 0.), Paint::Lit(0xffeeb4, 0.),
    // Leaves and bark, near and then far.
    Paint::Lit(0x18240f, 0.), Paint::Lit(0x2a3a18, 0.), Paint::Lit(0x425420, 0.), Paint::Lit(0x647230, 0.), Paint::Lit(0x8e9444, 0.),
    Paint::Lit(0x24180f, 0.), Paint::Lit(0x443020, 0.), Paint::Lit(0x745438, 0.),
    Paint::Lit(0x2a3a18, 0.4), Paint::Lit(0x34441c, 0.4), Paint::Lit(0x4a5a26, 0.4), Paint::Lit(0x647230, 0.4), Paint::Lit(0x7c863c, 0.4),
    Paint::Lit(0x34281c, 0.4), Paint::Lit(0x443020, 0.4), Paint::Lit(0x5c4630, 0.4),
    // Elephants, and their tusks.
    Paint::Lit(0x2a2222, 0.), Paint::Lit(0x443836, 0.), Paint::Lit(0x5e5048, 0.), Paint::Lit(0x7c6a5e, 0.), Paint::Lit(0x9c8a78, 0.),
    Paint::Lit(0xf4ead0, 0.),
    // Giraffes: patches, what is between them, and their shade.
    Paint::Lit(0x8c4c20, 0.08), Paint::Lit(0xe0b478, 0.08), Paint::Lit(0x54301c, 0.08),
    // The mud round the water, and tall grass in front.
    Paint::Lit(0x6a4a2c, 0.), Paint::Lit(0x4a3014, 0.), Paint::Lit(0x7c5422, 0.), Paint::Lit(0xc8984a, 0.),
];
const ROCK: u8 = PAINT;
const SNOW: u8 = PAINT + 6;
const WOODS: u8 = PAINT + 8;
const GRASS: u8 = PAINT + 10;
const NEAR: u8 = PAINT + 18;
const FAR: u8 = PAINT + 26;
const HIDE: u8 = PAINT + 34;
const TUSK: u8 = PAINT + 39;
const PATCH: u8 = PAINT + 40;
const MUD: u8 = PAINT + 43;
const STALK: u8 = PAINT + 44;

/// The outline of Kibo from the north, where its height is 1.
const KIBO: [(f64, f64); 18] = [
    (-6., 0.02), (-4., 0.12), (-2.6, 0.28), (-1.7, 0.46), (-1.1, 0.66), (-0.72, 0.86), (-0.5, 0.95), (-0.2, 0.985), (0.1, 1.),
    (0.28, 0.985), (0.42, 0.92), (0.62, 0.8), (0.85, 0.735), (1.1, 0.7), (1.5, 0.6), (2.1, 0.46), (3.2, 0.26), (6., 0.02),
];

/// A limb of the acacia, whose height is 1: from, bent towards, to, and how thick at either end.
type Limb = [(f64, f64); 4];
const LIMBS: [Limb; 12] = [
    [(0.01, 0.), (0.015, 0.12), (-0.015, 0.27), (0.05, 0.04)],
    [(-0.02, 0.24), (-0.07, 0.36), (-0.2, 0.48), (0.034, 0.022)],
    [(-0.2, 0.48), (-0.32, 0.6), (-0.62, 0.68), (0.02, 0.007)],
    [(-0.2, 0.48), (-0.24, 0.6), (-0.3, 0.78), (0.018, 0.008)],
    [(-0.33, 0.58), (-0.42, 0.63), (-0.46, 0.76), (0.013, 0.006)],
    [(-0.01, 0.25), (0.02, 0.38), (0.05, 0.54), (0.026, 0.017)],
    [(0.05, 0.54), (0.01, 0.66), (-0.08, 0.82), (0.015, 0.007)],
    [(0.05, 0.54), (0.12, 0.64), (0.17, 0.82), (0.014, 0.007)],
    [(0., 0.2), (0.1, 0.33), (0.25, 0.46), (0.036, 0.022)],
    [(0.25, 0.46), (0.4, 0.6), (0.68, 0.69), (0.02, 0.007)],
    [(0.25, 0.46), (0.34, 0.6), (0.37, 0.78), (0.018, 0.008)],
    [(0.4, 0.575), (0.5, 0.63), (0.54, 0.75), (0.012, 0.006)],
];
/// Its leaves in flat pads, the farther ones first: the middle of each, and how far it goes.
const PADS: [[f64; 4]; 13] = [
    [0., 0.92, 0.36, 0.075], [-0.3, 0.86, 0.3, 0.075], [0.3, 0.87, 0.3, 0.075],
    [-0.52, 0.775, 0.26, 0.07], [0.54, 0.785, 0.26, 0.07], [-0.12, 0.84, 0.26, 0.07], [0.16, 0.82, 0.26, 0.075],
    [-0.69, 0.7, 0.19, 0.045], [0.71, 0.705, 0.19, 0.045], [-0.34, 0.755, 0.2, 0.055], [0.38, 0.75, 0.2, 0.055],
    [-0.03, 0.765, 0.15, 0.04], [0.56, 0.69, 0.13, 0.032],
];

// An African elephant that goes to the right, as tall as 1, with its feet at 0. Its trunk and legs are apart.
const BODY: Shape = &[
    (0.03, 0.5), (0.02, 0.66), (0.06, 0.8), (0.15, 0.89), (0.3, 0.93), (0.46, 0.9), (0.6, 0.885), (0.72, 0.93), (0.82, 0.99), (0.92, 1.),
    (1.02, 0.95), (1.09, 0.84), (1.13, 0.72), (1.12, 0.6), (1.03, 0.54), (0.94, 0.55), (0.86, 0.46), (0.72, 0.38), (0.5, 0.36), (0.28, 0.4), (0.12, 0.4),
];
const EAR: Shape = &[(0.9, 0.92), (0.78, 0.94), (0.66, 0.9), (0.6, 0.78), (0.63, 0.64), (0.72, 0.52), (0.79, 0.46), (0.83, 0.56), (0.91, 0.68), (0.94, 0.8)];
/// How far a foot goes, forwards and back, and which part of a step it is on the ground.
const REACH: f64 = 0.13;
const GROUNDED: f64 = 0.72;

const GIRAFFE: Shape = &[
    (0.02, 0.4), (0.03, 0.51), (0.1, 0.57), (0.2, 0.62), (0.27, 0.65), (0.34, 0.74), (0.42, 0.87), (0.45, 0.94), (0.52, 0.96), (0.57, 0.92),
    (0.65, 0.87), (0.64, 0.84), (0.55, 0.84), (0.5, 0.82), (0.45, 0.7), (0.39, 0.56), (0.37, 0.47), (0.3, 0.41), (0.18, 0.39), (0.1, 0.4),
];
/// The same one with its neck on the way down, and as it eats.
const LOWERING: Shape = &[
    (0.02, 0.4), (0.03, 0.51), (0.1, 0.57), (0.2, 0.62), (0.28, 0.65), (0.38, 0.71), (0.5, 0.775), (0.57, 0.79), (0.63, 0.77), (0.71, 0.69),
    (0.69, 0.665), (0.61, 0.69), (0.55, 0.68), (0.46, 0.59), (0.39, 0.51), (0.37, 0.46), (0.3, 0.41), (0.18, 0.39), (0.1, 0.4),
];
const GRAZING: Shape = &[
    (0.02, 0.4), (0.03, 0.51), (0.1, 0.57), (0.2, 0.62), (0.29, 0.65), (0.38, 0.65), (0.5, 0.61), (0.6, 0.57), (0.64, 0.52), (0.68, 0.42),
    (0.65, 0.4), (0.59, 0.45), (0.53, 0.49), (0.44, 0.52), (0.39, 0.5), (0.37, 0.46), (0.3, 0.41), (0.18, 0.39), (0.1, 0.4),
];

/// A small picture of colour numbers, 0 for nothing; its feet are on its last row.
struct Sprite {
    width: i32,
    cells: Vec<u8>,
}

impl Sprite {
    /// `tall` rows of something `size` pixels high, whose picture is `long` wide and begins at -0.15.
    fn new(size: f64, long: f64, tall: f64, picture: impl Fn(f64, f64) -> u8) -> Self {
        let (width, rows) = ((long * size).ceil() as i32, (tall * size).ceil() as i32);
        let one = 1. / size;
        let cells = (0..width * rows).map(|i| {
            let (x, y) = ((i % width) as f64 * one - 0.15, (rows - i / width) as f64 * one);
            // What most of nine points in it are: `most` looks at 36, too slow for this many pictures.
            let seen: [u8; 9] = std::array::from_fn(|n| picture(x + ((n % 3) as f64 + 0.5) * one / 3., y - ((n / 3) as f64 + 0.5) * one / 3.));
            let often = |c: u8| seen.iter().filter(|s| **s == c).count();
            if often(0) > 4 { 0 } else { seen.into_iter().filter(|c| *c != 0).max_by_key(|c| often(*c)).unwrap_or(0) }
        });
        Sprite { width, cells: cells.collect() }
    }
    fn draw(&self, stage: &mut Stage, x: f64, foot: i32) {
        let rows = self.cells.len() as i32 / self.width;
        for (i, cell) in self.cells.iter().enumerate().filter(|(_, c)| **c != 0) {
            let i = i as i32;
            let colour = stage.lut[*cell as usize];
            stage.canvas.put(x + (i % self.width) as f64, (foot - rows + i / self.width) as f64, colour);
        }
    }
}

/// How far a point is from the line between two others.
fn away(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let k = clamp(((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy));
    (p.0 - a.0 - dx * k).hypot(p.1 - a.1 - dy * k)
}

struct Elephant {
    size: f64,
    /// How far it is behind the first.
    behind: f64,
    body: Sprite,
    /// One for each pixel it goes on, so that no foot slides.
    legs: Vec<Sprite>,
}

impl Elephant {
    fn new(size: f64, behind: f64) -> Self {
        let body = Sprite::new(size, 1.4, 1.04, |x, y| {
            if inside(EAR, x, y) {
                // Lit at its top, and dark along its hem.
                return HIDE + if inside(EAR, x - 0.035, y - 0.045) { if y > 0.84 { 4 } else { 3 } } else { 1 };
            }
            // Its tail.
            if away((x, y), (0.04, 0.74), (-0.03, 0.42)) < 0.018 {
                return HIDE + 1;
            }
            if !inside(BODY, x, y) {
                return 0;
            }
            let round = y - (x - 0.45).powi(2) * 0.12;
            HIDE + if x > 0.93 { if y > 0.86 { 4 } else { 3 } } else if round > 0.8 { 4 } else if round > 0.62 { 3 } else if round > 0.47 { 2 } else { 1 }
        });
        let count = round(size * REACH * 2. / GROUNDED).max(4);
        let legs = (0..count).map(|f| {
            let bones: [_; 4] = std::array::from_fn(|n| {
                // Behind and in front on one side, then on the other.
                let (x, turn) = [(0.18, 0.5), (0.79, 0.75), (0.2, 0.), (0.76, 0.25)][n];
                let t = (f as f64 / count as f64 + turn) % 1.;
                let k = clamp((t - GROUNDED) / (1. - GROUNDED));
                let to = if t < GROUNDED { REACH * (1. - 2. * t / GROUNDED) } else { REACH * (2. * smooth(0., 1., k) - 1.) };
                let up = (k * std::f64::consts::PI).sin() * 0.06;
                let bend = if n & 1 == 0 { -0.02 } else { 0.03 } + up * 0.8;
                [(x, 0.5), (x + to * 0.5 + bend, 0.25 + up * 0.5), (x + to, 0.05 + up)]
            });
            Sprite::new(size, 1.25, 0.52, |x, y| {
                for n in [3, 2, 1, 0] {
                    let [hip, knee, foot] = bones[n];
                    if away((x, y), hip, knee) < 0.095 - (0.5 - y).max(0.) * 0.1 || (away((x, y), knee, foot) < 0.066 && y > foot.1 - 0.05) {
                        return HIDE + if n < 2 { 0 } else if x > mix(foot.0, knee.0, y * 4.) + 0.02 { 3 } else { 2 };
                    }
                }
                0
            })
        });
        Elephant { size, behind, body, legs: legs.collect() }
    }

    /// `up` is how far it lifts its trunk, from 0 to 1.
    fn draw(&self, stage: &mut Stage, x: i32, foot: i32, up: f64) {
        let (size, now) = (self.size, stage.now);
        let left = x as f64 - 0.15 * size;
        self.legs[x.rem_euclid(self.legs.len() as i32) as usize].draw(stage, left, foot);
        self.body.draw(stage, left, foot);
        let at = |x1: f64, y1: f64| (x as f64 + x1 * size, foot as f64 - y1 * size);
        // The trunk, link by link, thinner and thinner.
        let (mut px, mut py) = (1.055, 0.7);
        let sway = (now * 0.9 + self.behind).sin() * 0.22;
        for i in 0..28 {
            let t = i as f64 / 28.;
            let angle = mix(0.32 - 0.45 * t + sway * t, 0.5 + 2.7 * t * t.sqrt(), up);
            (px, py) = (px + angle.sin() * 0.0245, py - angle.cos() * 0.0245);
            let r = (mix(0.085, 0.026, t.sqrt()) * size).max(0.5);
            let (cx, cy) = at(px, py);
            for j in round(cy - r)..=round(cy + r) {
                for i in round(cx - r)..=round(cx + r) {
                    let (dx, dy) = (i as f64 - cx, j as f64 - cy);
                    if dx.hypot(dy) <= r {
                        let tone = HIDE + if dx > r * 0.15 { 3 } else if dx < -r * 0.5 { 1 } else { 2 };
                        let colour = stage.lut[tone as usize];
                        stage.canvas.put(i as f64, j as f64, colour);
                    }
                }
            }
        }
        // Calves have no tusks yet.
        let (ivory, dark) = (stage.lut[TUSK as usize], stage.lut[HIDE as usize]);
        if size > 9. && self.behind != CALF {
            for i in 0..=round(size * 0.24) {
                let t = i as f64 / (size * 0.24);
                let (tx, ty) = at(1.06 + t * 0.22, 0.575 - 0.1 * t + 0.13 * t * t);
                stage.canvas.put(tx, ty, ivory);
            }
        }
        if size > 20. {
            let (ex, ey) = at(1.02, 0.78);
            stage.canvas.put(ex, ey, dark);
        }
    }
}

/// The family, the first in front: how tall, and how far behind it.
const CALF: f64 = 1.02;
const FAMILY: [(f64, f64); 5] = [(1., 0.), (0.45, CALF), (0.88, 2.35), (0.64, 3.5), (0.94, 5.)];

pub struct Savanna {
    stage: Stage,
    clouds: Bank,
    /// The Milky Way: which pixels, and how bright.
    way: Vec<(usize, Rgb)>,
    family: Vec<Elephant>,
    giraffes: [[Sprite; 3]; 2],
    /// How tall the great tree is; all else goes by it.
    tall: f64,
    tree: i32,
    /// Where the elephants walk.
    path: i32,
    /// The water, row by row: from where to where.
    water: Vec<(i32, i32)>,
}

/// An acacia, its colours from `cell` on.
fn acacia(stage: &mut Stage, x: i32, foot: i32, tall: f64, seed: f64, cell: u8) {
    let one = 1. / tall;
    let mut limb = |[a, c, b, (from, to)]: Limb, wide: f64, by: f64| {
        let n = tall.ceil();
        for k in steps(0., n) {
            let k = k / n;
            let bend = |a: f64, c: f64, b: f64| mix(mix(a, c, k), mix(c, b, k), k);
            let (px, py) = (x as f64 + bend(a.0, c.0, b.0) * tall, foot as f64 - bend(a.1, c.1, b.1) * tall);
            let flare = if a.1 == 0. { (1. - k).powi(5) * 0.045 } else { 0. };
            let r = (mix(from, to, k) + flare) * tall * wide;
            // The trunk goes straight up, row by row; a limb goes any way.
            let thick = if a.1 == 0. { 0. } else { r };
            for j in round(py - thick)..=round(py + thick) {
                for i in round(px - r + 0.4)..=round(px + r - 0.4) {
                    if thick > 1.5 && (i as f64 - px).hypot(j as f64 - py) > r + 0.3 {
                        continue;
                    }
                    let side = (i as f64 - px) / r.max(1.) + noise(i as f64 / 1.5 + seed, j as f64 / 7.) * 0.9 - 0.45 + by;
                    stage.set(i, j, cell + 5 + (side > -0.1) as u8 + (side > 0.55) as u8);
                }
            }
        }
    };
    LIMBS.iter().for_each(|l| limb(*l, 1., 0.));
    for y in foot - round(tall * 1.03)..foot - round(tall * 0.6) {
        for x1 in x - round(tall * 0.95)..=x + round(tall * 0.95) {
            let (px, py) = ((x1 - x) as f64 * one, (foot - y) as f64 * one);
            let mut tone = None;
            for (n, [cx, cy, rx, ry]) in PADS.iter().enumerate() {
                let (dx, dy) = ((px - cx) / rx, (py - cy) / ry);
                // Flat below, round above.
                let d = dx * dx + dy * dy * if dy < 0. { 1.7 } else { 1. };
                if d > 1.4 {
                    continue;
                }
                let leaf = noise(px * 26. + seed, py * 44. + n as f64 * 5.) * 0.6 + hash(x1 as f64, y as f64 + seed) * 0.4;
                if d + leaf * 0.75 < 1.12 {
                    tone = Some((1.65 + dy * 1.8 + leaf * 2.3 - n as f64 * 0.02).clamp(0., 4.) as u8);
                }
            }
            if let Some(tone) = tone {
                stage.set(x1, y, cell + tone);
            }
        }
    }
}

impl Savanna {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        let horizon = round(floor * 0.775);
        let mut stage = Stage::new(w, h, horizon, &KEYS, &PAINTS);
        let tall = (floor * 0.52).min(wide * 0.53);
        let deep = horizon as f64;

        // The mountain: ribs run down from its top, snow lies between them, and its foot is lost in the haze.
        let (mx, high) = (wide * 0.23, tall * 0.62);
        for x in 0..w {
            let dx = (x as f64 - mx) / high;
            let at = KIBO.iter().rposition(|p| p.0 <= dx).unwrap_or(0).min(KIBO.len() - 2);
            let (a, b) = (KIBO[at], KIBO[at + 1]);
            let top = mix(a.1, b.1, clamp((dx - a.0) / (b.0 - a.0))) + (noise(x as f64 / 5., 3.) - 0.5) * 0.02;
            for y in round(deep - top * high)..horizon {
                let up = (deep - y as f64) / high;
                let rib = dx / (1.35 - up).max(0.2);
                let lit = noise(rib * 9. + 40., up * 3.) * 0.7 + noise(rib * 24., up * 9.) * 0.3;
                let snow = up - 0.99 + 0.42 * noise(rib * 14. + 7., up * 2.) - (dx + 0.1).abs() * 0.06;
                let cell = if snow > 0. {
                    SNOW + (lit + dither(x, y) * 0.3 > 0.55) as u8
                } else {
                    ROCK + (up * 5.2 + (0.5 - lit) * 2.2 * smooth(0.15, 0.6, up) + dither(x, y) - 0.5).clamp(0., 5.) as u8
                };
                // A belt of mist across it.
                let mist = fractal(x as f64 / 46., up * 9.) - 0.4 - (up - 0.36).abs() * 1.9;
                stage.set(x, y, if mist * 3. > dither(x, y) { CLOUD + 3 + (mist > 0.2) as u8 } else { cell });
            }
        }
        // Woods and lone trees where the plain ends.
        for x in 0..w {
            let v = fractal(x as f64 / 22., 5.) * 1.5 - 0.5;
            let up = round(v * tall * 0.055);
            stage.rect(x, horizon - up, 1, up + 2, WOODS + (hash(x as f64, 6.) > 0.5) as u8);
        }

        // Grass, tuft before tuft, and bigger the nearer.
        stage.rect(0, horizon, w, h - horizon, GRASS + 2);
        for y in horizon..h {
            let near = (y - horizon) as f64 / (h - horizon) as f64;
            let blade = 1. + near * tall * 0.085;
            for x in 0..w {
                let seed = hash(x as f64, y as f64 + 300.);
                if near > 0.06 && seed > 0.45 {
                    continue;
                }
                let patch = fractal(x as f64 / (10. + near * 50.), y as f64 / (2. + near * 12.) + 60.);
                let long = blade * (0.5 + hash(x as f64, y as f64 + 700.));
                let tone = 5.6 - near * 2.6 + (patch - 0.5) * 5. + (seed - 0.2) * 2.4;
                for j in 0..=round(long) {
                    let k = j as f64 / long.max(1.);
                    let lean = (hash(y as f64, x as f64) - 0.5) * k * k * blade * 0.7;
                    stage.set(x + round(lean), y - j.min(y - horizon), GRASS + (tone - 1.6 + k * 2.4).clamp(0., 7.) as u8);
                }
            }
        }

        for (n, at) in [0.05, 0.36, 0.66, 0.985, 0.93].into_iter().enumerate() {
            let size = tall * [0.2, 0.13, 0.11, 0.26, 0.15][n];
            acacia(&mut stage, round(wide * at), horizon + round(tall * 0.012 * (n & 1) as f64) + 1, size, n as f64 * 7., FAR);
        }
        let tree = round(wide * 0.53);
        let foot = horizon + round(tall * 0.05);
        // Its shade, and then the tree.
        let reach = round(tall * 0.62);
        for y in 0..round(tall * 0.075) {
            for x in -reach..=reach {
                let d = (x as f64 / reach as f64).powi(2) + ((y as f64 / (tall * 0.075)) * 2. - 1.).powi(2);
                let (px, py) = (tree + x, foot - round(tall * 0.03) + y);
                let i = (py * w + px) as usize;
                if d < 0.75 + dither(px, py) * 0.4 && px >= 0 && px < w && stage.back[i] >= GRASS {
                    stage.back[i] = GRASS + (stage.back[i] - GRASS).saturating_sub(3);
                }
            }
        }
        acacia(&mut stage, tree, foot, tall, 3., NEAR);

        let path = horizon + round(tall * 0.115);
        // A waterhole just this side of where they walk, in trodden mud, with grass about its near side.
        let (cx, rows) = (wide * 0.38, round(tall * 0.15));
        let mut water = vec![];
        for d in -2..rows + 2 {
            let v = clamp((d as f64 + 0.5) / rows as f64);
            let half = tall * 0.6 * (v * 1.9).min(1.).powf(0.4) * (1. - smooth(0.45, 1.1, v)).sqrt();
            let side = |s: f64| (noise(d as f64 / 4., s) - 0.5) * tall * 0.2 * v.sqrt();
            let (from, to) = (round(cx - half + side(1.)), round(cx + half * 0.94 + side(2.)));
            let y = path + 2 + d;
            let rim = round(tall * 0.05);
            for x in from - rim..to + rim {
                let out = (from - x).max(x - to).max(0) as f64 / rim as f64;
                if out < 0.35 + dither(x, y) * 0.6 {
                    stage.set(x, y, MUD);
                }
            }
            if (0..rows).contains(&d) {
                water.push((from, to));
            }
        }
        for x in 0..w {
            if let Some(d) = water.iter().rposition(|(from, to)| (*from..*to).contains(&x)) {
                let up = (hash(x as f64, 55.).powi(2) * tall * 0.045) as i32 + (noise(x as f64 / 7., 56.) * tall * 0.03) as i32;
                for j in -3..up {
                    stage.set(x, path + 2 + d as i32 - j, GRASS + (j + 2).max(0).min(4) as u8 + (hash(x as f64, j as f64) > 0.5) as u8);
                }
            }
        }

        // The Milky Way, aslant: a band of light with dark clouds along its middle.
        let mut way = vec![];
        for y in 0..horizon {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if !is_sky(&stage.back, i) {
                    continue;
                }
                let (px, py) = ((x as f64 - wide * 0.62) / deep, y as f64 / deep - 0.32);
                let (along, off) = (px * 0.8 - py * 0.6, px * 0.6 + py * 0.8);
                if off.abs() > 0.32 {
                    continue;
                }
                let cloud = fractal(along * 7. + 9., off * 13. + 2.);
                let core = (-(along + 0.15).powi(2) * 2.4).exp();
                let band = (-(off / (0.11 + core * 0.06)).powi(2)).exp();
                let rift = smooth(0.42, 0.62, fractal(along * 5. + 30., off * 16.)) * (-((off + 0.01) / 0.05).powi(2)).exp();
                let v = band * (0.35 + 0.65 * core) * (0.35 + cloud * 1.3) * (1. - rift * 0.85);
                let step = (v * 6. + dither(x, y) - 0.4).floor().min(5.);
                if step > 0. {
                    let k = step / 5.;
                    let dust = if hash(x as f64, y as f64 + 900.) > 0.985 - k * 0.02 { 90. * k } else { 0. };
                    way.push((i, [96. * k * k + 10. * k + dust, 74. * k + dust, 92. * k + dust]));
                }
            }
        }

        let size = tall * 0.235;
        let giraffe = |size: f64, shape: Shape| {
            Sprite::new(size, 0.95, 1.02, |x, y| {
                let legs = [(0.08, 0.05, 1), (0.15, 0.13, 2), (0.34, 0.33, 1), (0.39, 0.42, 2)];
                // Ears and horns.
                if shape == GIRAFFE && (away((x, y), (0.48, 0.94), (0.465, 0.985)) < 0.014) {
                    return PATCH + 2;
                }
                if inside(shape, x, y) {
                    // Four pixels or so from patch to patch.
                    let (i, j) = ((x * size).floor(), (y * size).floor());
                    let gap = (i + (j / 3.).floor() * 2.) % 4. == 0. || j % 4. == 0. && hash(i, j) > 0.4;
                    return PATCH + if y < 0.43 { 2 } else if gap || x > 0.58 { 1 } else { 0 };
                }
                if away((x, y), (0.03, 0.52), (-0.01, 0.33)) < 0.016 {
                    return PATCH + 2;
                }
                let on = legs.iter().find(|(hip, foot, _)| away((x, y), (*hip, 0.44), (*foot, 0.)) < 0.022 + (y - 0.25).max(0.) * 0.16);
                on.map_or(0, |(_, _, tone)| PATCH + tone)
            })
        };
        Savanna {
            clouds: Bank::new(w, horizon, (70., 11.), 51.3, |v| 0.1 + 0.27 * smooth(0.1, 0.55, v) - 0.2 * smooth(0.7, 1., v)),
            way,
            family: FAMILY.iter().map(|(tall, behind)| Elephant::new(size * tall, *behind)).collect(),
            giraffes: [tall * 0.34, tall * 0.29].map(|size| [GIRAFFE, LOWERING, GRAZING].map(|shape| giraffe(size, shape))),
            tall,
            tree,
            path,
            water,
            stage,
        }
    }
}

impl Savanna {
    /// Whoever stands on this row has the feet in the grass.
    fn tuck(&mut self, foot: i32) {
        let w = self.stage.canvas.width;
        for y in foot - 2..foot {
            for x in 0..w {
                let at = (y * w + x) as usize;
                if (GRASS..GRASS + 8).contains(&self.stage.back[at]) && hash(x as f64, y as f64) > 0.6 {
                    self.stage.canvas.pixels[at] = self.stage.lut[self.stage.back[at] as usize];
                }
            }
        }
    }
}

impl Scene for Savanna {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        let (tall, now, night, horizon) = (self.tall, self.stage.now, self.stage.night, self.stage.horizon);
        let (w, rows) = (self.stage.canvas.width, self.stage.canvas.height);
        let wide = w as f64;
        if night > 0. {
            for (i, light) in &self.way {
                self.stage.canvas.add(*i, light.map(|c| c * night));
            }
        }
        self.stage.meteor();

        // The sun, small at noon, and great and red where it meets the plain.
        let part = (h - 6.2) / 14.1;
        if (0. ..=1.).contains(&part) {
            let high = (part * std::f64::consts::PI).sin();
            let low = (1. - high * 1.15).max(0.);
            let r = round(mix(tall * 0.075, tall * 0.25, low.sqrt()));
            let sun = Disc {
                x: round(wide * mix(0.46, 0.8, part)), y: horizon + r / 4 - round(high.powf(if part < 0.5 { 0.9 } else { 1.15 }) * horizon as f64 * 0.88), r,
                colour: pack(mix3([255., 252., 232.], [255., mix(226., 178., smooth(17.8, 19.6, h)), mix(120., 84., smooth(17.8, 19.6, h))], low.min(0.5) * 2.)),
                reach: r + round(tall * 0.36), halo: [255., mix(210., 130., low), mix(150., 40., low)], power: 0.55, rings: None, crescent: false,
            };
            self.stage.canvas.disc(&self.stage.back, sun);
        }
        self.clouds.draw(&mut self.stage, 0.4);
        if night < 0.1 {
            let colour = self.stage.lut[HIDE as usize + 1];
            self.stage.canvas.birds(&self.stage.back, horizon - round(tall * 0.2), now, colour);
        }

        // Wind goes over the grass in waves: where one is, the tips shine.
        let Stage { canvas, back, lut, .. } = &mut self.stage;
        let across = w as usize / 4 + 2;
        let mut gusts = vec![0.; across];
        for y in horizon..rows {
            let near = (y - horizon) as f64 / (rows - horizon) as f64;
            if (y - horizon) % 2 == 0 {
                let size = 14. + near * 34.;
                for (i, gust) in gusts.iter_mut().enumerate() {
                    let x = i as f64 * 4.;
                    *gust = smooth(0.52, 0.86, noise((x - now * 15.) / size + near * 6., near * 7. + now * 0.05)) * 2.4;
                }
            }
            let line = y as usize * w as usize;
            for x in 0..w as usize {
                let cell = back[line + x];
                let k = (x & 3) as f64 / 4.;
                let up = (mix(gusts[x / 4], gusts[x / 4 + 1], k) + dither(x as i32, y)) as u8;
                if up > 0 && (GRASS..GRASS + 8).contains(&cell) {
                    canvas.pixels[line + x] = lut[(cell + up).min(GRASS + 7) as usize];
                }
            }
        }

        // Two giraffes: each eats, and looks up for a while.
        for (n, poses) in self.giraffes.iter().enumerate() {
            let t = (now + 9. + n as f64 * 13.) % 38.;
            let pose = if t > 25.5 && t < 37.5 { 2 } else { (t > 25.) as usize };
            poses[pose].draw(&mut self.stage, (wide * 0.74 + n as f64 * tall * 0.32).floor(), horizon + 3 + n as i32);
        }
        self.tuck(horizon + 4);

        // The family walks by, on and on.
        let size = tall * 0.235;
        let long = size * 7.;
        let around = wide + long;
        let head = (now * size * 0.13 + around * 0.4) % around;
        for one in self.family.iter().rev() {
            let x = round(head - one.behind * size - size * 1.3);
            let up = smooth(0.8, 0.95, (now * 0.23 + one.behind * 1.7).sin());
            for j in 0..3 {
                for i in x - j..x + round(one.size) - j {
                    let at = ((self.path + j) * w + i) as usize;
                    if i >= 0 && i < w && self.stage.back[at] >= GRASS && self.stage.back[at] < GRASS + 8 && hash((i - x) as f64, j as f64) > 0.25 + j as f64 * 0.2 {
                        self.stage.canvas.pixels[at] = self.stage.lut[GRASS as usize + 1];
                    }
                }
            }
            one.draw(&mut self.stage, x, self.path, up);
        }
        self.tuck(self.path);

        // The sky in the water, and who stands at it, upside down.
        let Stage { canvas, back, lut, .. } = &mut self.stage;
        for (d, (from, to)) in self.water.iter().enumerate() {
            let y = self.path + 2 + d as i32;
            let sky = hex_of(lut[(44 - d as i32 * 40 / self.water.len() as i32) as usize]);
            for x in (*from).max(0)..(*to).min(w) {
                if back[(y * w + x) as usize] != MUD {
                    continue;
                }
                let wave = ((d as f64 * 1.9 + now * 1.1).sin() * (0.4 + d as f64 * 0.05)) as i32;
                let over = (self.path - 1 - d as i32 * 2).max(0) * w + (x + wave).clamp(0, w - 1);
                let glint = noise((x + d as i32 * 9) as f64 / 7., d as f64 * 2.3 + now * 0.35) > 0.8;
                let seen = mix3(sky, hex_of(canvas.pixels[over as usize]), if glint { 0.1 } else { 0.5 });
                canvas.pixels[(y * w + x) as usize] = pack(seen.map(|c| c * if glint { 1.2 } else { 0.94 }));
            }
        }

        // Tall grass in front bows to the same wind.
        for i in 0..w * 2 / 3 {
            let n = i as f64;
            let x = hash(n, 50.) * wide;
            let side = ((x - wide * 0.5) / wide).abs() * 2.;
            let long = tall * (0.07 + 0.1 * hash(n, 51.)) * (0.6 + side * 0.9) * (0.5 + noise(x / 26., 8.));
            let foot = rows as f64 - hash(n, 52.) * LIFT as f64 * 0.7;
            let lean = (noise((x - now * 15.) / 48., 2.) - 0.2) * long * 0.7 + (now * 1.6 + n).sin() * 0.6;
            for j in 0..round(long) + 4 {
                let k = j as f64 / long;
                let colour = lut[STALK as usize + (k > 0.4) as usize + (k > 0.75) as usize];
                canvas.put(x + lean * k * k, foot - j as f64, colour);
            }
        }

        if night > 0.1 {
            for i in 0..22 {
                let i = i as f64;
                let on = (now * 0.9 + hash(i, 70.) * 9.).sin().max(0.);
                let x = hash(i, 71.) * wide + (now * 0.4 + i).sin() * 8.;
                let y = horizon as f64 + tall * (0.02 + hash(i, 72.) * 0.3) + (now * 0.6 + i * 2.).sin() * 4.;
                self.stage.canvas.glow(x, y, 4, [210., 230., 90.], on * night);
            }
            // Someone in the grass looks this way, now and then, and from another place each time.
            let (turn, t) = ((now / 17.).floor(), now % 17.);
            let shine = smooth(3., 4., t) * (1. - smooth(9., 10., t)) * if (6.4..6.6).contains(&t) { 0. } else { 1. } * night;
            let x = self.tree as f64 + tall * (0.35 + hash(turn, 75.) * 0.45);
            let y = self.path as f64 + tall * 0.07;
            for side in [0., 3.] {
                self.stage.canvas.glow(x + side, y, 2, [255., 150., 60.], shine);
            }
        }
    }
}

fn hex_of(pixel: u32) -> Rgb {
    let c = pixel.to_le_bytes();
    [c[0] as f64, c[1] as f64, c[2] as f64]
}
