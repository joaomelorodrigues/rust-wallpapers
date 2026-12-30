//! One day in one valley, on the real clock. Everything is drawn here, pixel by pixel, with no
//! images: the still parts once, as colour numbers, and every frame turns the numbers into colours
//! for the hour (`lut`), then adds what moves. It comes from the hero of myselfmanager.com.

use std::f64::consts::PI;

type Rgb = [f64; 3];

/// When the person goes to each place, in the order of `Places::stand`. Before the first they sleep.
const HOURS: [f64; 7] = [7., 9.5, 12.5, 17.5, 19.5, 21.5, 23.];
/// Pixels walked in a second.
const PACE: f64 = 14.;
/// Rows of grass under the path, so the Dock or the taskbar covers no one.
const LIFT: i32 = 26;
/// Rows of the foreground, from the bottom.
const FH: i32 = 130 + LIFT;

// ------------------------------------------------------------------ Helpers

fn clamp(v: f64) -> f64 {
    v.clamp(0., 1.)
}
fn mix(a: f64, b: f64, k: f64) -> f64 {
    a + (b - a) * k
}
fn mix3(a: Rgb, b: Rgb, k: f64) -> Rgb {
    [mix(a[0], b[0], k), mix(a[1], b[1], k), mix(a[2], b[2], k)]
}
fn smooth(a: f64, b: f64, v: f64) -> f64 {
    let k = clamp((v - a) / (b - a));
    k * k * (3. - 2. * k)
}
fn round(v: f64) -> i32 {
    (v + 0.5).floor() as i32
}
fn hex(c: u32) -> Rgb {
    [(c >> 16 & 255) as f64, (c >> 8 & 255) as f64, (c & 255) as f64]
}
/// A colour as it lies in memory: red, green, blue, 255. `as u8` keeps it within 0 and 255.
fn pack(c: Rgb) -> u32 {
    u32::from_le_bytes([c[0] as u8, c[1] as u8, c[2] as u8, 255])
}
fn dither(x: i32, y: i32) -> f64 {
    const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    (BAYER[((y & 3) << 2 | x & 3) as usize] as f64 + 0.5) / 16.
}
/// The same valley on every visit.
fn hash(x: f64, y: f64) -> f64 {
    let n = (x as i32).wrapping_mul(374761393).wrapping_add((y as i32).wrapping_mul(668265263)) as u32;
    let n = (n ^ n >> 13).wrapping_mul(1274126177);
    (n ^ n >> 16) as f64 / 4294967296.
}
fn noise(x: f64, y: f64) -> f64 {
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (smooth(0., 1., x - i), smooth(0., 1., y - j));
    mix(mix(hash(i, j), hash(i + 1., j), u), mix(hash(i, j + 1.), hash(i + 1., j + 1.), u), v)
}
fn fractal(x: f64, y: f64) -> f64 {
    noise(x, y) * 0.55 + noise(x * 2.1, y * 2.1 + 9.) * 0.28 + noise(x * 4.3, y * 4.3 + 31.) * 0.17
}
/// `a`, `a + 1` and so on, up to `b`.
fn steps(a: f64, b: f64) -> impl Iterator<Item = f64> {
    (0..).map(move |n| a + n as f64).take_while(move |v| *v <= b)
}

// ------------------------------------------------------------------ The light of each hour

/// The hour, the sky from its top to the horizon, and the light on everything.
type Light = (f64, [u32; 5], Rgb);
const NIGHT: [u32; 5] = [0x04050d, 0x080b1f, 0x101739, 0x1d2a58, 0x35497c];
const DARK: Rgb = [0.36, 0.42, 0.66];
const DAY: [Light; 10] = [
    (0., NIGHT, DARK),
    (5.4, NIGHT, DARK),
    (7., [0x15163a, 0x3a2a5c, 0x8c4468, 0xef8263, 0xffd09a], [1., 0.76, 0.7]),
    (9.5, [0x12305a, 0x1b4a7a, 0x2f6f9f, 0x7fb2c4, 0xffe0b0], [1., 0.94, 0.84]),
    (12.5, [0x113c6b, 0x185486, 0x2878ab, 0x6fb4d2, 0xd8f0ea], [1., 1., 0.97]),
    (17.5, [0x1a2148, 0x42346a, 0x8e4b6c, 0xea8748, 0xffd27a], [1.04, 0.8, 0.56]),
    (19.5, [0x0f0c20, 0x2c173a, 0x722745, 0xe2521f, 0xffb04a], [0.8, 0.5, 0.45]),
    (21.4, [0x07071a, 0x0f102d, 0x201c47, 0x43295a, 0x8a4560], [0.36, 0.34, 0.52]),
    (22.8, NIGHT, DARK),
    (24., NIGHT, DARK),
];
const STOPS: [f64; 5] = [0., 0.42, 0.7, 0.9, 1.];

// Colour numbers: 0 is nothing, then the sky, then the materials below, then the inks.
const SKY: usize = 48;
/// What is not sky: its colour at noon, how much of the horizon's haze is over it, and the side it
/// faces (-1 the morning sun, 1 the evening one).
const MATS: [(u32, f64, f64); 27] = [
    (0x8d96b8, 0.5, -1.), (0x7d86aa, 0.5, 1.), (0xf4f2f5, 0.3, -1.), (0xdfe2ee, 0.3, 1.),
    (0x5b6a92, 0.24, -1.), (0x4d5b83, 0.24, 1.), (0xf0eef4, 0.16, -1.), (0xd3d8ea, 0.16, 1.),
    (0x4a7466, 0.24, 0.), (0x3c6257, 0.24, 0.), (0x2f544a, 0.16, 0.), (0x26483f, 0.1, 0.),
    (0x8fae4e, 0., 0.), (0x76994a, 0., 0.), (0x5c8244, 0., 0.), (0x44693c, 0., 0.), (0x305234, 0., 0.),
    (0x4f8152, 0., -1.), (0x467a50, 0., 1.), (0x2d5a41, 0., 0.), (0x1e4334, 0., 0.),
    (0xd9b07a, 0., 0.), (0xc0935f, 0., 0.),
    (0xffd9a8, 0., 0.), (0xff9a5a, 0., 0.), (0xf2a0c8, 0., 0.),
    (0x5d6f86, 0., 0.),
];
const FAR: u8 = 49;
const NEAR: u8 = 53;
const WOODS: u8 = 57;
const GRASS: u8 = 61;
const PINE: u8 = 66;
const PATH: u8 = 70;
const FLOWER: u8 = 72;
const LAMP: u8 = 75;
const INKS: [(u8, u32); 30] = [
    (b'h', 0x43291c), (b's', 0xeeb083), (b'S', 0xc98760), (b'o', 0xff7a1a), (b'O', 0xcf5a10), (b'p', 0x33436c),
    (b'q', 0x243152), (b'w', 0xf5efe4), (b'k', 0x1d1815), (b'W', 0xa9683c), (b'D', 0x6f4127), (b'L', 0xcf9560),
    (b'r', 0xb34a34), (b'R', 0x83321f), (b'c', 0xefd9b4), (b'C', 0xc9a882), (b'y', 0xf6c445), (b'Y', 0xc99524),
    (b'b', 0x8cc8ff), (b'n', 0xf2a0c8), (b't', 0x7ee0c6), (b'T', 0x43a890), (b'e', 0xff6b7d), (b'm', 0xa2a7b3),
    (b'M', 0x6b707d), (b'v', 0xa78bfa), (b'V', 0x7a5fd0), (b'g', 0x5c9a4c), (b'G', 0x8a8a86), (b'd', 0x4f4f4d),
];
const COLOURS: usize = SKY + 1 + MATS.len() + INKS.len();

