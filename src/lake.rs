//! A deer above a mountain lake, between pines.

use crate::art::*;
use crate::stage::*;

const NIGHT: Key = Key {
    hour: 0., sky: [0x0a0b26, 0x131540, 0x22245e, 0x37397e, 0x5054a0], far: 0x4a4c94, near: 0x0c0a22,
    cloud: [0x2a2c66, 0x5c5eae], light: [0.4, 0.44, 0.7],
};
const NOON: Key = Key {
    hour: 9.5, sky: [0x2a8cc0, 0x40a8d0, 0x7cc6d8, 0xc4e0d4, 0xf6ecba], far: 0x74c4d0, near: 0x0e4454,
    cloud: [0xcce8e4, 0xffffff], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key {
        hour: 7., sky: [0x2c4a86, 0x5a70a4, 0xb08cac, 0xf0a890, 0xffe0a8], far: 0xc898a0, near: 0x1e2a48,
        cloud: [0xc088a0, 0xffd0a8], light: [1., 0.8, 0.76],
    },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key {
        hour: 18.2, sky: [0x3c4478, 0x6c507e, 0xb85c66, 0xee7c48, 0xffb040], far: 0xd87850, near: 0x2a1c3a,
        cloud: [0x9c5468, 0xffa858], light: [1.04, 0.74, 0.56],
    },
    Key {
        hour: 19.8, sky: [0x201c46, 0x3c2a60, 0x743a66, 0xb84c5c, 0xe87850], far: 0x8c4460, near: 0x1a1230,
        cloud: [0x5a3060, 0xc05c60], light: [0.7, 0.5, 0.6],
    },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];
const PAINTS: [Paint; 8] = [
    Paint::Depth(0.82), Paint::Depth(0.64), Paint::Depth(0.46), Paint::Depth(0.3), Paint::Depth(0.18), Paint::Depth(0.),
    Paint::Depth(-0.22), Paint::Depth(-0.45),
];
const HILLS: u8 = PAINT;
const SHORE: u8 = PAINT + 4;
const GROUND: u8 = PAINT + 5;
const TREES: u8 = PAINT + 6;

const DEER: [&[&str]; 2] = [
    &[
        "..#...#......#...#....", "..#..#........#..#....", "...#.#..#..#..#.#.....", "...###..#..#..###.....", ".....##.#..#.##.......",
        "......####.###........", ".......##..##.........", "........####..........", ".....#######..........", "...#########..........",
        "..##########..........", "...##..#####..........", ".......#####..........", ".......######.........", ".......########.......",
        ".......##############.", ".......###############", "........##############", "........#############.", "........#############.",
        ".........############.", ".........####....####.", ".........###......###.", ".........#.#......#.##", ".........#.#......#..#",
        ".........#.#......#..#", ".........#.#......#..#", ".........#.#......#..#", ".........#.#......#..#",
    ],
    &[
        "......................", "......................", "......................", "......................", "......................",
        "......................", "......................", "......................", "......................", "......................",
        "......................", "......................", "......................", "......................", "..........#####.......",
        ".......##############.", "......################", ".....#################", "....#################.", "...##################.",
        "..#######.###########.", ".#####...####....####.", "#.###....###......###.", "#..#.#...#.#......#.##", "##.###...#.#......#..#",
        ".#####...#.#......#..#", "..###....#.#......#..#", "..##.....#.#......#..#", ".........#.#......#..#",
    ],
];

pub struct Lake {
    stage: Stage,
    clouds: Streaks,
    /// Water, row by row: how far from its shore, and from where to where.
    water: Vec<(i32, i32, i32, i32)>,
    deer: (i32, i32),
    /// Tall grass on the ground in front: where, and how tall.
    reeds: Vec<(f64, f64, f64)>,
}

