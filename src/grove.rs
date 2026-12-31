//! An old sword in the heart of a forest, under rays of light. After The Legend of Zelda: Breath of
//! the Wild; drawn from scratch.

use crate::art::*;
use crate::stage::*;

// No sky is seen from in here.
const NIGHT: Key = Key {
    hour: 0., sky: [0; 5], far: 0x1e586e, near: 0x04101a,
    cloud: [0; 2], light: [0.2, 0.36, 0.5],
};
const NOON: Key = Key {
    hour: 9.5, sky: [0; 5], far: 0x7ce8c0, near: 0x08382c,
    cloud: [0; 2], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key { hour: 7., sky: [0; 5], far: 0xc4d898, near: 0x103430, light: [1., 0.86, 0.72], ..NIGHT },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key { hour: 18.2, sky: [0; 5], far: 0xe8b464, near: 0x20301e, light: [1.06, 0.8, 0.52], ..NIGHT },
    Key { hour: 19.8, sky: [0; 5], far: 0x685c88, near: 0x101c2a, light: [0.56, 0.5, 0.64], ..NIGHT },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];

const PAINTS: [Paint; 36] = [
    // The mist between the trees, from the clearing into the dark.
    Paint::Depth(1.), Paint::Depth(0.88), Paint::Depth(0.76), Paint::Depth(0.64), Paint::Depth(0.52), Paint::Depth(0.4),
    Paint::Depth(0.28), Paint::Depth(0.17), Paint::Depth(0.07), Paint::Depth(-0.2),
    // Bark.
    Paint::Lit(0x9c9c5c, 0.06), Paint::Lit(0x64744c, 0.05), Paint::Lit(0x3c5444, 0.05), Paint::Lit(0x243c38, 0.04), Paint::Lit(0x14282a, 0.02),
    // Leaves.
    Paint::Lit(0xa8dc54, 0.02), Paint::Lit(0x5cac44, 0.03), Paint::Lit(0x2c7840, 0.03), Paint::Lit(0x145038, 0.02), Paint::Lit(0x0c342c, 0.),
    // Stone.
    Paint::Lit(0xfcf4c0, 0.), Paint::Lit(0xd8c484, 0.), Paint::Lit(0xa08c5c, 0.), Paint::Lit(0x645c44, 0.), Paint::Lit(0x343c34, 0.),
    // Moss.
    Paint::Lit(0xdcf854, 0.), Paint::Lit(0x9cd43c, 0.), Paint::Lit(0x5c9c34, 0.), Paint::Lit(0x2c6834, 0.),
    // The sword: steel in light and in shade, its hilt, light and dark, gold; and a flower.
    Paint::Lamp(0xf0fcff, 0xd8f4ff), Paint::Lamp(0x90b4d8, 0x78b0e8), Paint::Lamp(0x4c5cc8, 0x4458c0), Paint::Lamp(0x24286c, 0x20286c),
    Paint::Lamp(0xf8cc48, 0xd8b050), Paint::Lamp(0xe4f4ff, 0x90e4ff), Paint::Lamp(0x74a8e8, 0x4c9cf0),
];
const MIST: u8 = PAINT;
const BARK: u8 = PAINT + 10;
const LEAF: u8 = PAINT + 15;
const STONE: u8 = PAINT + 20;
const MOSS: u8 = PAINT + 25;
const STEEL: u8 = PAINT + 29;
const HILT: u8 = PAINT + 31;
const GOLD: u8 = PAINT + 33;
const FLOWER: u8 = PAINT + 34;

/// The sword in 100 by 300, its point in the stone; what comes later covers what came before.
const PARTS: [(u8, Shape); 12] = [
    (STEEL, &[(39., 118.), (50., 118.), (50., 300.), (41., 300.)]),
    (STEEL + 1, &[(50., 118.), (61., 118.), (59., 300.), (50., 300.)]),
    (HILT + 1, &[(37., 108.), (63., 108.), (60., 142.), (50., 150.), (40., 142.)]),
    // The guard, a pair of wings that hang.
    (HILT, &[(50., 84.), (34., 80.), (14., 86.), (2., 102.), (6., 122.), (16., 108.), (30., 106.), (42., 116.), (50., 118.)]),
    (HILT + 1, &[(50., 84.), (66., 80.), (86., 86.), (98., 102.), (94., 122.), (84., 108.), (70., 106.), (58., 116.), (50., 118.)]),
    (HILT, &[(43., 18.), (50., 18.), (50., 86.), (43., 86.)]),
    (HILT + 1, &[(50., 18.), (57., 18.), (57., 86.), (50., 86.)]),
    (GOLD, &[(41., 34.), (59., 34.), (59., 39.), (41., 39.)]),
    (GOLD, &[(41., 60.), (59., 60.), (59., 65.), (41., 65.)]),
    (HILT, &[(50., 0.), (61., 11.), (50., 24.), (39., 11.)]),
    (GOLD, &[(50., 6.), (56., 12.), (50., 18.), (44., 12.)]),
    (GOLD, &[(50., 88.), (59., 99.), (50., 111.), (41., 99.)]),
];

