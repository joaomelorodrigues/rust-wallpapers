//! The Sakai katana in the pampas grass, and the wind that goes through it. After Ghost of Tsushima; drawn from scratch.

use crate::art::*;
use crate::stage::*;
use std::f64::consts::PI;

const NIGHT: Key = Key {
    hour: 0., sky: [0x050e22, 0x091a36, 0x0e2c4e, 0x184468, 0x2c6684], far: 0x255a78, near: 0x07131f,
    cloud: [0x12304e, 0x2a5674], light: [0.27, 0.41, 0.58],
};
const NOON: Key = Key {
    hour: 9.5, sky: [0x2874bc, 0x3f90cc, 0x68b0dc, 0x9ed0e8, 0xdcecea], far: 0xb0d2e2, near: 0x24484c,
    cloud: [0xb8dcec, 0xf8fcfa], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key {
        hour: 7.2, sky: [0x40589c, 0x7a70b0, 0xc884ac, 0xf4a49c, 0xffdcb0], far: 0xecb4ae, near: 0x3a3258,
        cloud: [0xc07ca4, 0xffc8b4], light: [1., 0.8, 0.82],
    },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key {
        hour: 18.2, sky: [0x8a5c70, 0xc06c54, 0xec8c3c, 0xffb448, 0xffe494], far: 0xf6b464, near: 0x4c2420,
        cloud: [0xe07a48, 0xffce78], light: [1.06, 0.8, 0.6],
    },
    Key {
        hour: 19.8, sky: [0x261c4a, 0x56285c, 0x9c3658, 0xdc5650, 0xffa070], far: 0xb84c5c, near: 0x220f28,
        cloud: [0x78305c, 0xf07058], light: [0.72, 0.44, 0.5],
    },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];

const PAINTS: [Paint; 53] = [
    // Mist, and two rows of mountains over the sea.
    Paint::Depth(1.), Paint::Depth(0.84), Paint::Depth(0.7),
    // The sea, and light on it.
    Paint::Lit(0x4c9cc0, 0.4), Paint::Lit(0x3484b0, 0.3), Paint::Lit(0x20689c, 0.2), Paint::Lit(0xffffff, 0.),
    // The headland: rock in light and in shade, woods.
    Paint::Lit(0xf0e8d4, 0.36), Paint::Lit(0xb8b4ac, 0.36), Paint::Lit(0x7c8890, 0.36), Paint::Lit(0x4c8064, 0.36), Paint::Lit(0x2c5c54, 0.34),
    // Hills this side of the water, with their pines.
    Paint::Lit(0x5c8c50, 0.2), Paint::Lit(0x3c6c48, 0.16), Paint::Lit(0x24503c, 0.12), Paint::Lit(0x163a30, 0.08),
    // Ginkgos.
    Paint::Lamp(0xffe45c, 0xb87c3c), Paint::Lamp(0xf8c02c, 0x945834), Paint::Lamp(0xd89018, 0x643c30), Paint::Lamp(0x9c5c14, 0x34282c),
    // Grass, from its light to its depth.
    Paint::Lit(0xf0e4c0, 0.), Paint::Lit(0xd0b478, 0.), Paint::Lit(0x9c8444, 0.), Paint::Lit(0x6c6432, 0.), Paint::Lit(0x444a28, 0.),
    // Plumes.
    Paint::Lit(0xfffff8, 0.), Paint::Lit(0xf8f0dc, 0.), Paint::Lit(0xe4d4b4, 0.), Paint::Lit(0xbca47c, 0.),
    // Maple leaves, and its bark.
    Paint::Lamp(0xff7038, 0xb83c30), Paint::Lamp(0xf03c24, 0x8c2830), Paint::Lamp(0xcc1c1c, 0x641c30), Paint::Lamp(0x981018, 0x401428), Paint::Lamp(0x600a18, 0x240c1e),
    Paint::Lamp(0x7c5448, 0x4c3438), Paint::Lamp(0x4c2c2c, 0x281c28), Paint::Lamp(0x2c181c, 0x120e1a),
    // Lacquer.
    Paint::Lamp(0xec4c28, 0x8c3430), Paint::Lamp(0xb42820, 0x541c28), Paint::Lamp(0x38282c, 0x14121c),
    // Steel: the edge, the side, the ridge, the back, and the line round it.
    Paint::Lamp(0xffffff, 0xe4f4ff), Paint::Lamp(0x9cb0bc, 0x6488a4), Paint::Lamp(0xd4e0e4, 0x9cc0d8), Paint::Lamp(0x48586a, 0x28445c), Paint::Lamp(0x1c2430, 0x081018),
    // Brass, and the cord of the grip.
    Paint::Lamp(0xffd870, 0xc4985c), Paint::Lamp(0xb07c2c, 0x64482c), Paint::Lamp(0xf4f0e4, 0xb4c4d0), Paint::Lamp(0xbcb4a8, 0x647c90),
    // Stone, and the lamp in it.
    Paint::Lamp(0xa0a09c, 0x506070), Paint::Lamp(0x5c6064, 0x202c3c), Paint::Lamp(0x40444c, 0xffe08c), Paint::Lamp(0x40444c, 0xff9c44),
];
const MIST: u8 = PAINT;
const SEA: u8 = PAINT + 3;
const ROCK: u8 = PAINT + 7;
const HILL: u8 = PAINT + 12;
const GINKGO: u8 = PAINT + 16;
const GRASS: u8 = PAINT + 20;
const PLUME: u8 = PAINT + 25;
const LEAF: u8 = PAINT + 29;
const BARK: u8 = PAINT + 34;
const LACQUER: u8 = PAINT + 37;
const STEEL: u8 = PAINT + 40;
const BRASS: u8 = PAINT + 45;
const CORD: u8 = PAINT + 47;
const STONE: u8 = PAINT + 49;
/// A fox, the one that finds you in the grass.
const FOX: [&[&str]; 2] = [&["#......#.", "##....##.", ".######.", "##wwww##", ".##ww##.", ".#....#."], &["#......#.", "##....##.", ".######.", "##wwww##", ".##ww.#.", ".#....#."]];

