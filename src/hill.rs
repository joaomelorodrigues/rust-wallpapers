//! A wolf on a hill, under a moon as big as the sky.

use crate::art::*;
use crate::stage::*;

const NIGHT: Key = Key {
    hour: 0., sky: [0x140e1c, 0x241424, 0x521e38, 0x942c50, 0xd0486a], far: 0x9c3858, near: 0x0c1428,
    cloud: [0x3a1a30, 0x7c2c48], light: [0.5, 0.4, 0.56],
};
const NOON: Key = Key {
    hour: 10., sky: [0xe0907c, 0xd6a48c, 0xa8b49c, 0x74c4b0, 0x3cccc0], far: 0x3cc8bc, near: 0x066058,
    cloud: [0xe8b49c, 0xffe8d8], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key {
        hour: 7., sky: [0x5c4c84, 0x9c6c90, 0xe09088, 0xffb890, 0xffe8b8], far: 0xe8a094, near: 0x2c4460,
        cloud: [0xc88898, 0xffd4b4], light: [1., 0.8, 0.78],
    },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key {
        hour: 18.2, sky: [0x40305c, 0x8a4468, 0xe05c68, 0xff8c60, 0xffd078], far: 0xe87068, near: 0x1c2444,
        cloud: [0xb05068, 0xffa874], light: [1., 0.7, 0.6],
    },
    Key {
        hour: 20., sky: [0x261a2c, 0x3c1e36, 0x842c4e, 0xd43c68, 0xf87a80], far: 0xb84468, near: 0x121c38,
        cloud: [0x5c2442, 0xb43c5c], light: [0.7, 0.46, 0.6],
    },
    Key { hour: 23., ..NIGHT },
    Key { hour: 24., ..NIGHT },
];
const PAINTS: [Paint; 8] = [
    Paint::Depth(0.86), Paint::Depth(0.68), Paint::Depth(0.5), Paint::Depth(0.32),
    Paint::Depth(0.1), Paint::Depth(0.04), Paint::Depth(-0.08), Paint::Depth(-0.2),
];
const FAR: u8 = PAINT;
const HILL: u8 = PAINT + 4;

const WOLF: [&[&str]; 2] = [
    &[
        "..#.#..........", "..####.........", ".######........", "#######........", "..######.......", "...######......", "...########....",
        "...###########.", "....###########", "....########.##", "....###..###..#", "....#.#..#.##.#", "....#.#..#..#..", "....#.#..#..#..", "...##.#.##.##..",
    ],
    &[
        "##.............", ".###...........", "..####.........", "..#####........", "...#####.......", "...######......", "...########....",
        "...###########.", "....###########", "....########.##", "....###..###..#", "....#.#..#.##.#", "....#.#..#..#..", "....#.#..#..#..", "...##.#.##.##..",
    ],
];

const RAVEN: [&[&str]; 3] = [
    &[".#....##.", "..##.##..", "...###...", "..####...", "....##..."],
    &[".........", "##.....##", "..#####..", "...###...", "....##..."],
    &[".........", "...###...", "..#####..", ".##.##.#.", ".#.....##"],
];

pub struct Hill {
    stage: Stage,
    clouds: Streaks,
    /// The moon: how bright each of its pixels is, from its middle.
    moon: Vec<(i32, i32, f64)>,
    top: (i32, i32),
}

impl Hill {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        let horizon = round(floor * 0.84);
        let mut stage = Stage::new(w, h, horizon, &KEYS, &PAINTS);
        for (i, (base, high, step)) in [(0.79, 0.1, 80.), (0.81, 0.1, 60.), (0.83, 0.09, 70.), (0.86, 0.1, 50.)].into_iter().enumerate() {
            let seed = 5. + i as f64 * 9.;
            stage.land(|x| floor * (base + high * 0.5 - high * fractal(x / step + seed, seed) * 1.3), FAR + i as u8);
        }
        let peak = 0.44;
        let near = |x: f64| {
            let v = x / wide - peak;
            let hump = (-(v / if v < 0. { 0.2 } else { 0.17 }).powi(2)).exp();
            floor * (0.94 - 0.19 * hump - 0.03 * smooth(0.3, 0.55, v)) - noise(x / 26., 4.) * 2.5
        };
        for i in 0..46 {
            let n = i as f64;
            let group = [0.08, 0.13, 0.2, 0.7, 0.86, 0.93][i % 6];
            let x = wide * (group + (hash(n, 43.) - 0.5) * 0.06);
            stage.pine(round(x), round(near(x)) + 2, round(floor * (0.03 + hash(n, 44.) * 0.075)), HILL);
        }
        for x in 0..w {
            let top = near(x as f64) - (hash(x as f64, 45.) * 2.4).floor();
            for y in round(top)..h {
                let v = (y as f64 - top) / (floor * 0.3) * 3. + noise(x as f64 / 9., y as f64 / 3.) * 0.9;
                stage.set(x, y, HILL + (v + dither(x, y) - 0.5).floor().clamp(0., 3.) as u8);
            }
        }