/// The colour number of an ink, by its letter; `x` is a window, lit at night.
const fn ink(letter: u8) -> u8 {
    if letter == b'x' {
        return LAMP;
    }
    let mut i = 0;
    while INKS[i].0 != letter {
        i += 1;
    }
    (SKY + 1 + MATS.len() + i) as u8
}

// ------------------------------------------------------------------ The people

type Sprite = &'static [&'static str];
const HEAD: Sprite = &[".hhhh..", "hhhhhh.", "hhhsss.", "hhsksk.", ".hssss.", "..sss.."];
const BODY: Sprite = &[".oooo..", "ooooo..", "oOooo..", "oOooo..", "sOooos."];
const LEGS: Sprite = &[".pppp..", ".qqpp..", ".qqpp..", ".qqpp..", ".ww.ww."];
const STAND: &[Sprite] = &[HEAD, BODY, LEGS];
const WALK: [&[Sprite]; 2] = [
    &[HEAD, BODY, &[".pppp..", ".qqppp.", "qq..pp.", "qq...pp", "ww...ww"]],
    &[HEAD, BODY, &[".pppp..", ".qpp...", ".qpp...", "..pp...", "..www.."]],
];
const REACH: &[Sprite] = &[HEAD, &[".oooo.s", "ooooooo", ".oooo..", ".oooo..", ".oooo.."], LEGS];
const WAVE: &[Sprite] = &[
    &[".hhhh..", "hhhhhh.", "hhhsss.", "hhsksk.", ".hsssss", "..sss.o", ".oooooo"],
    &["ooooo..", "oOooo..", "oOooo..", "sOooos."],
    LEGS,
];
const SIT: &[Sprite] =
    &[HEAD, &[".oooo..", ".ooooo.", ".oOooss", ".oOoo..", ".qpppp.", ".qqqpp.", "....pp.", "....ww."]];
const AWAY: &[Sprite] = &[&[
    ".hhhh..", "hhhhhh.", "hhhhhh.", "hhhhhh.", ".hhhh..", "..ss...", ".oooo..", "oooooo.", "oooooo.", "oOooOo.", ".pppp..",
]];
const LOTUS: &[Sprite] = &[&[
    "...hhhh...", "..hhhhhh..", "..hssssh..", "..hssssh..", "...ssss...", "....ss....", "..oooooo..", ".oooooooo.",
    ".oOooooOo.", ".oO.oo.Oo.", "ssOooooOss", ".pppsspppp", "pppqqqqppp",
]];
const UP: &[Sprite] = &[&[
    "..hhhh..", "..hhhhh.", "..hsssk.", "..ssss..", "s..ss..s", "oooooooo", ".oooooo.", "..oooo..", "..oooo..", "..pppp..",
    "..pppp..", "..pp.pp.", "..ss.ss.", "..ss.ss.", "..ww.ww.",
]];
const DOWN: &[Sprite] = &[&[
    "..hhhh..", "..hhhhh.", "..hsssk.", "..ssss..", "s..ss..s", "oooooooo", ".oooooo.", "..oooo..", ".pppppp.", "pp.pp.pp",
    "ss....ss", "ww....ww",
]];

struct Look {
    flip: bool,
    /// From 0, gone, to 1, all there.
    solid: f64,
    /// The inks for `o`, `O` and `h`: shirt, its shade, and hair.
    dress: [u8; 3],
}
const PLAIN: Look = Look { flip: false, solid: 1., dress: *b"oOh" };

struct Star {
    x: i32,
    y: i32,
    size: f64,
    beat: f64,
}

/// Where things are, in pixels of the whole valley.
#[derive(Default)]
struct Places {
    base: i32,
    deck: i32,
    home: i32,
    table: i32,
    rack: i32,
    fire: i32,
    film: i32,
    stand: [i32; 7],
}

/// The foreground while it is drawn, before there is an hour.
struct Ground {
    cells: Vec<u8>,
    width: i32,
    top: i32,
}