struct Blade {
    x: f64,
    foot: f64,
    tall: f64,
    /// Which way it bends, and how far.
    bend: f64,
    cell: u8,
    wide: bool,
}

pub struct Grove {
    stage: Stage,
    /// Pixels in the rays: which, how bright, and in which ray.
    rays: Vec<(usize, f64, usize)>,
    blades: Vec<Blade>,
    sword: Vec<(i32, i32, u8)>,
    /// Where it stands, and how tall it is.
    foot: (i32, i32),
    tall: f64,
    flowers: Vec<(i32, i32)>,
    floor: f64,
}

/// A step between `from` and `to` in a row of `of` shades, 0 the first.
fn shade(v: f64, of: u8, x: i32, y: i32) -> u8 {
    (v * of as f64 + dither(x, y) - 0.5).floor().clamp(0., of as f64 - 1.) as u8
}

/// A trunk or a branch from one point to another by way of a third, thinner towards its end.
fn limb(stage: &mut Stage, way: [(f64, f64); 3], wide: (f64, f64), bark: impl Fn(f64, f64, i32, i32) -> u8) {
    let long = (way[0].0 - way[2].0).hypot(way[0].1 - way[2].1).max(1.) * 1.5;
    for n in 0..=long as i32 {
        let k = n as f64 / long;
        let at = |p: fn((f64, f64)) -> f64| mix(mix(p(way[0]), p(way[1]), k), mix(p(way[1]), p(way[2]), k), k);
        let (x, y) = (at(|p| p.0), at(|p| p.1));
        let r = mix(wide.0, wide.1, k.powf(0.7)) * (0.88 + noise(long * k / 9., wide.0) * 0.24);
        for j in -round(r)..=round(r) {
            for i in -round(r)..=round(r) {
                if (i as f64).hypot(j as f64) <= r {
                    let (px, py) = (round(x) + i, round(y) + j);
                    stage.set(px, py, bark(i as f64 / r, j as f64 / r, px, py));
                }
            }
        }
    }
}

/// A heap of leaves, light on the side of the clearing.
fn leaves(stage: &mut Stage, x: f64, y: f64, size: (f64, f64), light: f64, seed: f64) {
    for j in -round(size.1)..=round(size.1) {
        for i in -round(size.0)..=round(size.0) {
            let (px, py) = (i as f64 / size.0, j as f64 / size.1);
            let clump = noise(i as f64 / 4. + seed * 7., j as f64 / 3.);
            if px * px + py * py > 0.62 + clump * 0.4 {
                continue;
            }
            let v = 0.56 + py * 0.3 - px * light * 0.24 + (0.5 - clump) * 0.7;
            let (px, py) = (round(x) + i, round(y) + j);
            stage.set(px, py, LEAF + shade(v, 5, px, py));
        }
    }
}

impl Grove {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        // What is in the middle keeps its shape on a narrow or a very wide screen.
        let unit = wide.min(floor * 1.72);
        let mid = |x: f64| wide * 0.5 + x * unit;
        let mut stage = Stage::new(w, h, 1, &KEYS, &PAINTS);