// The sword is measured in thousandths of its length, from the pommel down, on the one Jin holds in PlayStation's
// picture of the game: the guard at 270, 98 wide, and the grip 39.
const GUARD: f64 = 270.;
/// Where it goes into the ground.
const SUNK: f64 = 915.;
/// How far the middle stands off a straight line from end to end: more than in the picture, where the sword
/// is seen at a slant, or the curve is lost in so few pixels.
const BOW: f64 = 36.;

/// How far its middle is to the right of the foot: the arc, and a slight lean.
fn arc(y: f64) -> f64 {
    let at = |y: f64| -BOW * (1. - ((y - 500.) / 500.).powi(2)) + (SUNK - y) * 0.05;
    at(y) - at(SUNK)
}

/// The colour number at a point of the sword, as if it were straight; 0 is none. Its edge looks left,
/// and the cord goes round the grip once in each `turn`.
fn sword(x: f64, y: f64, turn: f64) -> u8 {
    let far = (x / 49.).hypot((y - GUARD) / 13.);
    // The guard is round, and seen a little from above.
    if far < 1. {
        return if y < GUARD && far > 0.72 { STEEL + 1 } else if (x / 26.).hypot((y - GUARD) / 7.) < 1. { BRASS + 1 } else { STEEL + 3 };
    }
    if (x / 49.).hypot((y - GUARD - 7.) / 13.) < 1. {
        return STEEL + 4;
    }
    match y {
        // The cap, the cord over the dark skin of the grip, and the collar.
        0. ..22. if x.abs() < 19. - (8. - y).max(0.) => if x < -6. && y > 5. { STEEL + 1 } else { STEEL + 4 },
        22. ..240. if x.abs() < 20. => {
            let (across, down) = (x.abs() / 20., ((y - 22.) / turn).fract() * 2. - 1.);
            let gap = across * 0.95 + down.abs() < 0.68 || (1. - across) * 1.3 + 1. - down.abs() < 0.5;
            if gap { STEEL + 4 } else if x < 6. { CORD } else { CORD + 1 }
        }
        240. ..262. if x.abs() < 20. => if y > 255. { BRASS } else if x < -6. { STEEL + 1 } else { STEEL + 4 },
        282. ..316. if x.abs() < 17. => if x < 4. { BRASS } else { BRASS + 1 },
        316. ..1000. => {
            // It gets narrower on its way, and turns to the point at the end.
            let half = 15.5 - (y - 316.) * 0.004;
            let point = ((y - 945.) / 55.).max(0.);
            let edge = -half + point * point * half * 2.;
            if x < edge || x > half {
                return 0;
            }
            // The temper line goes in waves, never twice the same.
            let wave = (y / 9.).sin() * 6. + (y / 23. + 1.).sin() * 3.;
            match (x + half) / (half * 2.) {
                k if k < 0.34 + wave / 40. => STEEL,
                k if k < 0.62 => STEEL + 1,
                k if k < 0.74 => STEEL + 2,
                _ => STEEL + 3,
            }
        }
        _ => 0,
    }
}

