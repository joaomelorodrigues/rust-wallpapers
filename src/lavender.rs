//! Rows of lavender that run to an old farmhouse in Provence, under Mont Ventoux.

use crate::art::*;
use crate::stage::*;

const NIGHT: Key = Key {
    hour: 0., sky: [0x060a20, 0x0c1434, 0x16204c, 0x242e62, 0x3a4076], far: 0x30386a, near: 0x101228,
    cloud: [0x141a3c, 0x3e4880], light: [0.36, 0.37, 0.58],
};
const NOON: Key = Key {
    hour: 9.6, sky: [0x1c5cb8, 0x347cd0, 0x62a4e4, 0x9accf0, 0xd4ecf4], far: 0xa4c4e0, near: 0x24402c,
    cloud: [0x90b0d8, 0xffffff], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5., ..NIGHT },
    Key {
        hour: 7.1, sky: [0x3c5ca4, 0x7484c0, 0xc09cc4, 0xf8b8a8, 0xffe4b0], far: 0xd0a8bc, near: 0x2c3444,
        cloud: [0xa88cb8, 0xffd8bc], light: [1., 0.82, 0.82],
    },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key {
        hour: 18.2, sky: [0x3c64a8, 0x7090bc, 0xc8b4a4, 0xffcc80, 0xffe48c], far: 0xdca47c, near: 0x38301c,
        cloud: [0xb0808c, 0xffe0a4], light: [1.1, 0.86, 0.62],
    },
    Key {
        hour: 19.8, sky: [0x262a68, 0x54408c, 0xa4589c, 0xec7c8c, 0xffb87c], far: 0x885c94, near: 0x1c1834,
        cloud: [0x503c7c, 0xf08c94], light: [0.72, 0.56, 0.72],
    },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];

const PAINTS: [Paint; 50] = [
    // The mountain: woods in light and in shade, and bare limestone so.
    Paint::Lit(0x54808c, 0.44), Paint::Lit(0x3c647c, 0.44), Paint::Lit(0xf4ecdc, 0.24), Paint::Lit(0xa8b0bc, 0.34),
    // Hills before it, and the woods behind the house.
    Paint::Lit(0x5c8858, 0.36), Paint::Lit(0x44704c, 0.36), Paint::Lit(0x345c44, 0.36),
    Paint::Lit(0x84a04c, 0.08), Paint::Lit(0x587c3c, 0.08), Paint::Lit(0x3a5c34, 0.08), Paint::Lit(0x24402c, 0.08),
    // Dry grass about the house.
    Paint::Lit(0xf4d880, 0.04), Paint::Lit(0xd8b058, 0.04), Paint::Lit(0xa08044, 0.04),
    // Lavender, from its lightest to its darkest, then its leaves.
    Paint::Lit(0xd4b8fc, 0.), Paint::Lit(0xb08cf0, 0.), Paint::Lit(0x8c68d8, 0.), Paint::Lit(0x6c4cb4, 0.), Paint::Lit(0x4c3488, 0.), Paint::Lit(0x342460, 0.),
    Paint::Lit(0x90a860, 0.), Paint::Lit(0x5c7c4c, 0.), Paint::Lit(0x34503c, 0.),
    // The earth between the rows.
    Paint::Lit(0xf4cc90, 0.), Paint::Lit(0xd49c60, 0.), Paint::Lit(0x9c6448, 0.),
    // Walls: plaster, stone, stone in shade, and the dark under the eaves.
    Paint::Lit(0xfcecc4, 0.), Paint::Lit(0xe0c498, 0.), Paint::Lit(0xac9074, 0.), Paint::Lit(0x685448, 0.),
    // Clay tiles.
    Paint::Lit(0xf4a878, 0.), Paint::Lit(0xd47c50, 0.), Paint::Lit(0xa85440, 0.), Paint::Lit(0x743834, 0.),
    // Shutters, panes, a door, and the lantern by it.
    Paint::Lit(0x7ca4c4, 0.), Paint::Lamp(0x3c4458, 0xffcc68), Paint::Lit(0x685844, 0.), Paint::Lamp(0x504848, 0xfff0b0),
    // Cypresses, and the big tree.
    Paint::Lit(0x4c7848, 0.), Paint::Lit(0x2c5438, 0.), Paint::Lit(0x183828, 0.),
    Paint::Lit(0xa4bc50, 0.), Paint::Lit(0x6c9440, 0.), Paint::Lit(0x406c38, 0.), Paint::Lit(0x24482c, 0.),
    // Swallows; a bee; butterflies.
    Paint::Lit(0x28304c, 0.), Paint::Lit(0xffc83c, 0.), Paint::Lit(0x402c28, 0.), Paint::Lit(0xffffff, 0.), Paint::Lit(0xffe468, 0.),
];
const MOUNT: u8 = PAINT;
const HILL: u8 = PAINT + 4;
const WOOD: u8 = PAINT + 7;
const DRY: u8 = PAINT + 11;
const LAVENDER: u8 = PAINT + 14;
const LEAF: u8 = PAINT + 20;
const EARTH: u8 = PAINT + 23;
const WALL: u8 = PAINT + 26;
const TILE: u8 = PAINT + 30;
const SHUTTER: u8 = PAINT + 34;
const PANE: u8 = PAINT + 35;
const DOOR: u8 = PAINT + 36;
const LANTERN: u8 = PAINT + 37;
const CYPRESS: u8 = PAINT + 38;
const TREE: u8 = PAINT + 41;
const SWALLOW: u8 = PAINT + 45;
const BEE: u8 = PAINT + 46;
const WING: u8 = PAINT + 48;

