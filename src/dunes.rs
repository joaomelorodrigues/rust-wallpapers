//! Great dunes, and a caravan that goes over them.

use crate::art::*;
use crate::stage::*;

// `far` is the sand in the light, `near` the sand in the shade.
const NIGHT: Key = Key {
    hour: 0., sky: [0x0a0a24, 0x141436, 0x24224e, 0x3c3268, 0x5c487e], far: 0x6a5a92, near: 0x1c1c42,
    cloud: [0x2c2858, 0x4c4280], light: [0.5, 0.48, 0.7],
};
const NOON: Key = Key {
    hour: 10., sky: [0x2c82b4, 0x4ca0c0, 0x8cc4c4, 0xd4dab0, 0xf8e4aa], far: 0xf6cc8c, near: 0xc88a58,
    cloud: [0xe8dcc0, 0xfffaf0], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key {
        hour: 7., sky: [0x3a3c78, 0x72588e, 0xc87c90, 0xfaa888, 0xffe2a8], far: 0xffb488, near: 0x84547c,
        cloud: [0xb8789c, 0xffc8a8], light: [1., 0.8, 0.76],
    },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key {
        hour: 18.2, sky: [0x7c8658, 0xb09a52, 0xe6a040, 0xffb030, 0xffd440], far: 0xf6983e, near: 0x9a4632,
        cloud: [0xd88838, 0xffc85c], light: [1.02, 0.72, 0.48],
    },
    Key {
        hour: 19.8, sky: [0x4e4672, 0x665082, 0x8a628c, 0xb46e82, 0xe07c78], far: 0xff9068, near: 0x504a7e,
        cloud: [0x6a5484, 0x8a6690], light: [0.76, 0.56, 0.66],
    },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];
const PAINTS: [Paint; 11] = [
    Paint::Depth(1.08), Paint::Depth(0.94), Paint::Depth(0.8), Paint::Depth(0.66), Paint::Depth(0.52),
    Paint::Depth(0.4), Paint::Depth(0.27), Paint::Depth(0.14), Paint::Depth(0.02), Paint::Depth(-0.1),
    Paint::Lit(0x54302a, 0.),
];
const LIT: u8 = PAINT;
const SHADE: u8 = PAINT + 5;
const DARK: u8 = PAINT + 10;

/// Its top, across and down the screen, how steep it is on either side, and how far its edge winds.
const RIDGES: [(f64, f64, f64, f64, f64); 9] = [
    (0.24, 0.755, 0.2, 0.26, 6.), (0.66, 0.74, 0.16, 0.3, 8.), (0.94, 0.77, 0.2, 0.24, 6.),
    (0.06, 0.755, 0.36, 0.34, 12.), (0.48, 0.715, 0.3, 0.42, 16.), (0.985, 0.745, 0.3, 0.4, 14.),
    (0.735, 0.8, 0.26, 0.32, 13.), (0.28, 0.875, 0.2, 0.22, 13.), (0.9, 0.9, 0.18, 0.2, 12.),
];

const CAMEL: [&[&str]; 2] = [
    &["............##.", "....##......###", "...####....##..", "..#######..##..", ".############..", ".###########...", ".#########.....", ".#.#....#.#....", ".#.#....#.#....", ".#..#...#..#..."],
    &["............##.", "....##......###", "...####....##..", "..#######..##..", ".############..", ".###########...", ".#########.....", "..##.....##....", "..##.....##....", "..#.#....#.#..."],
];
const GUIDE: [&[&str]; 2] = [
    &[".##.", ".##.", "###.", "####", "###.", "###.", "###.", "#.#."],
    &[".##.", ".##.", "###.", "####", "###.", "###.", "###.", ".##."],
];

pub struct Dunes {
    stage: Stage,
    clouds: Bank,
    /// The top of the sand against the sky, at each column.
    crest: Vec<f64>,
    tops: Vec<(f64, f64)>,
}