fn shade(v: f64, steps: u8, x: i32, y: i32) -> u8 {
    (v * steps as f64 + (dither(x, y) - 0.5) * 0.6).floor().clamp(0., steps as f64 - 1.) as u8
}

/// A mass of leaves, light on its left and its top; `cell` is the first of its `steps` colours.
fn leaves(stage: &mut Stage, (x, y): (f64, f64), (rx, ry): (f64, f64), cell: u8, steps: u8, seed: f64) {
    for py in round(y - ry * 1.3)..=round(y + ry * 1.3) {
        for px in round(x - rx * 1.2)..=round(x + rx * 1.2) {
            let (u, v) = ((px as f64 - x) / rx, (py as f64 - y) / ry);
            // Flat below, round above, and never a clean line.
            let clump = noise(px as f64 / 3.4 + seed, py as f64 / 2.3) - 0.5;
            let leaf = hash((px + py / 2 % 2) as f64 / 2., (py / 2) as f64 + seed) - 0.5;
            let deep = 1. - u * u - v * v * if v > 0. { 1.7 } else { 1. } + clump * 0.8 + leaf * 0.3;
            if deep > 0. {
                let k = 0.45 + v * 0.36 + u * 0.12 + clump * 0.8 + leaf * 0.24 + (1. - deep).max(0.) * 0.06;
                stage.set(px, py, cell + shade(k, steps, px, py));
            }
        }
    }
}

/// Bark along a line of points, from one thickness to another.
fn limb(stage: &mut Stage, points: &[(f64, f64)], from: f64, to: f64) {
    let parts = (points.len() - 1) as f64;
    let count = (points.windows(2).map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1)).sum::<f64>() * 1.5).max(2.);
    for n in steps(0., count) {
        let at = (n / count * parts).min(parts - 1e-6);
        let (i, k) = (at as usize, at.fract());
        // Through the points on a smooth line, not from corner to corner.
        let p = |j: i32| points[(i as i32 + j).clamp(0, parts as i32) as usize];
        let curve = |a: f64, b: f64, c: f64, d: f64| 0.5 * (2. * b + (c - a) * k + (2. * a - 5. * b + 4. * c - d) * k * k + (3. * b - a - 3. * c + d) * k * k * k);
        let (a, b, c, d) = (p(-1), p(0), p(1), p(2));
        let (x, y) = (curve(a.0, b.0, c.0, d.0), curve(a.1, b.1, c.1, d.1));
        let half = mix(from, to, (n / count).sqrt()) * 0.5;
        for px in round(x - half)..=round(x + half) {
            let u = (px as f64 - x) / half.max(0.5);
            let grain = noise(px as f64 / 2., y / 6.) - 0.5;
            stage.set(px, round(y), BARK + shade(0.5 + u * 0.4 + grain * 0.5, 3, px, round(y)));
        }
    }
}

/// One stalk of pampas grass: where it stands, how tall it is, and its place in the wind.
struct Stalk {
    x: f64,
    y: i32,
    tall: f64,
    /// The colour of its plume.
    tone: u8,
    /// How long the waves are where it stands, and how far into them it is.
    long: f64,
    late: f64,
}

pub struct Katana {
    stage: Stage,
    clouds: Streaks,
    stalks: Vec<Stalk>,
    /// The first stalk that is nearer than the sword.
    nearer: usize,
    /// Sword, trunk and lantern, over the grass behind them.
    front: Vec<usize>,
    /// Leaves on the tree that the wind turns to the light, each with its place in the wind.
    turning: Vec<(usize, f64)>,
    sea: (i32, i32),
    lantern: (f64, f64),
    floor: f64,
}

impl Katana {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        // What is in the middle keeps its shape on a narrow or a very wide screen.
        let unit = wide.min(floor * 1.72);
        let mid = |x: f64| wide * 0.5 + x * unit;
        let grown = floor.min(unit * 1.02);
        let stand = floor * 0.9;
        let level = stand - grown * 0.33;
        let mut stage = Stage::new(w, h, round(level), &KEYS, &PAINTS);
        let line = |x: f64, long: f64, seed: f64| {
            let at = |fine: f64| noise(x / unit / long * fine + 50., seed);
            at(1.) * 0.7 + at(3.1) * 0.22 + at(9.) * 0.08
        };