/// The ridge of Mont Ventoux, 880 wide and 125 high.
const RIDGE: [(f64, f64); 14] = [
    (0., 0.), (110., 62.), (190., 88.), (280., 116.), (325., 115.), (380., 122.), (480., 125.), (580., 114.), (680., 97.), (760., 92.), (805., 101.),
    (840., 82.), (885., 55.), (1000., 0.),
];

/// The house in 640 by 210, from its left and from the ground up. Later parts cover earlier ones.
const HOUSE: [(u8, Shape); 14] = [
    // The long house behind, its gable to the right.
    (WALL + 1, &[(100., -146.), (632., -146.), (632., 0.), (100., 0.)]),
    // The small house throws its shade on it.
    (WALL + 2, &[(300., -146.), (330., -146.), (356., -100.), (356., 0.), (300., 0.)]),
    (WALL, &[(604., -140.), (634., -168.), (640., -130.), (640., 0.), (604., 0.)]),
    (TILE, &[(84., -118.), (232., -182.), (350., -174.), (480., -178.), (640., -174.), (628., -134.), (330., -138.), (250., -126.)]),
    // The dovecote.
    (WALL + 1, &[(110., -170.), (206., -170.), (206., -120.), (110., -112.)]),
    (WALL, &[(204., -166.), (226., -206.), (246., -182.), (220., -150.), (204., -140.)]),
    (TILE, &[(98., -162.), (122., -212.), (230., -212.), (206., -162.)]),
    // The lean-to.
    (WALL + 1, &[(380., -40.), (580., -40.), (580., 0.), (380., 0.)]),
    (TILE, &[(362., -86.), (590., -90.), (604., -36.), (352., -34.)]),
    // The small house in front.
    (WALL + 1, &[(4., -98.), (250., -98.), (250., 0.), (4., 0.)]),
    (WALL, &[(248., -98.), (266., -128.), (312., -84.), (312., 0.), (248., 0.)]),
    (TILE, &[(-6., -92.), (8., -130.), (140., -126.), (270., -132.), (250., -92.)]),
    // Chimneys.
    (WALL, &[(420., -204.), (446., -204.), (446., -166.), (420., -166.)]),
    (WALL + 2, &[(414., -212.), (452., -212.), (452., -202.), (414., -202.)]),
];
/// Where the windows are, and whether they have shutters.
const WINDOWS: [(f64, f64, bool); 5] = [(66., -58., true), (178., -58., true), (430., -112., true), (530., -112., true), (156., -146., false)];