impl Ground {
    fn set(&mut self, x: f64, y: f64, m: u8) {
        let (x, y) = (round(x), round(y) - self.top);
        if x >= 0 && x < self.width && y >= 0 && y < FH {
            self.cells[(y * self.width + x) as usize] = m;
        }
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, letter: u8) {
        for j in 0..h {
            for i in 0..w {
                self.set((x + i) as f64, (y + j) as f64, ink(letter));
            }
        }
    }
    fn tree(&mut self, x: i32, foot: f64, tall: i32) {
        for j in 0..4 {
            for i in 0..2 {
                self.set((x - 1 + i) as f64, foot - 4. + j as f64, ink(b'D'));
            }
        }
        for d in 0..tall {
            let y = foot - 3. - tall as f64 + d as f64;
            let half = d as f64 * 0.27 + (d % 5) as f64 * 0.55 - 0.6;
            for i in steps(-round(half) as f64, half) {
                let at = x as f64 + i;
                if i.abs() > half - 1. && hash(at, y) > 0.6 {
                    continue;
                }
                let rim = d % 5 > 2 || hash(at, y + 3.) > 0.62;
                let shade = if rim { i >= 0. } else { hash(at, y + 9.) <= 0.45 };
                self.set(at, y, PINE + if rim { 0 } else { 2 } + shade as u8);
            }
        }
    }
    fn bush(&mut self, x: i32, y: i32, r: i32) {
        let size = r as f64;
        for j in -r..=r {
            for i in steps(-size * 1.5, size * 1.5) {
                let at = x as f64 + i;
                if (i / 1.5).powi(2) + (j * j) as f64 > size * size * (0.72 + hash(at, (y + j) as f64) * 0.4) {
                    continue;
                }
                let v = (j + r) as f64 / (2. * size) + hash(at, (j + 60) as f64) * 0.55;
                self.set(at, (y + j) as f64, if v < 0.45 { GRASS + 2 } else if v < 0.85 { PINE + 2 } else { PINE + 3 });
            }
        }
    }
    fn pane(&mut self, x: i32, y: i32) {
        self.rect(x - 1, y - 1, 8, 8, b'D');
        self.rect(x, y, 6, 6, b'x');
        self.rect(x, y + 3, 6, 1, b'D');
        self.rect(x + 3, y + 1, 1, 2, b'D');
        self.rect(x + 3, y + 4, 1, 2, b'D');
    }
}

pub struct Valley {
    pub width: i32,
    pub height: i32,
    /// The last frame, row by row: red, green, blue and 255 for each pixel.
    pub pixels: Vec<u32>,
    world: i32,
    horizon: i32,
    back: Vec<u8>,
    front: Vec<u8>,
    stars: Vec<Star>,
    /// The Milky Way: which pixels, and how bright.
    dust: Vec<(usize, f64)>,
    clouds: Vec<Vec<(f64, f64)>>,
    glints: Vec<u8>,
    glints_at: Option<f64>,
    places: Places,
    lut: [u32; COLOURS],
    light: Rgb,
    lamps: f64,
    cam: i32,
    now: f64,
    stop: Option<usize>,
    from: i32,
    clock: f64,
}

impl Valley {
    /// A valley for a screen of `width` by `height` points, and how many points each of its pixels takes.
    pub fn new(width: f64, height: f64, dpr: f64) -> (Self, f64) {
        let scale = (((height / 300.).min(width / 190.).clamp(2., 8.) * dpr + 0.5).floor()).max(1.) / dpr;
        let (w, h) = ((width / scale).ceil() as i32, ((height / scale).ceil() as i32).max(FH));
        let horizon = h - 62 - LIFT;
        let mut valley = Valley {
            width: w,
            height: h,
            pixels: vec![0; (w * h) as usize],
            // A narrow screen sees part of the valley and follows the person through it.
            world: w.max(470),
            horizon,
            back: vec![0; (w * (horizon + 1)) as usize],
            front: vec![],
            stars: vec![],
            dust: vec![],
            clouds: vec![],
            glints: vec![0; (w * (h - horizon)) as usize],
            glints_at: None,
            places: Places::default(),
            lut: [0; COLOURS],
            light: [1.; 3],
            lamps: 0.,
            cam: 0,
            now: 3.,
            stop: None,
            from: 0,
            clock: 0.,
        };
        valley.behind();
        valley.foreground();
        (valley, scale)
    }

    fn colours(&mut self, h: f64) {
        let at = DAY.iter().rposition(|d| d.0 <= h).unwrap_or(0).min(DAY.len() - 2);
        let (a, b) = (DAY[at], DAY[at + 1]);
        let k = (h - a.0) / (b.0 - a.0);
        let sky: [Rgb; 5] = std::array::from_fn(|i| mix3(hex(a.1[i]), hex(b.1[i]), k));
        self.light = mix3(a.2, b.2, k);
        self.lamps = 1. - smooth(6.6, 7.6, h) + smooth(17.8, 19.4, h);
        for i in 0..SKY {
            let v = i as f64 / (SKY - 1) as f64;
            let s = STOPS.iter().rposition(|p| *p <= v).unwrap_or(0).min(3);
            self.lut[i + 1] = pack(mix3(sky[s], sky[s + 1], (v - STOPS[s]) / (STOPS[s + 1] - STOPS[s])));
        }
        let sun = ((h - 13.) / 6.).clamp(-1., 1.) * (1. - self.lamps * 0.8);
        let haze_colour = mix3(sky[2], sky[3], 0.55);
        let inks = INKS.iter().map(|(_, c)| (*c, 0., 0.));
        for (i, (c, haze, side)) in MATS.iter().copied().chain(inks).enumerate() {
            let lit = 1. + side * sun * 0.3;
            let c = hex(c);
            let c = std::array::from_fn(|j| c[j] * self.light[j] * lit);
            self.lut[SKY + 1 + i] = pack(mix3(c, haze_colour, haze));
        }
        let lamp = hex(0x5d6f86);
        let lamp = std::array::from_fn(|j| lamp[j] * self.light[j]);
        self.lut[LAMP as usize] = pack(mix3(lamp, hex(0xffc766), self.lamps));
    }

    // -------------------------------------------------------------- What stays still