        // Mountains far over the water.
        for (cell, high, long, seed) in [(MIST + 1, 0.2, 0.2, 3.), (MIST + 2, 0.12, 0.13, 8.)] {
            for x in 0..w {
                let away = ((x as f64 - mid(-0.05)) / unit).abs();
                let top = level - line(x as f64, long, seed) * grown * high * (0.35 + smooth(0.05, 0.45, away));
                for y in round(top)..=round(level) {
                    let mist = smooth(level - grown * 0.07, level, y as f64);
                    stage.set(x, y, if mist > dither(x, y) { MIST } else { cell });
                }
            }
        }
        // The sea.
        let shore = level + grown * 0.13;
        for y in round(level)..h {
            let near = (y as f64 - level) / (shore - level);
            for x in 0..w {
                let wave = noise(x as f64 / (6. + near * 14.), y as f64 * 0.9) - 0.5;
                stage.set(x, y, SEA + shade(near * 0.8 + wave * 0.5, 3, x, y));
            }
        }
        // A headland on the right, that falls to the water, and woods on it.
        for x in round(mid(0.045))..w {
            let u = (x as f64 - mid(0.045)) / unit;
            let top = level + grown * 0.02 - grown * (0.09 * smooth(0., 0.05, u) + 0.05 * smooth(0.1, 0.22, u) + 0.03 * noise(u * 30., 2.));
            let foot = level + grown * (0.035 + 0.02 * u);
            let green = top + grown * (0.012 + 0.06 * smooth(0.1, 0.3, u) + 0.03 * noise(u * 40., 4.));
            for y in round(top)..=round(foot) {
                let rock = noise(u * 160. + y as f64 * 0.1, y as f64 / 9.);
                let wood = 3 + (noise(u * 200., y as f64 / 2.) > 0.45) as u8;
                stage.set(x, y, ROCK + if (y as f64) < green { wood } else { shade(rock * 0.9 + (y as f64 - green) / grown, 3, x, y) });
            }
        }
        // Hills this side of the water.
        let hill = |x: f64| {
            let u = (x - mid(0.)) / unit;
            level + grown * (0.1 - 0.13 * smooth(-0.1, -0.5, u) - 0.1 * smooth(0.12, 0.5, u) - 0.03 * line(x, 0.1, 5.))
        };
        for x in 0..w {
            let top = hill(x as f64);
            for y in round(top)..h {
                let v = (y as f64 - top) / grown * 5. + (noise(x as f64 / 9., y as f64 / 3.) - 0.5) * 0.9;
                stage.set(x, y, HILL + shade(v, 3, x, y));
            }
        }
        for i in 0..round(wide / grown * 26.) {
            let x = i as f64 / 26. * grown + (hash(i as f64, 5.) - 0.5) * 9.;
            let tall = grown * (0.035 + 0.045 * hash(i as f64, 6.));
            if noise(x / unit * 9., 12.) > 0.42 && (x - mid(0.)).abs() > unit * 0.13 {
                stage.pine(round(x), round(hill(x) + tall * 0.2 + grown * 0.02), round(tall), HILL + 3);
            }
        }

        // The crest of the field, and ginkgos behind it.
        let crest = |x: f64| {
            let u = (x - mid(0.)) / unit;
            stand - grown * (0.2 + 0.05 * smooth(0.08, 0.45, u) + 0.025 * smooth(-0.1, -0.4, u) + 0.014 * (u * 11. + 1.).sin())
        };
        for i in 0..round(wide / grown * 9.) {
            let n = i as f64;
            let x = (n + hash(n, 20.) * 0.7) / 9. * grown;
            let u = (x - mid(0.)) / unit;
            let size = grown * (0.035 + 0.035 * hash(n, 21.)) * smooth(0.1, 0.24, u.abs());
            if size > 3. && !(-0.42..-0.16).contains(&u) {
                leaves(&mut stage, (x, crest(x) - size * 0.7), (size * 1.2, size), GINKGO, 4, n);
            }
        }