        // Mist, brightest behind the sword, in the clumps that leaves make.
        for y in 0..h {
            for x in 0..w {
                let (px, py) = (x as f64, y as f64);
                let away = ((px - mid(0.02)) / unit * 1.5).hypot((py - floor * 0.36) / floor * 1.25);
                let clump = fractal(px / 26., py / 19.) * 0.7 + fractal(px / 8. + 50., py / 6.) * 0.3;
                let v = 0.04 + away * 0.86 + (0.5 - clump) * 0.62;
                stage.set(x, y, MIST + shade(v, 9, x, y));
            }
        }
        // Trees far in, each row darker than the one behind.
        for i in 0..11 {
            let n = i as f64;
            let row = i % 3;
            let x = wide * ((n + 0.5) / 11. + (hash(n, 3.) - 0.5) * 0.05);
            if (x - mid(0.)).abs() < unit * 0.075 {
                continue;
            }
            let r = floor * (0.014 + row as f64 * 0.007 + hash(n, 4.) * 0.006);
            let lean = (hash(n, 5.) - 0.5) * floor * 0.16;
            let cell = MIST + 3 + row as u8;
            limb(&mut stage, [(x, floor * 0.62), (x + lean * 0.2, floor * 0.3), (x + lean, -9.)], (r * 1.5, r), |i, _, px, py| {
                let side = if (x < wide / 2.) == (i > 0.2) { 0 } else { 1 };
                cell + side + (noise(px as f64 / 2., py as f64 / 13.) > 0.7) as u8
            });
        }
        // An old bough bends over the clearing.
        let far_bark = |_: f64, j: f64, x: i32, y: i32| MIST + 5 + shade(0.42 + j * 0.42 + (noise(x as f64 / 6., y as f64 / 3.) - 0.5) * 0.6, 4, x, y);
        limb(&mut stage, [(mid(-0.36), floor * 0.56), (mid(-0.24), floor * 0.02), (mid(0.2), floor * 0.13)], (floor * 0.055, floor * 0.03), far_bark);
        limb(&mut stage, [(mid(0.4), floor * 0.5), (mid(0.32), floor * 0.18), (mid(0.12), floor * 0.12)], (floor * 0.04, floor * 0.018), far_bark);

        // The floor of the forest: sun on the moss this side of the steps, shade under the trees.
        let ground = |x: f64| floor * (0.6 - 0.05 * smooth(0.1, 0.5, ((x - mid(0.)) / unit).abs())) + noise(x / 13., 6.) * floor * 0.03;
        for x in 0..w {
            let px = x as f64;
            for y in round(ground(px))..h {
                let py = y as f64;
                let spot = |cx: f64, cy: f64, rx: f64, ry: f64| (1. - ((px - mid(cx)) / unit / rx).hypot((py / floor - cy) / ry)).max(0.);
                let sun = spot(0.16, 0.93, 0.24, 0.15) * 1.5 + spot(-0.08, 1.02, 0.2, 0.1) + spot(-0.3, 0.72, 0.09, 0.07) * 0.8;
                let v = 1.12 - sun * 1.1 + (0.5 - fractal(px / 9., py / 4.)) * 0.9;
                let cell = if v < 0.98 { MOSS + shade(v, 4, x, y) } else { LEAF + 2 + shade((v - 0.92) * 1.6, 3, x, y) };
                stage.set(x, y, cell);
            }
        }