/// The light on a heap of balls at a point, from -1 to 1, if there is one.
fn heap(balls: &[(f64, f64, f64)], x: f64, y: f64) -> Option<f64> {
    let mut front = None;
    let mut most = 0.;
    for (bx, by, r) in balls {
        let (i, j) = (x - bx, y - by);
        let deep = r * r - i * i - j * j;
        if deep > 0. && deep.sqrt() + by * 0.4 > most || deep > 0. && front.is_none() {
            most = deep.sqrt() + by * 0.4;
            front = Some((-i * 0.42 - j * 0.8 + deep.sqrt() * 0.42) / r);
        }
    }
    front
}

struct Cloud {
    /// How far along its way, how high, how fast.
    x: f64,
    y: i32,
    speed: f64,
    width: i32,
    cells: Vec<u8>,
}

fn cloud(n: f64, size: f64) -> (i32, Vec<u8>) {
    let (long, tall) = (size * (1.3 + hash(n, 1.) * 0.8), size * 0.92);
    let balls: Vec<(f64, f64, f64)> = (0..30)
        .map(|i| i as f64)
        .map(|i| {
            let at = hash(i, n + 2.) * 2. - 1.;
            // Highest a bit off its middle, and small at its ends.
            let high = (1. - (at + 0.5 - hash(n, 3.)).powi(2)).max(0.);
            let r = size * (0.09 + 0.17 * high * (0.5 + hash(i, n + 4.) * 0.7));
            (long * 0.5 * (1. + at * 0.8), tall - r * 0.7 - hash(i, n + 5.) * high * size * 0.42, r)
        })
        .collect();
    let (width, rows) = (long.ceil() as i32, tall.ceil() as i32);
    let mut cells = vec![0; (width * rows) as usize];
    for y in 0..rows {
        for x in 0..width {
            let (px, py) = (x as f64, y as f64);
            let edge = (fractal(px / 5. + n * 50., py / 5.) - 0.5) * size * 0.09;
            if let Some(light) = heap(&balls, px + edge, py + edge) {
                let v = 2.1 + light * 2.5 - (py / tall).powi(3) * 1.8 + (dither(x, y) - 0.5) * 0.8;
                cells[(y * width + x) as usize] = 1 + round(v).clamp(0, 4) as u8;
            }
        }
    }
    (width, cells)
}

/// A flower on its stalk.
struct Spike {
    x: f64,
    foot: i32,
    tall: f64,
    cell: u8,
}

pub struct Lavender {
    stage: Stage,
    clouds: Vec<Cloud>,
    spikes: Vec<Spike>,
    view: View,
    /// Pixels to one of the house's.
    size: f64,
    /// Its left end and its ground.
    house: (i32, i32),
}

/// How the field is seen. Rows are 1 apart.
struct View {
    /// Where all rows would meet.
    x: f64,
    y: f64,
    /// The first row of pixels of the field.
    top: i32,
    /// Pixels between two rows of lavender, for each pixel under `y`.
    wide: f64,
}

impl View {
    /// Across and along the field.
    fn at(&self, x: f64, y: f64) -> (f64, f64) {
        let down = y - self.y;
        ((x - self.x) / (down * self.wide), 900. / down)
    }

    /// How high the lavender stands, 1 being as high as rows are apart.
    fn tall(across: f64, along: f64) -> f64 {
        let row = across.floor();
        let off = (across - row - 0.5).abs() / 0.35;
        if off >= 1. {
            return 0.;
        }
        // Each plant is a small dome of its own.
        let plant = along * 1.6 + hash(row, 7.);
        let dome = 1. - (plant.fract() * 2. - 1.).powi(4) * 0.22;
        (1. - off * off).sqrt() * 0.42 * dome * (0.88 + hash(row, plant.floor()) * 0.2)
    }
}

impl Lavender {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        let size = (floor * 0.0009).min(wide * 0.00108);
        let top = round(floor * 0.62);
        let ground = top - 1;
        let mut stage = Stage::new(w, h, ground - round(24. * size), &KEYS, &PAINTS);
        let house = (round((wide * 0.5 - 440. * size).max(58. * size)), ground);
        mountain(&mut stage, wide * 0.53, ground as f64 - 70. * size, size * 1.9);
        hills(&mut stage, ground, size);

        for (x, tall) in [(692., 272.), (738., 226.), (-34., 206.)] {
            cypress(&mut stage, house.0 + round(x * size), ground + 1, tall * size);
        }
        tree(&mut stage, (house.0 as f64 + 900. * size, ground as f64), size);
        farm(&mut stage, house, size);