        // The gate.
        let (gx, tall) = (mid(-0.29).max(grown * 0.13), grown * 0.24);
        let foot = crest(gx - tall * 0.4).max(crest(gx + tall * 0.4)) + grown * 0.03;
        for j in 0..round(tall) {
            let (y, k) = (round(foot) - j, j as f64 / tall);
            let post = (tall * 0.034).max(1.);
            // Posts lean in a little; at their feet they are black.
            for side in [-1., 1.] {
                let x = gx + side * tall * (0.4 - 0.045 * k);
                for px in round(x - post)..=round(x + post - 0.5) {
                    stage.set(px, y, if k < 0.17 { LACQUER + 2 } else { LACQUER + (px as f64 > x) as u8 });
                }
            }
        }
        for x in round(gx - tall * 0.64)..=round(gx + tall * 0.64) {
            let u = (x as f64 - gx) / tall;
            // The top beams rise to their ends.
            let up = (u / 0.64).powi(2) * tall * 0.07;
            for (from, to, reach, cell) in [(0.67, 0.75, 0.48, 1), (0.89, 0.96, 0.58, 0), (0.96, 1.04, 0.64, 2)] {
                if u.abs() <= reach {
                    let up = if from < 0.8 { 0. } else { up };
                    let top = round(foot - tall * to - up);
                    for y in top..round(foot - tall * from - up).max(top + 1) {
                        stage.set(x, y, LACQUER + cell);
                    }
                }
            }
            if u.abs() < 0.035 {
                stage.rect(x, round(foot - tall * 0.89), 1, round(tall * 0.14), LACQUER + 1);
            }
        }

        // It lies in shade behind the blade, or the white of the edge is lost in it.
        let shadow = |x: i32, y: i32| {
            let (u, v) = ((x as f64 - mid(0.01)) / grown, (y as f64 - stand + grown * 0.06) / grown);
            smooth(1., 0.35, (u / 0.12).hypot(v / 0.15) + (noise(x as f64 / 9., y as f64 / 5.) - 0.5) * 0.7) * 0.42
        };
        // The field, long streaks of light and shade under the plumes.
        for x in 0..w {
            for y in round(crest(x as f64))..h {
                let near = (y as f64 - level) / (h as f64 - level);
                let streak = fractal(x as f64 / (12. + near * 50.) + 7., y as f64 / (1.5 + near * 7.));
                let blade = hash((x + y / 3) as f64, (y / round(2. + near * 6.)) as f64);
                stage.set(x, y, GRASS + shade(near * 0.75 + (streak - 0.5) * 0.7 + (blade - 0.5) * 0.4 + shadow(x, y), 5, x, y));
            }
        }

        // The maple. Its trunk turns twice on its way up, and its boughs lie in flat layers.
        let (tx, ty) = (mid(0.) + (unit * 0.335).max(grown * 0.4), stand + grown * 0.02);
        let at = |(x, y): (f64, f64)| (tx + x * grown, ty - y * grown);
        let way = |points: &[(f64, f64)]| points.iter().map(|p| at(*p)).collect::<Vec<_>>();
        for (i, (x, y, rx, ry)) in [
            (0.5, 0.8, 0.13, 0.05), (0.54, 0.62, 0.12, 0.04), (0.12, 0.86, 0.3, 0.12), (0.32, 0.72, 0.22, 0.12),
            (-0.12, 0.8, 0.2, 0.08), (0.3, 0.52, 0.22, 0.08), (0.02, 0.6, 0.2, 0.07),
        ].into_iter().enumerate() {
            leaves(&mut stage, at((x, y)), (rx * grown, ry * grown), LEAF + 2, 3, i as f64 * 7. + 60.);
        }
        limb(&mut stage, &way(&[(0.02, -0.03), (0.0, 0.05), (-0.05, 0.16), (-0.03, 0.25), (0.03, 0.33), (0.02, 0.42)]), grown * 0.085, grown * 0.05);
        limb(&mut stage, &way(&[(0.02, 0.36), (-0.05, 0.44), (-0.14, 0.48), (-0.25, 0.49), (-0.33, 0.52)]), grown * 0.05, grown * 0.008);
        limb(&mut stage, &way(&[(0.02, 0.4), (0.0, 0.5), (0.06, 0.57), (0.15, 0.6), (0.2, 0.68)]), grown * 0.045, grown * 0.012);
        limb(&mut stage, &way(&[(0.03, 0.32), (0.09, 0.38), (0.18, 0.4), (0.28, 0.46)]), grown * 0.04, grown * 0.01);
        limb(&mut stage, &way(&[(0.01, 0.5), (-0.06, 0.6), (-0.1, 0.7), (-0.18, 0.76)]), grown * 0.028, grown * 0.008);
        for (i, (x, y, rx, ry)) in [
            (0.16, 0.95, 0.24, 0.08), (-0.08, 0.89, 0.19, 0.065), (0.36, 0.84, 0.17, 0.08), (-0.22, 0.79, 0.16, 0.05), (0.1, 0.77, 0.19, 0.06), (0.32, 0.65, 0.18, 0.06),
            (-0.13, 0.68, 0.15, 0.045), (-0.29, 0.62, 0.13, 0.04), (0.14, 0.63, 0.12, 0.04), (0.33, 0.48, 0.16, 0.05),
            (-0.35, 0.52, 0.1, 0.032), (-0.18, 0.54, 0.11, 0.035), (0.19, 0.47, 0.09, 0.03),
        ].into_iter().enumerate() {
            leaves(&mut stage, at((x, y)), (rx * grown, ry * grown), LEAF, 5, i as f64 * 11. + 90.);
        }