        let r = (floor * 0.31).min(wide * 0.36);
        let edge = r.ceil() as i32;
        let mut moon = vec![];
        for y in -edge..=edge {
            for x in -edge..=edge {
                let (px, py) = (x as f64 / r, y as f64 / r);
                let d = px.hypot(py);
                if d > 1. {
                    continue;
                }
                // Seas and craters, a bright rim above, and it fades into the haze below.
                let seas = fractal(px * 2.6 + 7., py * 2.6 + 3.);
                let craters = noise(px * 9. + 2., py * 9.) * 0.5 + noise(px * 19., py * 19. + 5.) * 0.3;
                let v = (0.72 - 0.75 * smooth(0.42, 0.66, seas) + craters * 0.42 + d.powi(5) * 0.3) * (1. - smooth(-0.3, 0.95, py) * 0.85);
                let v = ((v * 8. + dither(x + edge, y + edge)).floor() / 8.).max(0.05);
                moon.push((x, y, v));
            }
        }
        let x = wide * peak;
        Hill { stage, clouds: streaks(), moon, top: (round(x), round(near(x))) }
    }
}

impl Scene for Hill {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        self.stage.meteor();
        let Stage { canvas, back, lut, now, night, horizon, .. } = &mut self.stage;
        let (now, night, horizon) = (*now, *night, *horizon);
        let w = canvas.width;
        // It comes up in the evening, stays, and is a pale thing in the sky by day.
        let up = smooth(18., 21.5, h) + 1. - smooth(5., 9., h);
        let (cx, cy) = (round(w as f64 * 0.51), self.top.1 - round(canvas.height as f64 * mix(0.02, 0.12, up)));
        let howl = (now + 5.) % 16.;
        let swell = smooth(0., 1.8, howl) * (1. - smooth(2., 5., howl));
        let power = 0.16 + 0.84 * up + 0.22 * night * swell;
        for (x, y, v) in &self.moon {
            let (px, py) = (cx + x, cy + y);
            if px < 0 || px >= w || py < 0 {
                continue;
            }
            let i = (py * w + px) as usize;
            if is_sky(back, i) {
                // No star shines through it.
                canvas.pixels[i] = lut[back[i] as usize];
                canvas.add(i, [v * 88. * power, v * 66. * power, v * 76. * power]);
            }
        }
        canvas.sun(back, horizon, 0.78, h, None);
        // The last light, or the first, behind the hill.
        let warm = Disc {
            x: self.top.0 + 6, y: self.top.1 + 8, r: 0, colour: 0, reach: round(canvas.height as f64 * 0.36), halo: [255., 170., 110.],
            power: 0.2 + 0.36 * night, rings: None, crescent: true,
        };
        canvas.disc(back, warm);
        canvas.drift(&self.clouds, back, horizon - 26, now, [lut[CLOUD as usize + 4], lut[CLOUD as usize + 1]]);
        if night < 0.1 {
            canvas.birds(back, horizon - 40, now, lut[HILL as usize]);
        } else if night > 0.5 && howl < 10. {
            // The howl flushes ravens from the pines, one after another, across the moon.
            for (i, rise) in [0.46, 0.37, 0.55, 0.42, 0.49, 0.34, 0.52].into_iter().enumerate() {
                let n = i as f64;
                let t = howl - 0.2 - n * 0.24;
                if t < 0. {
                    continue;
                }
                let x = (0.73 - t * 0.1) * w as f64;
                let y = horizon as f64 * (1. - rise * (1. - (-t * 0.95).exp()) - t * 0.026) + (t * 4. + n).sin() * 3.;
                let beat = [0, 1, 2, 1, 0, 1, 2, 1, 1, 1][(t * (7. + n * 0.32)) as usize % 10];
                for (j, row) in RAVEN[beat].iter().enumerate() {
                    for (k, c) in row.bytes().enumerate() {
                        if c == b'#' {
                            canvas.put_in_sky(back, x + k as f64, y + j as f64, lut[HILL as usize + 2]);
                        }
                    }
                }
            }
        }
        // It howls now and then, and more by night.
        let howls = if night > 0.5 { howl < 5. } else { now % 47. > 43. };
        let (x, y) = (self.top.0 - 8, self.top.1 + 1);
        self.stage.draw(WOLF[howls as usize], x as f64, y as f64, HILL + 2);
    }
}