        let down = (h - top) as f64 / 4.4;
        let view = View { x: wide * 0.5, y: top as f64 - down, top, wide: (62. * size).max(9.) / down };
        let spikes = field(&mut stage, &view);
        let clouds = (0..7)
            .map(|i| i as f64)
            .map(|i| {
                let deep = ground as f64 - 190. * size;
                let far = i / 6.;
                let (width, cells) = cloud(i, mix(0.62, 0.22, far) * deep.min(wide * 0.42).max(50.));
                let rows = cells.len() as i32 / width;
                Cloud { x: (i * 0.382 + 0.1) % 1., y: round(mix(deep * 0.42, deep * 1.02, far)) - rows / 2, speed: mix(1.5, 0.5, far), width, cells }
            })
            .collect();
        Lavender { stage, clouds, spikes, view, size, house }
    }

    /// How hard the wind blows here, from about 0 to 1.
    fn gust(&self, x: f64, y: f64) -> f64 {
        let (across, along) = self.view.at(x, y);
        smooth(0.42, 0.8, noise(across * 0.42 - self.stage.now * 0.55, along * 0.16 + self.stage.now * 0.05))
    }

    fn wind(&mut self) {
        const STEP: usize = 8;
        let (w, h) = (self.stage.canvas.width as usize, self.stage.canvas.height as usize);
        for y in self.view.top as usize..h {
            // Two rows of pixels share what the wind does.
            let line: Vec<f64> = (0..=w / STEP + 1).map(|i| self.gust((i * STEP) as f64, (y | 1) as f64)).collect();
            for x in 0..w {
                let cell = self.stage.back[y * w + x];
                if (LAVENDER + 1..LEAF).contains(&cell) {
                    let v = mix(line[x / STEP], line[x / STEP + 1], (x % STEP) as f64 / STEP as f64);
                    if v * 1.1 > dither(x as i32, y as i32) {
                        self.stage.canvas.pixels[y * w + x] = self.stage.lut[cell as usize - 1];
                    }
                }
            }
        }
        for Spike { x, foot, tall, cell } in &self.spikes {
            let gust = self.gust(*x, *foot as f64);
            let lean = (gust * 0.75 + (self.stage.now * 1.9 + x * 0.3).sin() * 0.09) * tall;
            let cell = if gust > 0.6 && *cell > LAVENDER { cell - 1 } else { *cell };
            for j in 0..round(*tall) {
                let k = j as f64 / tall;
                let cell = if k < 0.35 && *tall > 7. { LEAF + 1 } else if k > 0.75 && cell > LAVENDER { cell - 1 } else { cell };
                let (x, y) = (x + lean * k * k, (foot - j) as f64);
                self.stage.canvas.put(x, y, self.stage.lut[cell as usize]);
                // A near one is an ear of two pixels.
                if *tall > 9. && (0.45..0.9).contains(&k) {
                    self.stage.canvas.put(x + 1., y, self.stage.lut[(cell + 1).min(LEAF - 1) as usize]);
                }
            }
        }
    }

    fn sky(&mut self, h: f64) {
        let Stage { canvas, back, lut, now, night, horizon, .. } = &mut self.stage;
        canvas.sun_and_moon(back, *horizon, 0.84, h, *night);
        let wide = canvas.width as f64;
        for Cloud { x, y, speed, width, cells } in &self.clouds {
            let span = wide + *width as f64;
            let left = round((x * span + *now * speed) % span) - width;
            for (j, row) in cells.chunks_exact(*width as usize).enumerate() {
                let y = y + j as i32;
                if y < 0 || y >= canvas.height {
                    continue;
                }
                for i in (-left).max(0)..(*width).min(canvas.width - left) {
                    let (cell, at) = (row[i as usize], (y * canvas.width + left + i) as usize);
                    if cell != 0 && is_sky(back, at) {
                        canvas.pixels[at] = lut[(CLOUD - 1 + cell) as usize];
                    }
                }
            }
        }
    }

    fn smoke(&mut self, h: f64) {
        // The stove is lit for breakfast and for supper.
        let much = smooth(5.6, 6.6, h) - smooth(8.2, 9.6, h) + smooth(16.8, 18., h) - smooth(22.6, 23.8, h);
        if much <= 0. {
            return;
        }
        let (x, y) = (self.house.0 as f64 + 433. * self.size, self.house.1 as f64 - 214. * self.size);
        let colour = mix3([236., 230., 236.], [112., 112., 150.], self.stage.night);
        let canvas = &mut self.stage.canvas;
        for i in 0..14 {
            let i = i as f64;
            let life = (self.stage.now * 0.055 + i / 14.) % 1.;
            let (r, up) = ((10. + life * 34.) * self.size + 0.6, life * 250. * self.size);
            let px = x + (life * life * 150. + (life * 9. - self.stage.now * 0.4).sin() * 16. * life) * self.size;
            let solid = much * (1. - life) * 0.62;
            for a in round(-r)..=round(r) {
                for b in round(-r)..=round(r) {
                    let (cx, cy) = (round(px) + a, round(y - up) + b);
                    let d = (a as f64).hypot(b as f64) / r;
                    if d <= 1. && cx >= 0 && cx < canvas.width && cy >= 0 && solid * (1.3 - d) > dither(cx, cy) {
                        let at = (cy * canvas.width + cx) as usize;
                        let old = canvas.pixels[at].to_le_bytes();
                        canvas.pixels[at] = pack(mix3([old[0] as f64, old[1] as f64, old[2] as f64], colour, 0.5));
                    }
                }
            }
        }
    }

    fn lights(&mut self) {
        let Stage { canvas, now, lamps, .. } = &mut self.stage;
        let place = |x: f64, y: f64| (self.house.0 as f64 + x * self.size, self.house.1 as f64 + y * self.size);
        for (x, y, _) in WINDOWS {
            let (x, y) = place(x, y);
            canvas.glow(x, y, round(52. * self.size).max(4), [255., 150., 50.], 0.4 * *lamps);
        }
        let (x, y) = place(262., -66.);
        let breath = 0.94 + 0.06 * (*now * 1.7).sin();
        canvas.glow(x, y, round(150. * self.size), [255., 160., 60.], 0.42 * *lamps * breath);
        // What falls on the ends of the rows.
        canvas.glow(x, self.house.1 as f64 + 40. * self.size, round(230. * self.size), [150., 80., 40.], 0.4 * *lamps * breath);
    }

    fn animals(&mut self) {
        let Stage { canvas, lut, now, night, .. } = &mut self.stage;
        let (wide, floor, top) = (canvas.width as f64, (canvas.height - LIFT) as f64, self.view.top as f64);
        let (now, day) = (*now, *night < 0.35);
        if day {
            for i in 0..5 {
                let n = i as f64;
                let (a, b) = (now * (0.21 + n * 0.017) + n * 1.9, now * (0.34 + n * 0.023) + n);
                let x = wide * (0.5 + 0.36 * a.sin() + 0.08 * b.cos());
                let y = top - (200. + n * 30.) * self.size - 60. * self.size * b.sin();
                // Two or three beats, then it glides.
                let beat = (now * 0.5 + hash(n, 60.)) % 1. < 0.4 && (now * 11. + n).sin() > 0.;
                let (body, tip) = if a.cos() > 0. { (1., -1.) } else { (-1., 1.) };
                let up = if beat { -2. } else { -1. };
                for (px, py) in [(0., 0.), (body, 0.), (tip, 0.), (tip * 2., up), (tip, up * 0.5), (tip * 2., 1.), (tip * 3., 0.), (0., up * 0.5)] {
                    canvas.put(x + px, y + py, lut[SWALLOW as usize]);
                }
            }
            for i in 0..9 {
                let n = i as f64;
                let (a, b) = (now * (0.5 + hash(n, 61.) * 0.4) + n * 2., now * (0.8 + hash(n, 62.) * 0.5));
                let x = wide * (0.08 + 0.84 * hash(n, 63.)) + a.sin() * 16. + (b * 2.3).sin() * 4.;
                let y = mix(top + 12., floor - 6., hash(n, 64.)) + (b + n).sin() * 7. + (a * 3.1).sin() * 2.;
                if i < 5 {
                    canvas.put(x, y, lut[BEE as usize]);
                    canvas.put(x + if a.cos() > 0. { -1. } else { 1. }, y, lut[BEE as usize + 1]);
                } else {
                    let colour = lut[(WING + (i & 1)) as usize];
                    let open = (now * 8. + n).sin() > -0.2;
                    for (px, py) in [(-1., -1.), (1., -1.), (-1., 0.), (1., 0.), (-2., -1.), (2., -1.)] {
                        if open || px == -1. {
                            canvas.put(x + px, y + py, colour);
                        }
                    }
                    canvas.put(x, y, lut[BEE as usize + 1]);
                }
            }
        }
        for i in 0..26 {
            let n = i as f64;
            let on = (now * (0.7 + hash(n, 65.) * 0.5) + hash(n, 66.) * 9.).sin().max(0.);
            let x = wide * hash(n, 67.) + (now * 0.4 + n).sin() * 9.;
            let y = mix(top - 6., floor + 4., hash(n, 68.)) + (now * 0.6 + n * 2.).sin() * 5.;
            canvas.glow(x, y, 4, [190., 210., 20.], on * *night * 0.9);
        }
    }
}