        // A lantern of stone beneath it.
        let lantern = (round(mid(0.19)), round(stand + grown * 0.01));
        let k = grown / 230.;
        for (from, to, half, cell) in [
            (0., 13., 2.4, 0), (13., 16., 5.4, 0), (16., 23., 3.6, 2), (23., 25., 9., 1), (25., 27., 7., 0), (27., 29., 4., 0), (29., 33., 1.4, 1),
        ] {
            let half = round(half * k).max(1);
            for y in round(from * k)..round(to * k).max(round(from * k) + 1) {
                for x in -half..=half {
                    let lit = if cell == 2 { if x.abs() == half { 1 } else { 2 + (x.abs() * 2 > half) as u8 } } else { (cell == 1 || x > half / 3) as u8 };
                    stage.set(lantern.0 + x, lantern.1 - y, STONE + lit);
                }
            }
        }

        // The sword.
        let foot = (w / 2, round(stand));
        let size = SUNK / (floor.min(unit * 1.22) * 0.79);
        let turn = round(23. / size).max(3) as f64 * size;
        let half = round(60. / size);
        for y in 0..round(1000. / size).min(h) {
            // Whole pixels to the side, or the lines along the blade break up.
            let side = round(arc((y as f64 + 0.5) * size) / size);
            for x in -half..=half {
                let cell = most((x as f64 - 0.5) * size, y as f64 * size, size, |x, y| sword(x, y, turn));
                if cell != 0 {
                    stage.set(foot.0 + side + x, foot.1 - round(SUNK / size) + y, cell);
                }
            }
        }

        let front = (0..stage.back.len()).filter(|i| stage.back[*i] >= BARK && *i as i32 / w > round(level)).collect();
        let turning = (0..stage.back.len()).filter(|i| (LEAF + 1..LEAF + 4).contains(&stage.back[*i])).filter_map(|i| {
            let (x, y) = ((i as i32 % w) as f64, (i as i32 / w) as f64);
            (hash(x, y) < 0.3).then(|| (i, x / 34. + y / 50. + hash(x, y + 9.) * 0.8))
        }).collect();

        // Stalks from the crest to the last row, bigger and farther apart as they come near.
        let mut stalks = vec![];
        let mut y = stand - grown * 0.27;
        while y < h as f64 + grown * 0.08 {
            let near = ((y - stand) / grown + 0.27) / 0.4;
            let tall = grown * (0.014 + 0.085 * near);
            for i in 0..=round(wide / tall / 0.5) {
                let n = i as f64;
                let x = (n + hash(n, y) * 0.9) * tall * 0.5;
                let y = round(y + (hash(n, y + 5.) - 0.5) * tall * 0.3);
                // They stand in drifts, with grass to be seen in between.
                if (y as f64) < crest(x) || noise(x / tall / 3., y as f64 / tall / 1.2) < 0.34 || shadow(round(x), y) > 0.06 + hash(n, y as f64 + 6.) * 0.3 {
                    continue;
                }
                let tall = tall * (0.75 + 0.5 * hash(n, y as f64 + 7.));
                let tone = (hash(n, y as f64 + 8.) * 1.6 + near * 0.5) as u8;
                stalks.push(Stalk { x, y, tall, tone, long: 1. / (grown * (0.1 + 0.16 * near)), late: y as f64 / tall * 0.3 + hash(n, 3.) * 0.7 });
            }
            y += tall * 0.36;
        }
        stalks.sort_by_key(|s| s.y);
        let nearer = stalks.iter().position(|s| s.y > foot.1).unwrap_or(stalks.len());
        let sea = (round(level) + 1, round(shore));
        Katana { stage, clouds: streaks(), stalks, nearer, front, turning, sea, lantern: (lantern.0 as f64, lantern.1 as f64 - 19.5 * k), floor }
    }
}