    fn behind(&mut self) {
        let (w, horizon) = (self.width, self.horizon);
        let (wide, deep) = (w as f64, horizon as f64);
        let cx = wide * 0.55;
        for y in 0..=horizon {
            for x in 0..w {
                let v = (y as f64 / deep).powf(1.15) - 0.26 * ((x as f64 - cx) / cx).powi(2);
                let step = (v * (SKY - 1) as f64 + dither(x, y)).floor().clamp(0., (SKY - 1) as f64);
                self.back[(y * w + x) as usize] = 1 + step as u8;
            }
        }
        for (mats, height, seed, step, snow) in [(FAR, 78., 3.7, 34., 34.), (NEAR, 56., 21.3, 23., 13.)] {
            let ridge = |x: f64| {
                let away = (x / wide - 0.55).abs() * 2.;
                height * (0.28 + 0.72 * smooth(0.05, 0.85, away)) * (0.45 + fractal(x / step + seed, 0.) * 1.05)
            };
            for x in 0..w {
                let top = ridge(x as f64);
                for d in 0..top.ceil() as i32 {
                    let y = round(deep - top + d as f64);
                    if y < 0 {
                        continue;
                    }
                    // Faces run down from the ridge at a slant: which way the ridge leans above decides the side.
                    let lean = x as f64 + (hash((d / 3) as f64, seed) - 0.5) * 3. - d as f64 * 0.55;
                    let west = ridge(lean + 2.) > ridge(lean - 2.);
                    let line = snow * (1. + 1.1 * noise(x as f64 / 5., seed)) - if west { 0. } else { 3. };
                    let white = height - ((horizon - y) as f64) < line;
                    self.back[(y * w + x) as usize] = mats + if white { 2 } else { 0 } + !west as u8;
                }
            }
        }
        // Woods down to the water: rows of small pointed trees.
        for row in 0..4 {
            let r = row as f64;
            let mut t = -4;
            while t < w + 4 {
                let at = t as f64;
                let line = 5. + (3. - r) * 4.5 * (0.35 + smooth(0.1, 0.8, (at / wide - 0.56).abs() * 2.))
                    + noise(at / 26., r * 7.) * 6. - r;
                let top = line + (5. + hash(at, r + 40.) * 6.) * 0.7;
                for d in 0..top.ceil() as i32 {
                    let half = (d as f64 * 0.4 + (d & 1) as f64 * 0.4).min(3.);
                    let y = round(deep - top + d as f64);
                    for x in (at - half).ceil() as i32..=(at + half).floor() as i32 {
                        if x >= 0 && x < w && y >= 0 {
                            self.back[(y * w + x) as usize] = WOODS + row;
                        }
                    }
                }
                t += 2 + (hash(at, r) * 3.) as i32;
            }
        }
        self.stars = (0..((w * horizon) as f64 / 150.).ceil() as i32)
            .map(|i| i as f64)
            .map(|i| Star {
                x: (hash(i, 1.) * wide) as i32,
                y: (hash(i, 2.) * deep * 0.95) as i32,
                size: hash(i, 3.),
                beat: hash(i, 4.) * 6.3,
            })
            .collect();
        for y in 0..(deep * 0.9).ceil() as i32 {
            for x in 0..w {
                let (px, py) = (x as f64, y as f64);
                let off = (px - wide * 0.78 + (py - deep * 0.1) * 0.9).abs() / (wide * 0.16);
                let v = (1. - off) * (fractal(px / 26., py / 26.) * 1.7 - 0.35);
                if v > 0.08 && v > dither(x, y) {
                    self.dust.push(((y * w + x) as usize, v));
                }
            }
        }
        self.clouds = (0..7)
            .map(|c| {
                let c = c as f64;
                let (long, tall) = (24. + hash(c, 70.) * 44., 2. + hash(c, 71.) * 4.);
                let mut shape = vec![];
                for j in steps(-tall, tall) {
                    for i in steps(-long, long) {
                        let v = 1. - (i / long).powi(2) - (j / tall).powi(2) - fractal((i + c * 90.) / 9., j / 2.4) * 0.95 + 0.12;
                        if v > dither(i as i32, j as i32) * 0.35 {
                            shape.push((i, j));
                        }
                    }
                }
                shape
            })
            .collect();
    }