fn mountain(stage: &mut Stage, middle: f64, foot: f64, size: f64) {
    let ridge = |x: f64| {
        let at = (x - middle) / size + 470.;
        let line = RIDGE.windows(2).find(|p| (p[0].0..p[1].0).contains(&at));
        let high = line.map_or(0., |p| mix(p[0].1, p[1].1, (at - p[0].0) / (p[1].0 - p[0].0)));
        // Lower ground goes on to both sides.
        let low = 22. + 26. * fractal(at / 170. + 40., 3.);
        high.max(low) * size + noise(x / 5., 2.) * 1.6
    };
    for x in 0..stage.canvas.width {
        let px = x as f64;
        let top = ridge(px);
        for y in round(foot - top).max(0)..stage.canvas.height {
            let down = y as f64 - foot + top;
            // Spurs run down from the ridge at a slant.
            let lean = px - down * 0.5 + (fractal(px / 14., y as f64 / 14.) - 0.5) * 12.;
            let spur = fractal(lean / (26. * size), 5.);
            let light = fractal((lean + 3.) / (26. * size), 5.) > spur;
            // Bare near the top, and further down only where the spurs are.
            let bare = 0.74 - down / (125. * size) * 0.55 + (noise(lean / 2.6, down / 11.) - 0.5) * 0.8 - (125. - top / size).max(0.) * 0.008;
            let stone = bare + (spur - 0.5) * 1.3 > 0.46 + dither(x, y) * 0.2;
            stage.set(x, y, MOUNT + stone as u8 * 2 + !light as u8);
        }
    }
}