        // The steps, wider the nearer they are, and the round of stone on top.
        let slab = |stage: &mut Stage, top: f64, half: f64, high: f64, seed: f64| {
            for x in round(mid(0.) - half)..=round(mid(0.) + half) {
                let side = (x as f64 - mid(0.)) / half;
                let bump = noise(x as f64 / 14., seed * 9.) * floor * 0.016;
                // Its ends are worn round.
                let worn = (side.abs().powf(9.)) * high * 0.6;
                let (from, to) = (round(top + bump + worn), round(top + high - worn * 0.3));
                let lip = from + round(high * (0.36 + noise(x as f64 / 9., seed) * 0.2));
                let crack = noise(x as f64 / 2.5, seed * 31.) > 0.93;
                for y in from..=to {
                    let grain = noise(x as f64 / 7., y as f64 / 2. + seed) - 0.5;
                    let flat = y < lip;
                    let v = if flat { 0.1 + side.abs() * 0.34 + grain * 0.5 } else { 0.62 + (y - lip) as f64 / high * 0.4 + grain * 0.4 };
                    let mossy = fractal(x as f64 / 10. + seed * 5., y as f64 / 5.) + side.abs() * 0.16 > 0.66;
                    let cell = match (mossy, flat) {
                        (true, true) => MOSS + shade(v + 0.1, 4, x, y),
                        (true, false) => MOSS + 2 + shade(v - 0.4, 2, x, y),
                        _ => STONE + shade(v + if crack { 0.25 } else { 0. }, 5, x, y),
                    };
                    stage.set(x, y, cell);
                }
                for y in to + 1..=to + 1 + round(high * 0.12) {
                    stage.set(x, y, STONE + 4);
                }
            }
        };
        let foot = (round(mid(0.)), round(floor * 0.575));
        slab(&mut stage, floor * 0.556, unit * 0.15, floor * 0.07, 1.);
        for i in 0..4 {
            let n = i as f64;
            slab(&mut stage, floor * (0.615 + n * 0.07 + n * n * 0.004), unit * (0.165 + n * 0.022), floor * (0.066 + n * 0.007), n + 2.);
        }
        // Rocks beside them.
        for (x, y, r) in [(-0.27, 0.66, 0.075), (-0.225, 0.74, 0.05), (0.265, 0.68, 0.055), (0.31, 0.76, 0.04), (-0.31, 0.8, 0.045)] {
            let r = r * floor;
            for j in -round(r)..=round(r * 0.8) {
                for i in -round(r * 1.5)..=round(r * 1.5) {
                    let (px, py) = (i as f64 / r / 1.4, j as f64 / r);
                    if px * px + py * py > 0.72 + noise(i as f64 / 5. + x * 90., j as f64 / 5.) * 0.4 {
                        continue;
                    }
                    let grain = fractal(i as f64 / 6. + x * 50., j as f64 / 4.) - 0.5;
                    let v = 0.42 + py * 0.5 + px * x.signum() * 0.34 + grain * 0.7;
                    let (sx, sy) = (round(mid(x)) + i, round(floor * y) + j);
                    stage.set(sx, sy, if grain > 0.12 && py < 0.1 { MOSS + 1 + shade(v, 3, sx, sy) } else { STONE + shade(v, 5, sx, sy) });
                }
            }
        }
        // Low leaves on either side, that leave the way free.
        for i in 0..26 {
            let n = i as f64;
            let side = if i % 2 == 0 { -1. } else { 1. };
            let x = mid(side * (0.17 + hash(n, 11.) * 0.36));
            let y = floor * (0.545 + hash(n, 12.) * 0.05 + (x - mid(0.)).abs() / unit * 0.05);
            let r = floor * (0.028 + hash(n, 13.) * 0.032);
            leaves(&mut stage, x, y, (r * 1.7, r), side, n);
        }

        // The two great trees, with roots and the light of the clearing on them.
        for (x, side, r) in [(-0.375, 1., 0.075), (0.385, -1., 0.085)] {
            let (x, r) = (mid(x), r * floor);
            let bark = |i: f64, _: f64, px: i32, py: i32| {
                let line = noise(px as f64 / 2.6 + (py as f64 / 17.).sin(), py as f64 / 22.) - 0.5;
                let v = 0.62 - i * side * 0.42 + line * 0.55;
                let mossy = fractal(px as f64 / 11., py as f64 / 15.) > 0.62 && i * side > -0.1;
                if mossy { MOSS + 1 + shade(v + 0.1, 3, px, py) } else { BARK + shade(v, 5, px, py) }
            };
            // Boughs first: they come from behind.
            limb(&mut stage, [(x, floor * 0.24), (x + side * unit * 0.07, floor * 0.05), (x + side * unit * 0.24, -floor * 0.03)], (r * 0.62, r * 0.34), bark);
            limb(&mut stage, [(x, floor * 0.2), (x - side * unit * 0.08, floor * 0.1), (x - side * unit * 0.2, -floor * 0.02)], (r * 0.55, r * 0.3), bark);
            limb(&mut stage, [(x + side * r * 0.2, floor * 0.7), (x - side * r * 0.5, floor * 0.36), (x + side * r * 0.5, -12.)], (r * 1.05, r * 0.86), bark);
            for (to, down) in [(-2.7, 0.79), (-1.3, 0.83), (1.2, 0.82), (2.5, 0.77)] {
                limb(&mut stage, [(x, floor * 0.62), (x + to * r * 0.4, floor * 0.7), (x + to * r, floor * down)], (r * 0.62, r * 0.1), bark);
            }
        }
        // Leaves overhead, thick at the corners.
        for i in 0..64 {
            let n = i as f64;
            let x = hash(n, 15.) * wide;
            let out = ((x - mid(0.02)) / unit).abs().min(0.6);
            let y = floor * (hash(n, 16.) * (0.02 + out * 0.3) - 0.02);
            let r = floor * (0.03 + hash(n, 17.) * 0.03 + out * 0.05);
            leaves(&mut stage, x, y, (r * 1.8, r), if x < mid(0.) { 1. } else { -1. }, n + 40.);
        }