/// Draws stalks as the wind has them; it comes from the right.
fn sway(canvas: &mut Canvas, lut: &[u32], stalks: &[Stalk], now: f64) {
    let (w, h) = (canvas.width, canvas.height);
    let mut run = |from: f64, to: f64, y: i32, cell: u8| {
        let (from, to) = (round(from).max(0), round(to).min(w - 1));
        if from <= to && y >= 0 && y < h {
            let row = (y * w) as usize;
            canvas.pixels[row + from as usize..=row + to as usize].fill(lut[cell as usize]);
        }
    };
    for s in stalks {
        let at = s.x * s.long + s.late;
        let gust = clamp(0.45 + (at + now * 1.1).sin() * 0.4 + (at * 2.3 + now * 1.9).sin() * 0.15);
        let bend = s.tall * (0.06 + 0.24 * gust);
        let rows = round(s.tall * (0.55 - 0.1 * gust)).max(1);
        for j in 0..rows {
            let k = j as f64 / rows as f64;
            let x = s.x - bend * k * k;
            run(x, x, s.y - j, GRASS + 3 - (k > 0.5) as u8);
        }
        // Bowed down, a plume shows its light side.
        let tone = PLUME + (s.tone + 1).saturating_sub(round(gust * 1.7) as u8).min(2);
        let (mut x, mut y) = (s.x - bend, (s.y - rows) as f64);
        let count = round(s.tall * 0.6).max(2);
        for j in 0..count {
            let k = j as f64 / count as f64;
            // Its way goes from up to over, and in a gust down again at the end.
            let way = 0.3 + gust * 0.65 + k * (0.35 + gust * 0.6);
            let thick = s.tall * 0.17 * (k * 6. + 0.3).min(1.) * (1. - k * 0.8);
            // Hairs hang on the far side of the wind, no two alike.
            let hair = hash(j as f64, s.x) * thick * 0.9;
            run(x - thick * 0.5 - hair, x + thick * 0.5, round(y), tone);
            if thick > 1.6 {
                run(x - thick * 0.4 + 1., x + thick * 0.5, round(y) + 1, tone + 1);
            }
            x -= way.sin();
            y -= way.cos();
        }
    }
}

impl Scene for Katana {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        let Stage { canvas, back, lut, now, night, lamps, horizon, .. } = &mut self.stage;
        let (now, night, lamps, horizon) = (*now, *night, *lamps, *horizon);
        let (wide, floor, deep) = (canvas.width as f64, self.floor, horizon as f64);

        // Sun and moon stay on the side of the sea, left of the sword.
        let mut light = None;
        let part = (h - 6.2) / 14.;
        if (0. ..=1.).contains(&part) {
            let up = (part * PI).sin();
            let (x, y) = (wide * mix(0.2, 0.4, part), deep * (1. - up.powf(1.25) * 0.8));
            canvas.disc(back, Disc {
                x: round(x), y: round(y), r: round(floor * mix(0.06, 0.036, up)), colour: pack(mix3([255., 236., 176.], [255., 255., 244.], up)),
                reach: round(floor * 0.42), halo: mix3([210., 110., 40.], [110., 100., 70.], up), power: 0.75, rings: None, crescent: false,
            });
            light = Some((x, 1.));
        }
        let part = (h + 24. - 19.8) % 24. / 9.4;
        if part <= 1. {
            let (x, y) = (wide * mix(0.12, 0.42, part), deep * (1. - (part * PI).sin() * 0.72));
            canvas.disc(back, Disc {
                x: round(x), y: round(y), r: round(floor * 0.042), colour: pack([240., 244., 232.]),
                reach: round(floor * 0.36), halo: [70., 120., 150.], power: 0.6 * night, rings: None, crescent: false,
            });
            light = Some((x, night));
        }
        canvas.drift(&self.clouds, back, horizon, now, [lut[CLOUD as usize + 4], lut[CLOUD as usize + 1]]);