fn hills(stage: &mut Stage, ground: i32, size: f64) {
    let foot = ground as f64;
    for x in 0..stage.canvas.width {
        let px = x as f64;
        let top = foot - (62. + 74. * fractal(px / (230. * size) + 7., 2.)) * size - noise(px / 3., 9.) * 1.8;
        for y in round(top)..=ground {
            let v = noise(px / 5., y as f64 / 2.6) * 2.2 + (y as f64 - top) / (90. * size) + dither(x, y) * 0.5 - 0.6;
            stage.set(x, y, HILL + v.floor().clamp(0., 2.) as u8);
        }
    }
    // The woods are rows of round crowns, the near ones over the far ones.
    for row in 0..4 {
        let r = row as f64;
        let mut x = -6.;
        while x < stage.canvas.width as f64 + 6. {
            let big = (15. + hash(x, r + 20.) * 13.) * size.max(0.13);
            let y = foot - (84. - r * 21.) * size - fractal(x / (120. * size) + r, 4.) * 52. * size;
            for j in round(-big)..ground - round(y) {
                for i in round(-big)..=round(big) {
                    let (a, b) = (i as f64 / big, j as f64 / big);
                    if a.hypot(b.min(0.)) <= 1. {
                        let v = 1.5 + a * 1. + b * 1.5 + (hash(x, r) - 0.5) * 1.1 + (hash(x + i as f64, y + j as f64) - 0.5) * 0.9;
                        stage.set(round(x) + i, round(y) + j, WOOD + v.floor().clamp(0., 3.) as u8);
                    }
                }
            }
            x += big * (1. + hash(x, r + 21.) * 0.6);
        }
    }
    for x in 0..stage.canvas.width {
        let px = x as f64;
        let top = foot - (7. + noise(px / 17., 11.) * 13. + hash(px, 12.) * 8.) * size;
        for y in round(top)..=ground + 1 {
            stage.set(x, y, DRY + (hash(px, y as f64) * 1.7 + (y as f64 - top) / (20. * size)).floor().clamp(0., 2.) as u8);
        }
    }
}