impl Lake {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        let horizon = round(floor * 0.68);
        let mut stage = Stage::new(w, h, horizon, &KEYS, &PAINTS);
        // Mountains, each range lower than the one behind it, and all of them lowest over the lake.
        for (i, (base, high, step, rough)) in [(0.6, 0.2, 60., 0.5), (0.63, 0.16, 46., 0.42), (0.665, 0.14, 40., 0.3), (0.7, 0.12, 30., 0.22)].into_iter().enumerate() {
            let seed = i as f64 * 17.3 + 2.;
            stage.land(
                |x| {
                    let side = smooth(0.04, 0.5, (x / wide - 0.56).abs());
                    floor * (base - high * (0.18 + side) * (0.35 + fractal(x / step + seed, seed) * 1.3))
                        - noise(x / 5., seed) * floor * 0.016 * rough
                },
                HILLS + i as u8,
            );
        }
        // Woods along the farther shore.
        for i in 0..w / 2 {
            let n = i as f64;
            let x = hash(n, 40.) * wide;
            let side = smooth(0.08, 0.5, (x / wide - 0.56).abs());
            let foot = floor * (0.705 - side * 0.03 + hash(n, 41.) * 0.03);
            stage.pine(round(x), round(foot), round(7. + hash(n, 42.) * 9. + side * 8.), HILLS + 3);
        }
        let (cx, top) = (wide * 0.56, floor * 0.7);
        let shore = |x: f64| floor * (0.86 - 0.09 * (((x - wide * 0.54) / wide).abs() * 2.).powf(1.4)) + noise(x / 24., 9.) * 3.;
        let mut water = vec![];
        let deep = round(floor * 0.17);
        for d in 0..deep {
            let v = d as f64 / deep as f64;
            let half = wide * 0.2 * (v * 1.25).min(1.).powf(0.22) * (1. - 0.16 * v);
            let ragged = |side: f64| (noise(d as f64 / 5., side) - 0.5) * wide * 0.05;
            let y = round(top) + d;
            let (from, to) = (round(cx - half + ragged(1.)), round(cx + half * 0.92 + ragged(5.)));
            water.push((d, y, from.max(0), to.min(w)));
        }
        // Bushes of the near shore, and the ground the deer stands on.
        for i in 0..w / 2 {
            let n = i as f64;
            let x = hash(n, 50.) * wide;
            stage.pine(round(x), round(shore(x)) + 3, round(5. + hash(n, 51.) * 8.), SHORE);
        }
        stage.land(|x| shore(x) - noise(x / 2.5, 77.) * 2., GROUND);
        for (x, y, tall) in [
            (0.03, 0.93, 0.62), (0.085, 0.9, 0.5), (0.15, 0.95, 0.42), (0.2, 0.88, 0.24), (0.8, 0.89, 0.27), (0.85, 0.95, 0.44),
            (0.925, 0.9, 0.36), (0.975, 0.95, 0.66),
        ] {
            stage.pine(round(wide * x), round(floor * y), round(floor * tall), TREES);
        }
        stage.land(|x| floor * 0.96 + 8. * smooth(0.1, 0.6, 1. - (x / wide - 0.5).abs() * 2.) - noise(x / 3., 5.) * 2., TREES + 1);

        // Where the bushes are, the water is behind them.
        for (_, y, from, to) in &water {
            for x in *from..*to {
                let i = (y * w + x) as usize;
                if stage.back[i] < SHORE {
                    stage.back[i] = 0;
                }
            }
        }
        let at = wide * 0.385;
        let reeds = (0..w).map(|i| i as f64).map(|i| (hash(i, 60.) * wide, floor * 0.965 + hash(i, 61.) * 12., 3. + hash(i, 62.) * 6.)).collect();
        Lake { stage, clouds: streaks(), water, deer: (round(at) - 11, round(shore(at)) + 2), reeds }
    }
}

impl Scene for Lake {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        let Stage { canvas, back, lut, now, night, horizon, .. } = &mut self.stage;
        let (now, night, horizon) = (*now, *night, *horizon);
        canvas.sun(back, horizon, 0.7, h, Some(5.));
        canvas.sun_and_moon(back, horizon, 0.7, if (6.2..=20.2).contains(&h) { 5.5 } else { h }, night);
        canvas.drift(&self.clouds, back, horizon - 30, now, [lut[CLOUD as usize + 3], lut[CLOUD as usize]]);
        if night < 0.1 {
            canvas.birds(back, horizon - 20, now, lut[HILLS as usize + 3]);
        }