        // Their light on the water, in short lines that come and go.
        if let Some((x, power)) = light {
            for y in self.sea.0..self.sea.1 {
                let near = (y - self.sea.0) as f64;
                for i in 0..7 {
                    let n = i as f64;
                    let v = (now * (0.5 + hash(n, y as f64)) + hash(n, y as f64 + 40.) * 6.3).sin();
                    let from = round(x + (hash(n, y as f64 + 80.) - 0.5) * (floor * 0.05 + near * 3.));
                    for px in from..from + round(v * (2. + near * 0.3) * power) {
                        let at = (y * canvas.width + px) as usize;
                        if px >= 0 && px < canvas.width && (SEA..SEA + 3).contains(&back[at]) {
                            canvas.pixels[at] = lut[SEA as usize + 3];
                        }
                    }
                }
            }
        }

        // Wind in the tree: leaves turn to the light as it passes.
        for (i, late) in &self.turning {
            if (late + now * 1.1).sin() > 0.45 {
                canvas.pixels[*i] = lut[back[*i] as usize - 1];
            }
        }

        sway(canvas, lut, &self.stalks[..self.nearer], now);
        for i in &self.front {
            canvas.pixels[*i] = lut[back[*i] as usize];
        }
        let breath = 0.9 + 0.1 * (now * 1.3).sin();
        canvas.glow(self.lantern.0, self.lantern.1, round(floor * 0.2), [150., 80., 24.], lamps * 0.75 * breath);
        sway(canvas, lut, &self.stalks[self.nearer..], now);

        // Leaves on the wind: many far off, a few close by, most of them in two long streams.
        let k = floor / 294.;
        for i in 0..round(wide * floor / 900.) {
            let n = i as f64;
            let near = hash(n, 30.).powi(3);
            let span = wide + 40.;
            let speed = (34. + near * 60. + hash(n, 31.) * 12.) * k;
            let x = wide + 20. - (hash(n, 32.) * span + now * speed) % span;
            let turn = now * (0.7 + hash(n, 33.) * 0.8) + n;
            let u = x / floor;
            let (start, spread) = [(0.34, 0.16), (0.72, 0.14), (0.5, 0.9)][i as usize % 3];
            let y = floor * (start + (u * 3.4 + start * 9. - now * 0.12).sin() * 0.07 - u * 0.05 + (hash(n, 34.) - 0.5) * spread) + turn.sin() * (3. + near * 10.) * k;
            let colour = lut[if i % 6 == 0 { GINKGO + 1 } else { LEAF + (hash(n, 35.) * 3.) as u8 } as usize];
            // It tumbles: flat, on edge, and flat again.
            let rows: &[&[u8]] = match (((turn * 2.2).sin() * 1.5 + 1.5) as u8, round((near * 3. + 0.75) * k.max(0.7))) {
                (_, ..=0) => &[b"#"],
                (0, 1) => &[b"##"],
                (1, 1) => &[b"# ", b" #"],
                (_, 1) => &[b"##", b" #"],
                (0, 2) => &[b"# # ", b" ###", b"### ", b" #  "],
                (1, 2) => &[b"  # ", b"### ", b" ## "],
                (_, 2) => &[b"##  ", b" ###"],
                (0, _) => &[b"   #   ", b"#  # # ", b" ##### ", b"  #### ", b" ##### ", b"#  # # ", b"    #  "],
                (1, _) => &[b"    # ", b"# ### ", b" #### ", b"  ### ", b"  #   "],
                (_, _) => &[b"##   ", b" ####", b"  ## "],
            };
            for (j, row) in rows.iter().enumerate() {
                for (i, c) in row.iter().enumerate() {
                    if *c == b'#' {
                        canvas.put(x + i as f64, y + j as f64, colour);
                    }
                }
            }
        }

        // A fox comes through the pampas, looks, and is gone.
        let t = now % 29.;
        if t < 11. {
            let k = (floor / 180.).clamp(1.3, 2.2);
            let x = wide * 0.1 + t / 11. * wide * 0.26;
            let y = floor * 0.84 - (t * 5.).sin().abs() * 3. * k;
            let fur = pack(mix3([230., 120., 42.], [140., 78., 48.], night));
            let chest = pack(mix3([244., 228., 196.], [168., 150., 128.], night));
            for (j, row) in FOX[(t * 5.) as usize & 1].iter().enumerate() {
                for (i, c) in row.bytes().enumerate() {
                    if c == b'.' {
                        continue;
                    }
                    let colour = if c == b'w' { chest } else { fur };
                    for a in 0..round(k) {
                        for b in 0..round(k) {
                            canvas.put(x + i as f64 * k + a as f64, y + j as f64 * k + b as f64, colour);
                        }
                    }
                }
            }
        }
    }
}