fn cypress(stage: &mut Stage, x: i32, foot: i32, tall: f64) {
    for d in 0..round(tall) {
        let k = d as f64 / tall;
        let half = tall * 0.095 * (k / 0.6).min(1.).powf(0.62) * (1. - 0.4 * smooth(0.8, 1., k)) + hash(d as f64, x as f64) * 0.9 - 0.3;
        for i in round(-half)..=round(half) {
            // Its boughs all grow up along it.
            let streak = noise((x + i) as f64 / 1.3, (d as f64 + i.abs() as f64) / 6.);
            let v = 1. + i as f64 / (half + 1.) * 0.9 + (streak - 0.5) * 1.8;
            stage.set(x + i, foot - round(tall) + d, CYPRESS + round(v).clamp(0, 2) as u8);
        }
    }
}

fn tree(stage: &mut Stage, (x, foot): (f64, f64), size: f64) {
    for j in 0..round(120. * size) {
        let half = (9. + 6. * smooth(30., 0., j as f64 / size)) * size;
        stage.rect(round(x - half), round(foot) - j, round(half * 2.).max(2), 1, DOOR);
    }
    let balls: Vec<(f64, f64, f64)> = (0..34)
        .map(|i| i as f64)
        .map(|i| {
            let (turn, out) = (i * 2.4 + 0.5, (i / 34.).sqrt());
            (turn.cos() * out * 96., -182. + turn.sin() * out * 104. + turn.cos().abs() * out * 22., 30. + hash(i, 50.) * 16.)
        })
        .collect();
    for y in round(foot - 350. * size)..round(foot - 30. * size) {
        for x_ in round(x - 150. * size)..=round(x + 150. * size) {
            let (px, py) = ((x_ as f64 - x) / size, (y as f64 - foot) / size);
            let rough = (hash(x_ as f64, y as f64) - 0.5) * 18.;
            if let Some(light) = heap(&balls, px + rough, py + rough * 0.6) {
                let v = 1.7 - light * 1.9 + (py + 182.) / 130. + px / 260. + (hash(x_ as f64, y as f64 + 5.) - 0.5) * 0.9;
                stage.set(x_, y, TREE + round(v).clamp(0, 3) as u8);
            }
        }
    }
}

fn farm(stage: &mut Stage, (left, ground): (i32, i32), size: f64) {
    let part = |x: i32, y: i32| {
        let (px, py) = ((x - left) as f64 / size, (y - ground) as f64 / size);
        HOUSE.iter().rposition(|(_, shape)| inside(shape, px, py - 0.5 / size))
    };
    for y in ground - round(220. * size)..=ground {
        for x in left - 4..left + round(650. * size) {
            let Some(at) = part(x, y) else { continue };
            let cell = HOUSE[at].0;
            let over = part(x, y - 1);
            let n = hash(x as f64, y as f64);
            let cell = match cell {
                // The first tiles catch the light, and the last throw a shade. Between, they run down the roof.
                TILE => if over != Some(at) { TILE } else if part(x, y + 1) != Some(at) { TILE + 3 } else {
                    TILE + 1 + (x & 1) as u8 * (n < 0.75) as u8 - (n > 0.9) as u8
                },
                _ if over.is_some_and(|o| HOUSE[o].0 == TILE) => WALL + 3,
                _ if n > 0.84 => (cell + 1).min(WALL + 2),
                _ if n < 0.12 && cell == WALL + 1 => WALL,
                cell => cell,
            };
            stage.set(x, y, cell);
        }
    }
    let place = |x: f64, y: f64| (left + round(x * size), ground + round(y * size));
    let (wide, tall) = (round(15. * size).max(2), round(24. * size).max(2));
    for (x, y, shutters) in WINDOWS {
        let (x, y) = place(x, y);
        let (x, y) = (x - wide / 2, y - tall / 2);
        if shutters && size > 0.16 {
            stage.rect(x - 2, y, wide + 4, tall, SHUTTER);
        }
        stage.rect(x, y, wide, tall, PANE);
    }
    let (x, y) = place(280., 0.);
    let (wide, tall) = (round(22. * size).max(2), round(52. * size).max(4));
    stage.rect(x - wide / 2, y - tall + 1, wide, tall, DOOR);
    let (x, y) = place(262., -66.);
    stage.rect(x, y, 1, 2, LANTERN);
}