        // The water shows the sky upside down, brighter at its far end, and the land above it a little.
        let w = canvas.width;
        for (d, y, from, to) in &self.water {
            let sway = round((*d as f64 * 0.9 - now * 1.5).sin() * (0.6 + *d as f64 * 0.05));
            for x in *from..*to {
                let i = (y * w + x) as usize;
                if back[i] != 0 {
                    continue;
                }
                let over = (y - 2 * d - 2).max(0) * w + (x + sway).clamp(0, w - 1);
                let level = 47 - (*d as f64 * 0.75 + dither(x, *y)) as i32;
                let (sky, land) = (hex_of(lut[level.max(1) as usize]), hex_of(canvas.pixels[over as usize]));
                let glint = noise((x + d * 7) as f64 / (5. + *d as f64 * 0.3), *d as f64 * 2.7 + (now * 2.).floor() * 0.23);
                let k = if glint > 0.8 { 1.18 } else { 1. };
                canvas.pixels[i] = pack(mix3(sky, land, 0.3).map(|c| c * k));
            }
        }

        // It grazes for a while, then looks up again.
        let (x, y) = self.deer;
        let t = now % 34.;
        self.stage.draw(DEER[(t > 22.) as usize], x as f64, y as f64, GROUND + 1);

        // A butterfly comes out of the reeds, rests on the deer's nose and flutters back.
        if t < 15. {
            let away = 1. - smooth(0., 6.5, t) + smooth(9., 15., t);
            let flutter = (away * std::f64::consts::PI).sin();
            let canvas = &mut self.stage.canvas;
            let px = x as f64 + 3. - away * (w as f64 * 0.27).min(110.) + flutter * (t * 3.).sin() * 6.;
            let py = mix(y as f64 - 21., canvas.height as f64, away) - flutter * (43. + (t * 4.).sin() * 6.);
            if night > 0.5 {
                canvas.glow(px, py, 5, [230., 220., 110.], 0.7 + 0.3 * (t * 4.).sin());
            } else {
                let open = (t * if away == 0. { 3. } else { 19. }).sin() > 0.;
                let gold = pack([255., 202., 64.]);
                for side in [-1., 1.] {
                    canvas.put(px + side, py - 1., gold);
                    if open {
                        canvas.put(px + side * 2., py - 2., gold);
                        canvas.put(px + side * 2., py - 1., pack([255., 116., 32.]));
                    }
                }
                canvas.put(px, py, self.stage.lut[TREES as usize]);
            }
        }
        let colour = self.stage.lut[TREES as usize + 1];
        for (x, foot, tall) in &self.reeds {
            let lean = (noise(x / 40. - now * 0.6, 2.) - 0.35) * tall * 0.7;
            for j in 0..round(*tall) {
                let k = j as f64 / tall;
                self.stage.canvas.put(x + lean * k * k, foot - j as f64, colour);
            }
        }
        if night > 0.1 {
            let (wide, floor) = (w as f64, (self.stage.canvas.height - LIFT) as f64);
            for i in 0..24 {
                let i = i as f64;
                let on = (now * 1.2 + hash(i, 70.) * 9.).sin();
                let (x, y) = (hash(i, 71.) * wide + (now * 0.5 + i).sin() * 7., floor * (0.78 + hash(i, 72.) * 0.2) + (now * 0.7 + i * 2.).sin() * 4.);
                self.stage.canvas.glow(x, y, 3, [230., 220., 110.], on.max(0.) * night);
            }
        }
    }
}

fn hex_of(pixel: u32) -> Rgb {
    let c = pixel.to_le_bytes();
    [c[0] as f64, c[1] as f64, c[2] as f64]
}