    fn foreground(&mut self) {
        let world = self.world;
        let mut g = Ground { cells: vec![0; (world * FH) as usize], width: world, top: self.height - FH };
        let at = |f: f64| round(world as f64 * f);
        let floor = self.height - LIFT;
        let base = floor - 24;
        let shore = at(0.845);
        for x in 0..world {
            let px = x as f64;
            let top = round(
                floor as f64 - 41. + (px / 31.).sin() * 1.6 + noise(px / 9., 0.) * 2.4
                    + smooth((shore - 8) as f64, (shore + 26) as f64, px) * 27.,
            );
            let path = base as f64 + 5. + (px / 24.).sin() * 1.5;
            let wide = 2.6 + noise(px / 6., 3.) * 1.4;
            for y in top..self.height {
                let py = y as f64;
                let depth = ((y - top) as f64 / 34.).min(1.);
                let shade = depth * 2.6 + fractal(px / 7., py / 3.2) * 2.6 - 0.7 + dither(x, y) * 0.8;
                let mut m = GRASS + shade.floor().clamp(0., 4.) as u8;
                if y == top {
                    m = GRASS + (hash(px, 5.) <= 0.4) as u8;
                }
                if x < shore + 4 && (py - path).abs() < wide {
                    m = PATH + (noise(px / 3., py) > 0.55) as u8;
                }
                g.set(px, py, m);
            }
            if hash(px, 8.) > 0.55 {
                g.set(px, top as f64 - 1., GRASS + 1);
            }
            if hash(px, 9.) > 0.93 && x < shore {
                g.set(px, top as f64 + 4. + hash(px, 10.) * 8., FLOWER + (hash(px, 11.) * 3.) as u8);
            }
        }

        // The woods behind the house, and one between places.
        for (f, tall) in [
            (0.012, 46), (0.036, 34), (0.128, 30), (0.255, 25), (0.405, 28), (0.418, 20), (0.505, 24), (0.655, 27), (0.668, 19),
        ] {
            g.tree(at(f), base as f64 - 8. + hash(tall as f64, 0.) * 3., tall);
        }

        // Health: home, and the night's sleep.
        let home = at(0.082);
        g.rect(home - 16, base - 17, 32, 17, b'c');
        for y in (0..17).step_by(4) {
            g.rect(home - 16, base - 14 + y, 32, 1, b'C');
        }
        g.rect(home - 16, base - 1, 32, 2, b'G');
        g.rect(home + 8, base - 36, 5, 10, b'G');
        g.rect(home + 7, base - 37, 7, 2, b'd');
        for d in 0..15 {
            let half = 7. + d as f64 * 0.95;
            for i in steps(-round(half) as f64, half) {
                let dark = d == 14 || (d % 3 == 2 && hash(i, d as f64) > 0.25);
                g.set(home as f64 + i, (base - 31 + d) as f64, ink(if dark { b'R' } else { b'r' }));
            }
        }
        g.pane(home - 13, base - 12);
        g.pane(home + 7, base - 12);
        g.rect(home - 4, base - 12, 8, 12, b'D');
        g.rect(home - 3, base - 11, 6, 11, b'o');
        g.rect(home + 1, base - 6, 1, 1, b'w');

        // Tasks: the board, with its columns.
        let board = at(0.2);
        g.rect(board - 13, base - 22, 2, 23, b'D');
        g.rect(board + 11, base - 22, 2, 23, b'D');
        g.rect(board - 15, base - 25, 30, 2, b'R');
        g.rect(board - 14, base - 26, 28, 1, b'r');
        g.rect(board - 12, base - 22, 24, 15, b'L');
        g.rect(board - 11, base - 21, 22, 13, b'w');
        for (x, y, c) in [(-10, 0, b'b'), (-10, 4, b'o'), (-10, 8, b'b'), (-3, 0, b'n'), (-3, 4, b'y'), (4, 0, b't')] {
            g.rect(board + x, base - 20 + y, 6, 3, c);
        }

        // Meals: a table under a parasol, beside the vegetables.
        let table = at(0.325);
        for d in 0..7 {
            let half = (1. - ((6 - d) as f64 / 7.2).powi(2)).sqrt() * 15.;
            for i in steps(-round(half) as f64, half) {
                let stripe = ((i / half + 1.) * 3.).floor() as i32 & 1 == 1;
                g.set(table as f64 + i, (base - 29 + d) as f64, ink(if stripe { b'y' } else { b'w' }));
            }
        }
        g.rect(table, base - 31, 1, 31, b'D');
        g.rect(table - 11, base - 10, 23, 2, b'L');
        g.rect(table - 11, base - 8, 23, 1, b'D');
        g.rect(table - 9, base - 7, 2, 7, b'D');
        g.rect(table + 8, base - 7, 2, 7, b'D');
        g.rect(table + 3, base - 14, 6, 4, b'r');
        g.rect(table + 2, base - 14, 8, 1, b'R');
        g.rect(table - 8, base - 11, 5, 1, b'w');
        for r in 0..2 {
            for i in 0..6 {
                let (x, y) = (table + 18 + i * 3, base - 4 + r * 4);
                g.rect(x - 1, y + 1, 3, 1, b'D');
                for (dx, dy) in [(0, 0), (0, -1), (-1, -1), (1, -2)] {
                    g.rect(x + dx, y + dy, 1, 1, b'g');
                }
                if r == 1 {
                    g.rect(x + 1, y, 1, 1, b'e');
                }
            }
        }

        // Workout: the rack and its mat.
        let rack = at(0.462);
        g.rect(rack - 13, base, 27, 2, b'd');
        for s in [-10, 9] {
            g.rect(rack + s, base - 19, 2, 19, b'M');
            g.rect(rack + s - 1, base - 1, 4, 1, b'M');
        }
        g.rect(rack - 10, base - 20, 21, 1, b'M');
        g.rect(rack + 17, base - 5, 3, 5, b'o');
        g.rect(rack + 20, base - 3, 4, 1, b'm');
        g.rect(rack + 24, base - 5, 3, 5, b'o');

        // Network: a fire, and room round it.
        let fire = at(0.592);
        for (bench, end) in [(-20, -21), (9, 21)] {
            g.rect(fire + bench, base - 3, 13, 3, b'W');
            g.rect(fire + bench, base - 1, 13, 1, b'D');
            g.rect(fire + end, base - 3, 2, 3, b'L');
        }
        g.rect(fire - 5, base + 1, 11, 1, b'G');
        for i in [-6, -3, 3, 6] {
            g.rect(fire + i, base, 2, 2, b'G');
        }
        g.rect(fire - 4, base - 1, 9, 1, b'D');
        g.rect(fire - 2, base - 2, 6, 1, b'W');

        // Lists: a film outside.
        let film = at(0.74);
        g.rect(film - 17, base - 30, 2, 31, b'D');
        g.rect(film + 16, base - 30, 2, 31, b'D');
        g.rect(film - 18, base - 31, 37, 23, b'k');
        g.rect(film - 16, base - 29, 33, 19, b'G');
        g.rect(film - 9, base - 1, 18, 1, b'W');
        g.rect(film - 7, base, 1, 2, b'D');
        g.rect(film + 6, base, 1, 2, b'D');

        // Mind: the end of the jetty.
        let (dock, deck) = (shore + 2, base - 3);
        let end = (world - 3).min(dock + 46);
        for x in (dock + 3..end).step_by(11) {
            g.rect(x, deck + 2, 2, 11, b'D');
        }
        g.rect(dock - 8, deck, end - dock + 8, 2, b'L');
        for x in (dock - 8..end).step_by(4) {
            g.rect(x, deck, 1, 2, b'W');
        }
        g.rect(dock - 8, deck + 2, end - dock + 8, 1, b'D');

        g.tree(world - 5, (floor - 8) as f64, 40);
        for (f, up, r) in [(0.004, 9, 9), (0.036, 6, 6), (0.27, 5, 4), (0.665, 5, 5), (0.985, 7, 9), (0.94, 4, 5)] {
            g.bush(at(f), floor - up, r);
        }

        self.front = g.cells;
        let stand = [home, board + 17, table - 6, rack, fire - 13, film, end - 11];
        self.places = Places { base, deck, home, table, rack, fire, film, stand };
    }

    // -------------------------------------------------------------- What moves