/// Paints the field from the nearest to the farthest, and says where flowers stand up from it.
fn field(stage: &mut Stage, view: &View) -> Vec<Spike> {
    const PARTS: i32 = 3;
    let (w, h) = (stage.canvas.width, stage.canvas.height);
    let mut spikes = vec![];
    for x in 0..w {
        let px = x as f64 + 0.5;
        // Every pixel is three, one over the other: far rows are thin.
        let parts = ((h - view.top) * PARTS) as usize;
        let mut seen = vec![(false, 0.); parts + 60];
        let mut done = 0;
        for i in 0..parts as i32 + 150 {
            let y = h as f64 + 50. - (i as f64 + 0.5) / PARTS as f64;
            if y < view.top as f64 {
                break;
            }
            let (across, along) = view.at(px, y);
            let tall = View::tall(across, along);
            let between = (y - view.y) * view.wide;
            let reach = ((h as f64 - y + tall * between) * PARTS as f64) as usize;
            let off = (across - across.floor() - 0.5) / 0.35;
            let shade = if tall > 0. {
                // The sun is up on the left; the flanks are deep.
                2.1 + off * 1.3 + off * off * 1.5 - (tall - 0.36) * 9.
            } else {
                0.4 + (noise(across * 14., along * 40.) - 0.5) * 1.1 + (hash((across * 26.).floor(), (along * 60.).floor()) - 0.5) * 1.3
            };
            let end = reach.min(seen.len());
            if done < end {
                seen[done..end].fill((tall > 0., shade));
                done = end;
            }
        }
        // The last rows stand out over the edge of the field.
        for y in view.top - 8..h {
            let at = ((h - 1 - y) * PARTS) as usize;
            let own = &seen[at.min(seen.len())..(at + PARTS as usize).min(done).max(at.min(seen.len()))];
            if own.len() < 2 {
                continue;
            }
            let plants = own.iter().filter(|p| p.0).count() * 2 > own.len();
            let same = || own.iter().filter(|p| p.0 == plants);
            let shade = same().map(|p| p.1).sum::<f64>() / same().count() as f64;
            let grain = (hash(x as f64, y as f64) - 0.5) * 0.7 + (dither(x, y) - 0.5) * 0.7;
            let between = (y.max(view.top) as f64 - view.y) * view.wide;
            if !plants {
                stage.set(x, y, EARTH + round(shade + grain).clamp(0, 2) as u8);
                continue;
            }
            let step = round(shade + grain);
            // Leaves show low on the flanks, near by.
            let leafy = shade > 3.7 && between > 24. && hash(x as f64, y as f64 + 3.) > 0.45;
            let cell = LAVENDER + step.clamp(0, 5) as u8;
            stage.set(x, y, if leafy { LEAF + (step - 3).clamp(0, 2) as u8 } else { cell });
            let tall = between * 0.2;
            if tall > 2.4 && shade < 4.4 && hash(x as f64 + 300., y as f64) < 1.1 / tall.powf(1.35) {
                spikes.push(Spike { x: x as f64, foot: y, tall: tall * (0.8 + hash(x as f64, y as f64 + 9.) * 0.5), cell });
            }
        }
    }
    spikes.sort_by_key(|s| s.foot);
    spikes
}

impl Scene for Lavender {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        self.stage.meteor();
        self.sky(h);
        self.smoke(h);
        self.wind();
        self.lights();
        self.animals();
    }
}