        // The stone that holds the sword.
        let tall = floor * 0.235;
        let base = (tall * 0.26).max(5.);
        for y in 0..round(tall * 0.15).max(3) {
            let half = round(base * (0.8 + y as f64 / tall * 1.6));
            for x in -half..=half {
                let v = if y < 2 { 0.12 } else { 0.5 + x as f64 / half as f64 * 0.24 + noise(x as f64 / 3., y as f64) * 0.2 };
                stage.set(foot.0 + x, foot.1 + y, STONE + shade(v, 5, x, y));
            }
        }
        let size = tall / 300.;
        let mut sword = vec![];
        for y in 0..round(tall) {
            for x in -round(50. * size)..=round(50. * size) {
                let (px, py) = (50. + x as f64 / size, (y as f64 + 0.5) / size);
                if let Some(part) = PARTS.iter().rev().find(|(_, shape)| inside(shape, px, py)) {
                    sword.push((foot.0 + x, foot.1 + 1 - round(tall) + y, part.0));
                }
            }
        }

        // Rays from the upper right, soft at their edges, that end on the ground.
        let mut rays = vec![];
        for y in 0..h {
            for x in 0..w {
                let (px, py) = ((x as f64 - mid(0.)) / unit, y as f64 / floor);
                let across = px + (py - 0.5) * 0.36;
                let end = 1. - smooth(0.62, 0.98, py);
                for (i, (at, half, power)) in [(0.005, 0.05, 1.), (0.115, 0.03, 0.8), (0.19, 0.022, 0.6), (-0.14, 0.03, 0.55), (0.3, 0.034, 0.6), (-0.29, 0.02, 0.4)].iter().enumerate() {
                    let v = (1. - ((across - at) / half).abs()).max(0.).powf(0.6) * power * end;
                    let v = (v * 5. + dither(x, y)).floor() / 5.;
                    if v > 0. {
                        rays.push(((y * w + x) as usize, v, i));
                    }
                }
            }
        }

        // Grass: short in the sun, and long dark blades at the corners, nearest of all.
        let mut blades = vec![];
        for i in 0..w * 2 {
            let n = i as f64;
            let (x, y) = (mid((hash(n, 20.) - 0.5) * 1.1), floor * (0.88 + hash(n, 21.) * 0.24));
            let sun = 1. - ((x - mid(0.12)) / unit / 0.3).hypot((y / floor - 0.98) / 0.16);
            if sun > hash(n, 22.) * 0.5 {
                let cell = MOSS + (hash(n, 23.) * 2.6 + (1. - sun) * 0.8) as u8;
                blades.push(Blade { x, foot: y, tall: floor * (0.012 + hash(n, 24.) * 0.025), bend: hash(n, 25.) - 0.5, cell, wide: false });
            }
        }
        for i in 0..150 {
            let n = i as f64;
            let side = if i % 2 == 0 { -1. } else { 1. };
            let out = hash(n, 26.);
            let x = wide * 0.5 + side * (wide * 0.5 - out * out * unit * 0.27);
            blades.push(Blade {
                x,
                foot: floor * (0.98 + hash(n, 27.) * 0.16),
                tall: floor * (0.12 + hash(n, 28.) * 0.2) * (1. - out * 0.5),
                bend: (hash(n, 29.) - 0.5) * 2.4,
                cell: LEAF + 1 + (hash(n, 30.) * 3.4) as u8,
                wide: true,
            });
        }
        blades.sort_by(|a, b| a.foot.total_cmp(&b.foot));
        let flowers = [(-0.215, 0.615), (-0.24, 0.6), (0.2, 0.61), (0.235, 0.635), (0.29, 0.86), (-0.19, 0.93), (0.25, 0.92), (-0.235, 0.9)];
        let flowers = flowers.map(|(x, y)| (round(mid(x)), round(floor * y))).to_vec();
        Grove { stage, rays, blades, sword, foot, tall, flowers, floor }
    }
}

impl Scene for Grove {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        let Stage { canvas, lut, now, night, lamps, .. } = &mut self.stage;
        let (now, night, lamps, wide) = (*now, *night, *lamps, canvas.width as f64);