    /// Lights one pixel of the screen up. `as u8` stops at 255.
    fn add(&mut self, i: usize, c: Rgb) {
        let old = self.pixels[i].to_le_bytes();
        self.pixels[i] = pack(std::array::from_fn(|j| old[j] as f64 + c[j]));
    }
    fn put(&mut self, x: f64, y: f64, c: u32) {
        let (x, y) = (round(x), round(y));
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            self.pixels[(y * self.width + x) as usize] = c;
        }
    }
    fn is_sky(&self, i: usize) -> bool {
        self.back.get(i).is_some_and(|m| *m as usize <= SKY)
    }
    fn in_sky(&mut self, x: f64, y: f64, c: u32) {
        let (x, y) = (round(x), round(y));
        if x >= 0 && x < self.width && y >= 0 && y < self.horizon {
            let i = (y * self.width + x) as usize;
            if self.is_sky(i) {
                self.pixels[i] = c;
            }
        }
    }
    fn ink(&self, letter: u8) -> u32 {
        self.lut[ink(letter) as usize]
    }
    fn draw(&mut self, sprite: &[Sprite], x: f64, foot: f64, look: Look) {
        let rows: i32 = sprite.iter().map(|part| part.len() as i32).sum();
        let wide = sprite[0][0].len() as i32;
        for (j, row) in sprite.iter().flat_map(|part| part.iter()).enumerate() {
            for i in 0..wide {
                let letter = match row.as_bytes()[if look.flip { wide - 1 - i } else { i } as usize] {
                    b'.' => continue,
                    b'o' => look.dress[0],
                    b'O' => look.dress[1],
                    b'h' => look.dress[2],
                    other => other,
                };
                let (px, py) = (round(x) - (wide >> 1) + i, round(foot) - rows + j as i32);
                if look.solid > dither(px, py) {
                    self.put((px - self.cam) as f64, py as f64, self.ink(letter));
                }
            }
        }
    }
    fn block(&mut self, x: i32, y: i32, w: i32, h: i32, letter: u8) {
        for j in 0..h {
            for i in 0..w {
                self.put((x + i - self.cam) as f64, (y + j) as f64, self.ink(letter));
            }
        }
    }
    fn glow(&mut self, x: f64, y: f64, r: i32, colour: Rgb, power: f64) {
        if power <= 0.01 {
            return;
        }
        let (x, y) = (round(x) - self.cam, round(y));
        for j in (-r).max(-y)..=r.min(self.height - 1 - y) {
            for i in (-r).max(-x)..=r.min(self.width - 1 - x) {
                let v = 1. - (i as f64).hypot(j as f64 * 1.25) / r as f64;
                if v <= 0. {
                    continue;
                }
                // Steps, not a smooth fade: this is pixel art.
                let k = (v * 5. + dither(x + i, y + j)).floor() / 5. * power;
                if k > 0. {
                    self.add(((y + j) * self.width + x + i) as usize, colour.map(|c| c * k));
                }
            }
        }
    }

    /// The sun or the moon, `part` of the way over the sky.
    fn disc(&mut self, part: f64, r: i32, colour: u32, halo: Rgb, power: f64, crescent: bool) {
        if !(0. ..=1.).contains(&part) {
            return;
        }
        let x = round(self.width as f64 * mix(0.1, 0.9, part));
        let y = round(self.horizon as f64 + 3. - (part * PI).sin() * self.horizon as f64 * 0.74);
        let (reach, size) = (r * 5, r as f64);
        for py in (y - reach).max(0)..=(y + reach).min(self.horizon - 1) {
            for px in (x - reach).max(0)..=(x + reach).min(self.width - 1) {
                let (i, j) = ((px - x) as f64, (py - y) as f64);
                let (d, at) = (i.hypot(j), (py * self.width + px) as usize);
                if d > reach as f64 || !self.is_sky(at) {
                    continue;
                }
                let k = (1. - d / reach as f64).powi(2) * power;
                let step = (k * 9. + dither(px, py)).floor() / 9.;
                self.add(at, halo.map(|c| c * step));
                if d <= size && !(crescent && (i - size * 0.55).hypot(j + size * 0.3) < size * 0.92) {
                    self.pixels[at] = colour;
                }
            }
        }
    }

    fn heavens(&mut self, h: f64) {
        let now = self.now;
        let (w, wide, deep) = (self.width as usize, self.width as f64, self.horizon as f64);
        let night = clamp(1. - smooth(5.2, 6.6, h) + smooth(19.6, 22., h));
        if night > 0. {
            for n in 0..self.dust.len() {
                let (i, v) = self.dust[n];
                if self.is_sky(i) {
                    self.add(i, [46. * v * night, 34. * v * night, 62. * v * night]);
                }
            }
            for n in 0..self.stars.len() {
                let Star { x, y, size, beat } = self.stars[n];
                let i = y as usize * w + x as usize;
                if !self.is_sky(i) {
                    continue;
                }
                let v = night * (0.35 + 0.65 * size) * (0.72 + 0.28 * (now * 1.7 + beat).sin()) * 215.;
                self.add(i, [v, v * 0.95, v]);
                if size > 0.965 && x > 0 && x < self.width - 1 && y > 0 {
                    for n in [i - 1, i + 1, i - w, i + w] {
                        self.add(n, [v * 0.3, v * 0.32, v * 0.45]);
                    }
                }
            }
        }
        let day = (h - 6.2) / 14.;
        let low = 1. - (clamp(day) * PI).sin();
        let sun = pack(mix3([255., 250., 226.], [255., 214., 140.], low));
        self.disc(day, 10, sun, [255., mix(200., 120., low), mix(140., 50., low)], 0.8, false);
        let moon = pack([244., 238., 220.]);
        self.disc((h + 24. - 19.8) % 24. / 9.4, 8, moon, [120., 130., 190.], 0.45 * night, true);
        // Clouds, lit by the horizon.
        let (top, under) = (self.lut[SKY - 1], self.lut[round(SKY as f64 * 0.8) as usize]);
        let clouds = std::mem::take(&mut self.clouds);
        for (c, shape) in clouds.iter().enumerate() {
            let c = c as f64;
            let x = (hash(c, 72.) * (wide + 160.) + now * (0.7 + hash(c, 73.))) % (wide + 160.) - 80.;
            let y = deep - 24. - hash(c, 74.) * (deep * 0.42).min(90.);
            for (i, j) in shape {
                self.in_sky(x + i, y + j, if *j < 0. { top } else { under });
            }
        }
        self.clouds = clouds;
        // Birds while it is light.
        if night < 0.1 {
            for b in 0..5 {
                let n = b as f64;
                let x = (now * 9. + n * 8. + (b & 1) as f64 * 5.) % (wide + 60.) - 30.;
                let y = deep - 62. + (n - 2.).abs() * 5. + (now + n).sin() * 2.;
                let up = if (now * 7. + n).sin() > 0. { -1. } else { 0. };
                for (i, j) in [(-2., up), (-1., 0.), (0., 0.), (1., 0.), (2., up)] {
                    if i != 0. || up != 0. {
                        self.in_sky(x + i, y + j, self.ink(b'k'));
                    }
                }
            }
        }
    }

    fn lake(&mut self) {
        let (now, w) = (self.now, self.width as usize);
        let step = (now * 2.5).floor();
        if self.glints_at != Some(step) {
            self.glints_at = Some(step);
            // Short glints that come and go along each row.
            for (i, glint) in self.glints.iter_mut().enumerate() {
                let (d, x) = ((i / w) as f64, (i % w) as f64);
                let wave = noise((x + d * 13.) / (4. + d * 0.35), d * 3.1 + step * 0.21);
                *glint = if wave > 0.78 { 2 } else if wave < 0.2 { 0 } else { 1 };
            }
        }
        // What the water makes of each value of red, green and blue, for the three kinds of glint.
        let light = self.light;
        let water: [[[u8; 256]; 3]; 3] = std::array::from_fn(|glint| {
            std::array::from_fn(|j| {
                std::array::from_fn(|v| (v as f64 * [0.6, 0.76, 1.12][glint] + light[j] * [4., 16., 30.][j]) as u8)
            })
        });
        let horizon = self.horizon as usize;
        // The far shore of the lake is copied from above it, so each row reads only finished ones.
        for y in horizon..self.height as usize {
            let d = (y - horizon) as f64;
            let from = round(horizon as f64 - 1. - d * 1.5).max(0) as usize * w;
            let sway = round((d * 1.1 - now * 1.6).sin() * (0.6 + d * 0.07) + (d * 0.43 + now * 0.9).sin() * d * 0.05);
            for x in 0..w {
                let c = self.pixels[from + (x as i32 + sway).clamp(0, w as i32 - 1) as usize].to_le_bytes();
                let table = &water[self.glints[(y - horizon) * w + x] as usize];
                self.pixels[y * w + x] =
                    u32::from_le_bytes([table[0][c[0] as usize], table[1][c[1] as usize], table[2][c[2] as usize], 255]);
            }
        }
    }

    fn film(&mut self, on: f64) {
        if on < 0.02 {
            return;
        }
        let (now, lx, base) = (self.now, self.places.film, self.places.base);
        let scene = (now / 2.4).floor() as usize % 3;
        let sky = [[242., 160., 200.], [255., 168., 88.], [110., 190., 225.]][scene];
        let land = [[110., 52., 110.], [120., 42., 34.], [26., 70., 104.]][scene];
        for j in 0..19 {
            for i in 0..33 {
                let (x, y) = (lx - 16 + i, base - 29 + j);
                let hill = 12. - noise((i as f64 + now * 5.) / 7., scene as f64 * 5.) * 6.;
                let c = if !(2..=16).contains(&j) {
                    [16., 12., 14.]
                } else if j as f64 > hill {
                    land
                } else if (i as f64 - 22.).hypot(j as f64 - 6.) < 3.4 {
                    [255., 244., 214.]
                } else {
                    mix3(sky, [255.; 3], (18 - j) as f64 / 60.)
                };
                if on > dither(x, y) {
                    self.put((x - self.cam) as f64, y as f64, pack(c));
                }
            }
        }
        self.glow(lx as f64, (base - 12) as f64, 38, sky, 0.3 * on * (0.9 + 0.1 * (now * 9.).sin()));
    }

    fn fire(&mut self, on: f64) {
        if on < 0.02 {
            return;
        }
        let (now, fx, base) = (self.now, self.places.fire, self.places.base as f64);
        let left = (fx - self.cam) as f64;
        let flick = (now * 9.).floor();
        for i in -4..=4 {
            let i = i as f64;
            let tall = (10. - i * i * 0.55) * (0.6 + hash(i, flick) * 0.55) * on;
            for j in 0..tall.ceil() as i32 {
                let v = j as f64 / tall + i.abs() * 0.09;
                let c = if v < 0.35 { [255., 244., 190.] } else if v < 0.65 { [255., 190., 70.] } else { [255., 106., 26.] };
                let lick = if j > 5 { round((now * 8. + j as f64).sin()) } else { 0 };
                self.put(left + i + lick as f64, base - 2. - j as f64, pack(c));
            }
        }
        for s in 0..6 {
            let s = s as f64;
            let life = (now * 0.5 + hash(s, 90.)) % 1.;
            self.put(left + (life * 7. + s).sin() * 4., base - 10. - life * 26., pack([255., 170. - life * 90., 60.]));
        }
        self.glow(fx as f64, base - 4., 44, [255., 120., 40.], 0.5 * on * (0.88 + 0.12 * hash(flick, 3.)));
    }

    fn puffs(&mut self, x: i32, y: i32, n: i32, rise: f64) {
        for s in 0..n {
            let s = s as f64;
            let life = (self.now * 0.22 + s / n as f64) % 1.;
            let r = 1. + life * 2.6;
            for j in steps(-r, r) {
                for i in steps(-r, r) {
                    let px = round(x as f64 + (life * 5. + s).sin() * 2. + life * 7. + i);
                    let py = round(y as f64 - life * rise + j);
                    if i * i + j * j <= r * r && (1. - life) * 0.75 > dither(px, py) {
                        self.put((px - self.cam) as f64, py as f64, self.ink(b'w'));
                    }
                }
            }
        }
    }

    // -------------------------------------------------------------- The day

    /// Where the person is, how far on the way there, and how solid. Moves the camera with them.
    fn person(&mut self) -> (f64, f64, f64, bool) {
        let to = self.places.stand[self.stop.unwrap_or(0)];
        // Home is too far to walk back to: the person is gone from one place and there in the other.
        let jump = to < self.from;
        let (from, to) = (self.from as f64, to as f64);
        let k = clamp(self.clock / if jump { 2. } else { ((to - from) / PACE).max(0.01) });
        let x = if !jump { mix(from, to, k) } else if k < 0.5 { from } else { to };
        let solid = match (self.stop, jump) {
            (None, true) if k < 0.5 => 1. - k * 2.,
            (None, _) => 0.,
            (_, true) => (k * 2. - 1.).abs(),
            (_, false) => 1.,
        };
        self.cam = round((x - self.width as f64 * 0.5).clamp(0., (self.world - self.width) as f64));
        (x, k, solid, jump)
    }

    fn act(&mut self, (x, k, solid, jump): (f64, f64, f64, bool)) {
        if solid == 0. {
            return;
        }
        let now = self.now;
        let base = self.places.base as f64;
        let deck = smooth(self.places.stand[6] as f64 - 40., self.places.stand[6] as f64 - 28., x);
        let foot = mix(base + 5., self.places.deck as f64, deck);
        if !jump && k < 1. {
            return self.draw(WALK[(self.clock * 7.) as usize & 1], x, foot, PLAIN);
        }
        let look = Look { solid, ..PLAIN };
        let beat = now * 1.1 % 2.;
        match self.stop.filter(|_| k >= 0.5) {
            Some(0) => self.draw(if beat < 1. { WAVE } else { STAND }, x, foot, look),
            Some(1) => self.draw(if beat < 1.3 { REACH } else { STAND }, x, foot, Look { flip: true, ..look }),
            Some(2) => self.draw(SIT, x, base + 2., look),
            Some(3) => {
                let down = now * 0.55 % 1. > 0.5;
                let (rack, y) = (self.places.rack, self.places.base - if down { 7 } else { 10 });
                self.draw(if down { DOWN } else { UP }, rack as f64, base, look);
                if solid < 0.5 {
                    return;
                }
                self.block(rack - 13, y, 27, 1, b'm');
                for (s, end) in [(-13, -1), (11, 2)] {
                    self.block(rack + s, y - 4, 2, 9, b'o');
                    self.block(rack + s + end, y - 2, 1, 5, b'O');
                }
            }
            Some(4) => self.draw(SIT, x, base + 1., look),
            Some(5) => self.draw(AWAY, x, base, look),
            Some(6) => {
                // Four seconds in, four out: the exercise on the phone.
                let breath = 0.5 - 0.5 * (now * PI / 4.).cos();
                let warm = [255., 150., 70.];
                self.glow(x, foot - 7., round(13. + breath * 14.), warm, (0.34 + breath * 0.34) * solid);
                self.draw(LOTUS, x, foot - if breath > 0.5 { 1. } else { 0. }, look);
                self.glow(x, foot - 7., 11, warm, 0.3 * solid);
            }
            _ => self.draw(STAND, x, foot, look),
        }
    }

    /// Whoever just looked finds the person there already, not on the way.
    pub fn settle(&mut self, hour: f64) {
        self.stop = HOURS.iter().rposition(|t| *t <= hour);
        self.from = self.places.stand[self.stop.unwrap_or(0)];
        self.clock = 99.;
    }

    /// Draws the valley at this hour of the day, `dt` seconds after the last frame.
    pub fn tick(&mut self, hour: f64, dt: f64) {
        self.now += dt;
        self.clock += dt;
        let stop = HOURS.iter().rposition(|t| *t <= hour);
        if stop != self.stop {
            self.from = self.places.stand[self.stop.unwrap_or(0)];
            self.stop = stop;
            self.clock = 0.;
        }

        let h = hour;
        let (now, w) = (self.now, self.width as usize);
        let Places { base, home, table, fire, .. } = self.places;
        self.colours(h);
        let person = self.person();
        for (pixel, m) in self.pixels.iter_mut().zip(&self.back[..w * self.horizon as usize]) {
            *pixel = self.lut[*m as usize];
        }
        self.heavens(h);
        // The neighbours' lights, across the water.
        if self.lamps > 0.3 {
            for i in 0..9 {
                let i = i as f64;
                if hash(i, 50.) < self.lamps {
                    let x = w as f64 * (0.4 + hash(i, 51.) * 0.34);
                    self.put(x, self.horizon as f64 - 2. - hash(i, 52.) * 4., pack([255., 205., 120.]));
                }
            }
        }
        self.lake();
        let rows = self.pixels[(self.height - FH) as usize * w..].chunks_exact_mut(w);
        for (row, cells) in rows.zip(self.front.chunks_exact(self.world as usize)) {
            for (pixel, m) in row.iter_mut().zip(&cells[self.cam as usize..]) {
                if *m != 0 {
                    *pixel = self.lut[*m as usize];
                }
            }
        }
        if h > 6. && h < 11. {
            self.puffs(home + 10, base - 39, 5, 26.);
        }
        if h > 11.5 && h < 15. {
            self.puffs(table + 6, base - 16, 3, 9.);
        }
        self.film(smooth(20., 21.2, h) * (1. - smooth(22.9, 23.6, h)));
        let evening = smooth(17.9, 19.2, h) * (1. - smooth(22.2, 23., h));
        if evening > 0. {
            for (x, dress) in [(12, *b"tTk"), (21, *b"vVD")] {
                self.draw(SIT, (fire + x) as f64, base as f64 + 1., Look { flip: true, solid: evening, dress });
            }
        }
        self.act(person);
        self.fire(evening);
        if self.lamps > 0.05 {
            for s in [-10, 10] {
                self.glow((home + s) as f64, (base - 9) as f64, 17, [255., 160., 70.], 0.32 * self.lamps);
            }
        }
        // Fireflies once it is dark.
        if smooth(19.8, 21.4, h) + 1. - smooth(5., 6.4, h) > 0.1 {
            for i in 0..26 {
                let i = i as f64;
                if (now * 1.3 + hash(i, 60.) * 9.).sin() < 0.2 {
                    continue;
                }
                let x = hash(i, 61.) * self.world as f64 + (now * 0.5 + i).sin() * 6. - self.cam as f64;
                let y = self.height as f64 - 14. - hash(i, 62.) * 30. + (now * 0.8 + i * 2.).sin() * 3.;
                self.put(x, y, pack([225., 235., 120.]));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(hour: f64, screen: (f64, f64, f64)) -> Valley {
        let (mut valley, _) = Valley::new(screen.0, screen.1, screen.2);
        valley.settle(hour);
        valley.tick(hour, 0.);
        valley
    }

    #[test]
    fn fills_every_screen_at_every_hour() {
        for screen in [(1728., 1117., 2.), (3440., 1440., 1.), (1080., 1920., 1.), (800., 600., 1.5), (640., 200., 1.)] {
            for half in 0..48 {
                let valley = at(half as f64 / 2., screen);
                assert!(valley.pixels.iter().all(|p| p >> 24 == 255), "a hole at {} on {screen:?}", half as f64 / 2.);
            }
        }
    }

    #[test]
    fn goes_through_a_whole_day_without_a_stop() {
        let (mut valley, _) = Valley::new(1080., 1920., 1.);
        for second in 0..24 * 60 {
            valley.tick(second as f64 / 60., 0.2);
        }
        assert_eq!(valley.stop, Some(6));
    }

    /// The sum of a frame that was compared, pixel by pixel, with the JavaScript this comes from.
    #[test]
    #[cfg(target_os = "macos")]
    fn draws_the_same_picture() {
        let sum = at(12.6, (1728., 1117., 2.)).pixels.iter().fold(0u32, |sum, p| sum.wrapping_mul(31).wrapping_add(*p));
        assert_eq!(sum, 516115157);
    }

    #[test]
    fn noon_is_brighter_than_night() {
        let light = |hour| at(hour, (1728., 1117., 2.)).pixels.iter().map(|p| (p >> 8 & 255) as u64).sum::<u64>();
        assert!(light(12.5) > light(3.) * 2);
    }
}