impl Dunes {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, h as f64);
        let horizon = round(floor * 0.82);
        let mut stage = Stage::new(w, h, horizon, &KEYS, &PAINTS);
        let mut crest = vec![floor; w as usize];
        // On an upright screen the dunes stay as steep, so there is more of them than fits.
        let across = wide.max(floor * 1.2);
        for (n, (px, py, left, right, wind)) in RIDGES.into_iter().enumerate() {
            let (px, py) = (wide * 0.5 + (px - 0.5) * across, floor * py);
            for x in 0..w {
                let dx = x as f64 - px;
                let slope = if dx < 0. { left } else { right };
                // Rounded a little below the top, and flatter the farther down.
                let fall = dx.abs() * slope * (1.15 - 0.35 * smooth(0., across * 0.3, dx.abs()));
                let top = py + fall - noise(x as f64 / 30., n as f64 * 3.) * 2.;
                crest[x as usize] = crest[x as usize].min(top);
                for y in round(top).max(0)..h {
                    let down = y as f64 - py;
                    // The edge between light and shade goes down from the top in bends that widen.
                    let edge = px + (down * 0.115 + n as f64).sin() * wind * smooth(0., 26., down) - down * 0.55;
                    let from = x as f64 - edge;
                    let ripple = noise(x as f64 / 11., y as f64 / 1.6 + n as f64) * 0.8;
                    // Light falls from the right, brightest along the edge.
                    let cell = if from > 0. {
                        LIT + (from / across * 15. + down / floor * 6. + ripple - 0.4 + dither(x, y)).floor().clamp(0., 4.) as u8
                    } else {
                        SHADE + (3.6 + from / across * 11. - down / floor * 3. + ripple + dither(x, y) - 0.6).floor().clamp(0., 4.) as u8
                    };
                    stage.set(x, y, cell);
                }
            }
        }
        let tops = RIDGES[3..].iter().map(|r| (wide * 0.5 + (r.0 - 0.5) * across, floor * r.1)).collect();
        Dunes { clouds: Bank::new(w, horizon, (64., 15.), 23.4, |v| 0.12 + 0.24 * smooth(0.35, 0.8, v)), stage, crest, tops }
    }
}

impl Scene for Dunes {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        let now = self.stage.now;
        let (w, wide) = (self.stage.canvas.width, self.stage.canvas.width as f64);
        self.stage.canvas.sun_and_moon(&self.stage.back, self.stage.horizon, 0.7, h, self.stage.night);
        self.stage.meteor();
        self.clouds.draw(&mut self.stage, 0.5);

        // Four camels and who leads them, along the top of the sand.
        let way = wide + 160.;
        let head = (now * 2.6 + way * 0.55) % way;
        for i in 0..5 {
            let x = head - i as f64 * 19. - if i > 0 { 4. } else { 0. };
            let middle = round(x) + if i > 0 { 7 } else { 2 };
            if !(-15..w + 15).contains(&middle) {
                continue;
            }
            let top = |x: i32| self.crest[x.clamp(0, w - 1) as usize];
            let foot = (top(middle - 3) + top(middle) + top(middle + 3)) / 3.;
            let step = (now * 2.4 + i as f64 * 0.7) as usize & 1;
            self.stage.draw(if i > 0 { CAMEL[step] } else { GUIDE[step] }, x, foot + 2., DARK);
        }

        // Sand blown off the tops.
        let sand = self.stage.lut[LIT as usize];
        for (n, (x, y)) in self.tops.iter().enumerate() {
            for i in 0..16 {
                let seed = (n * 16 + i) as f64;
                let life = (now * (0.22 + hash(seed, 91.) * 0.2) + hash(seed, 90.)) % 1.;
                let gust = noise(now * 0.35, n as f64 * 7.);
                let (px, py) = (x + life * 46. * (0.4 + gust), y - 1. - life * 7. * hash(seed, 92.) + (life * 9. + seed).sin());
                if (1. - life) * (0.35 + gust) > dither(round(px), i as i32) {
                    self.stage.canvas.put(px, py, sand);
                }
            }
        }

        // When the caravan stops, a fire keeps the night off.
        let night = self.stage.night;
        if night > 0.3 {
            let x = wide * 0.2;
            let y = self.crest[(round(x) as i32).clamp(0, w - 1) as usize] + 16.;
            let flicker = 0.72 + 0.28 * (now * 8.4).sin() * (now * 12.1).cos();
            self.stage.canvas.glow(x, y - 2., 20, [255., 130., 36.], night * flicker);
            let flame = pack([255., 206., 92.]);
            let ember = pack([232., 86., 28.]);
            for (i, j, hot) in [(0., 0., false), (-1., -1., false), (1., -1., false), (0., -1., true), (0., -2., true), (0., -3., true), (-1., -2., true)] {
                self.stage.canvas.put(x + i, y + j, if hot { flame } else { ember });
            }
        }
    }
}