        // The sun's rays by day, the moon's by night, and hardly any between the two.
        let low = smooth(15.5, 18., h) + 1. - smooth(6.5, 9., h);
        let day = smooth(6., 7.4, h) * (1. - smooth(18.4, 20., h));
        let sun = mix3([84., 104., 70.], [120., 76., 26.], clamp(low));
        let ray: Rgb = std::array::from_fn(|j| sun[j] * day + [16., 40., 62.][j] * night);
        // Leaves move somewhere above, and each ray comes and goes.
        let power: [f64; 6] = std::array::from_fn(|i| 0.74 + 0.26 * (now * (0.23 + i as f64 * 0.05) + i as f64 * 2.1).sin());
        for (i, v, n) in &self.rays {
            let v = v * power[*n];
            canvas.add(*i, ray.map(|c| c * v));
        }

        // The sword, in a light of its own that breathes.
        let (x, y) = (self.foot.0 as f64, self.foot.1 as f64 - self.tall * 0.55);
        let pulse = 0.84 + 0.16 * (now * 0.9).sin();
        canvas.glow(x, y, round(self.tall * 0.95), [50., 130., 235.], (0.3 + 0.2 * lamps) * pulse);
        canvas.glow(x, y, round(self.tall * 0.45), [70., 150., 235.], (0.22 + 0.2 * lamps) * pulse);
        let gleam = now % 8. / 1.4 * self.tall;
        for (x, y, cell) in &self.sword {
            canvas.put(*x as f64, *y as f64, lut[*cell as usize]);
            let down = (y - self.foot.1) as f64 + self.tall + (x - self.foot.0) as f64;
            if (down - gleam).abs() < self.tall * 0.06 && *x >= 0 && *x < canvas.width && *y >= 0 {
                canvas.add((y * canvas.width + x) as usize, [90.; 3]);
            }
        }

        for (x, y) in &self.flowers {
            for (dx, dy, cell) in [(0, 0, FLOWER), (-1, 0, FLOWER + 1), (1, 0, FLOWER + 1), (0, -1, FLOWER + 1), (0, 1, MOSS + 2), (0, 2, MOSS + 2)] {
                canvas.put((x + dx) as f64, (y + dy) as f64, lut[cell as usize]);
            }
            canvas.glow(*x as f64, *y as f64, 7, [40., 130., 210.], 0.5 * lamps * pulse);
        }

        for blade in &self.blades {
            let Blade { x, foot, tall, bend, cell, wide } = *blade;
            // Hardly a wind gets in here.
            let air = (noise(x / 60. - now * 0.3, foot / 40.) - 0.4) * 0.5 + (now * 0.8 + x).sin() * 0.05;
            let rows = round(tall);
            for j in 0..rows {
                let k = j as f64 / tall;
                // A long blade falls over at its end.
                let (dx, dy) = if wide { ((bend * 0.6 + air * 0.5) * tall * k * k, j as f64 * (1. - 0.32 * k * bend.abs())) } else { ((bend + air) * tall * k * k * 0.7, j as f64) };
                let tip = if wide && k > 0.55 && cell > LEAF { cell - 1 } else { cell };
                let colour = lut[tip as usize];
                canvas.put(x + dx, foot - dy, colour);
                if wide && k < 0.72 {
                    canvas.put(x + dx + 1., foot - dy, lut[(cell + 1).min(LEAF + 4) as usize]);
                }
            }
        }

        // What floats in the light by day, and shines by itself at night.
        for i in 0..34 {
            let n = i as f64;
            let life = (now * (0.03 + hash(n, 61.) * 0.04) + hash(n, 60.)) % 1.;
            let x = wide * hash(n, 62.) + (now * 0.4 + n).sin() * 9. - life * 14.;
            let y = self.floor * (0.2 + hash(n, 63.) * 0.75) - life * self.floor * 0.14;
            let v = (life * std::f64::consts::PI).sin();
            if lamps > 0.5 {
                let on = (now * 1.1 + n * 2.3).sin().max(0.);
                canvas.glow(x, y, 3, if i % 3 == 0 { [90., 190., 235.] } else { [210., 235., 100.] }, v * on * lamps);
            } else {
                canvas.glow(x, y, 2, [190., 210., 120.], v * 0.55);
            }
        }
    }
}
