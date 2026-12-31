//! What every scene is drawn with: numbers, colours, and a canvas with the things of the sky.

use std::f64::consts::PI;

pub type Rgb = [f64; 3];

/// Colour numbers 1 to 48 are the sky, from its top to the horizon; 0 is nothing.
pub const SKY: usize = 48;
/// Rows under what matters, so the Dock or the taskbar covers no one.
pub const LIFT: i32 = 26;
/// The fewest rows a scene is drawn on.
pub const LOWEST: i32 = 130 + LIFT;

pub trait Scene {
    fn canvas(&self) -> &Canvas;
    /// Whoever just looked finds things under way already, not on the way there.
    fn settle(&mut self, _hour: f64) {}
    /// Draws the scene at this hour of the day, `dt` seconds after the last frame.
    fn tick(&mut self, hour: f64, dt: f64);
}

// ------------------------------------------------------------------ Helpers

pub fn clamp(v: f64) -> f64 {
    v.clamp(0., 1.)
}
pub fn mix(a: f64, b: f64, k: f64) -> f64 {
    a + (b - a) * k
}
pub fn mix3(a: Rgb, b: Rgb, k: f64) -> Rgb {
    [mix(a[0], b[0], k), mix(a[1], b[1], k), mix(a[2], b[2], k)]
}
pub fn smooth(a: f64, b: f64, v: f64) -> f64 {
    let k = clamp((v - a) / (b - a));
    k * k * (3. - 2. * k)
}
pub fn round(v: f64) -> i32 {
    (v + 0.5).floor() as i32
}
pub fn hex(c: u32) -> Rgb {
    [(c >> 16 & 255) as f64, (c >> 8 & 255) as f64, (c & 255) as f64]
}
/// A colour as it lies in memory: red, green, blue, 255. `as u8` keeps it within 0 and 255.
pub fn pack(c: Rgb) -> u32 {
    u32::from_le_bytes([c[0] as u8, c[1] as u8, c[2] as u8, 255])
}
pub fn dither(x: i32, y: i32) -> f64 {
    const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    (BAYER[((y & 3) << 2 | x & 3) as usize] as f64 + 0.5) / 16.
}
/// The same valley on every visit.
pub fn hash(x: f64, y: f64) -> f64 {
    let n = (x as i32).wrapping_mul(374761393).wrapping_add((y as i32).wrapping_mul(668265263)) as u32;
    let n = (n ^ n >> 13).wrapping_mul(1274126177);
    (n ^ n >> 16) as f64 / 4294967296.
}
pub fn noise(x: f64, y: f64) -> f64 {
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (smooth(0., 1., x - i), smooth(0., 1., y - j));
    mix(mix(hash(i, j), hash(i + 1., j), u), mix(hash(i, j + 1.), hash(i + 1., j + 1.), u), v)
}
pub fn fractal(x: f64, y: f64) -> f64 {
    noise(x, y) * 0.55 + noise(x * 2.1, y * 2.1 + 9.) * 0.28 + noise(x * 4.3, y * 4.3 + 31.) * 0.17
}
/// `a`, `a + 1` and so on, up to `b`.
pub fn steps(a: f64, b: f64) -> impl Iterator<Item = f64> {
    (0..).map(move |n| a + n as f64).take_while(move |v| *v <= b)
}

/// Corners, in turn.
pub type Shape = &'static [(f64, f64)];

pub fn inside(shape: Shape, x: f64, y: f64) -> bool {
    let mut odd = false;
    for (i, a) in shape.iter().enumerate() {
        let b = shape[(i + 1) % shape.len()];
        if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
            odd = !odd;
        }
    }
    odd
}

/// What most of a pixel is, `size` wide from `x` and `y` on, in a picture whose colours are many times
/// smaller than it; 0 is nothing.
pub fn most(x: f64, y: f64, size: f64, picture: impl Fn(f64, f64) -> u8) -> u8 {
    const N: usize = 6;
    let part = |n: usize| (n as f64 + 0.5) / N as f64 * size;
    let seen: [u8; N * N] = std::array::from_fn(|i| picture(x + part(i % N), y + part(i / N)));
    if seen.iter().filter(|c| **c != 0).count() * 2 < N * N {
        return 0;
    }
    let often = |c: u8| seen.iter().filter(|s| **s == c).count();
    seen.iter().copied().filter(|c| *c != 0).max_by_key(|c| often(*c)).unwrap_or(0)
}

/// How much night there is, from 0 to 1.
pub fn night(h: f64) -> f64 {
    clamp(1. - smooth(5.2, 6.6, h) + smooth(19.6, 22., h))
}
/// How far the lamps are on, from 0 to 1.
pub fn lamps(h: f64) -> f64 {
    1. - smooth(6.6, 7.6, h) + smooth(17.8, 19.4, h)
}

/// Whether a cell of a still picture is sky.
pub fn is_sky(back: &[u8], i: usize) -> bool {
    back.get(i).is_some_and(|m| *m as usize <= SKY)
}

pub struct Star {
    x: i32,
    y: i32,
    size: f64,
    beat: f64,
}

pub fn stars(w: i32, rows: i32) -> Vec<Star> {
    (0..((w * rows) as f64 / 150.).ceil() as i32)
        .map(|i| i as f64)
        .map(|i| Star {
            x: (hash(i, 1.) * w as f64) as i32,
            y: (hash(i, 2.) * rows as f64 * 0.95) as i32,
            size: hash(i, 3.),
            beat: hash(i, 4.) * 6.3,
        })
        .collect()
}

/// Long thin clouds, each as its pixels round its middle.
pub type Streaks = Vec<Vec<(f64, f64)>>;

pub fn streaks() -> Streaks {
    (0..7)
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
        .collect()
}

/// A round light in the sky and the halo about it.
pub struct Disc {
    pub x: i32,
    pub y: i32,
    pub r: i32,
    pub colour: u32,
    /// How far the halo goes, its colour and its strength.
    pub reach: i32,
    pub halo: Rgb,
    pub power: f64,
    /// Steps in the halo: 9 with a dither between them, or fewer as plain rings.
    pub rings: Option<f64>,
    pub crescent: bool,
}

pub struct Canvas {
    pub width: i32,
    pub height: i32,
    /// The last frame, row by row: red, green, blue and 255 for each pixel.
    pub pixels: Vec<u32>,
}

impl Canvas {
    pub fn new(width: i32, height: i32) -> Self {
        Canvas { width, height, pixels: vec![0; (width * height) as usize] }
    }

    /// Lights one pixel up. `as u8` stops at 255.
    pub fn add(&mut self, i: usize, c: Rgb) {
        let old = self.pixels[i].to_le_bytes();
        self.pixels[i] = pack(std::array::from_fn(|j| old[j] as f64 + c[j]));
    }
    pub fn put(&mut self, x: f64, y: f64, c: u32) {
        let (x, y) = (round(x), round(y));
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            self.pixels[(y * self.width + x) as usize] = c;
        }
    }
    /// Like `put`, behind all that is not sky.
    pub fn put_in_sky(&mut self, back: &[u8], x: f64, y: f64, c: u32) {
        let (x, y) = (round(x), round(y));
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            let i = (y * self.width + x) as usize;
            if is_sky(back, i) {
                self.pixels[i] = c;
            }
        }
    }

    pub fn glow(&mut self, x: f64, y: f64, r: i32, colour: Rgb, power: f64) {
        if power <= 0.01 {
            return;
        }
        let (x, y) = (round(x), round(y));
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

    pub fn disc(&mut self, back: &[u8], disc: Disc) {
        let Disc { x, y, r, colour, reach, halo, power, rings, crescent } = disc;
        let size = r as f64;
        for py in (y - reach).max(0)..=(y + reach).min(self.height - 1) {
            for px in (x - reach).max(0)..=(x + reach).min(self.width - 1) {
                let (i, j) = ((px - x) as f64, (py - y) as f64);
                let (d, at) = (i.hypot(j), (py * self.width + px) as usize);
                if d > reach as f64 || !is_sky(back, at) {
                    continue;
                }
                let step = match rings {
                    None => ((1. - d / reach as f64).powi(2) * power * 9. + dither(px, py)).floor() / 9.,
                    Some(n) => ((1. - d / reach as f64) * n).ceil() / n * power,
                };
                self.add(at, halo.map(|c| c * step));
                if d <= size && !(crescent && (i - size * 0.55).hypot(j + size * 0.3) < size * 0.92) {
                    self.pixels[at] = colour;
                }
            }
        }
    }

    /// The sun from 6:12 to 20:12 and the moon from 19:48 to 5:12, on an arc `high` times the horizon.
    pub fn sun_and_moon(&mut self, back: &[u8], horizon: i32, high: f64, h: f64, night: f64) {
        self.sun(back, horizon, high, h, None);
        let part = (h + 24. - 19.8) % 24. / 9.4;
        if part <= 1. {
            let (x, y) = self.arc(horizon, high, part);
            let colour = pack([244., 238., 220.]);
            let halo = [120., 130., 190.];
            self.disc(back, Disc { x, y, r: 8, colour, reach: 40, halo, power: 0.45 * night, rings: None, crescent: true });
        }
    }
    pub fn sun(&mut self, back: &[u8], horizon: i32, high: f64, h: f64, rings: Option<f64>) {
        let part = (h - 6.2) / 14.;
        if !(0. ..=1.).contains(&part) {
            return;
        }
        let (x, y) = self.arc(horizon, high, part);
        let low = 1. - (part * PI).sin();
        let colour = pack(mix3([255., 250., 226.], [255., 214., 140.], low));
        let halo = [255., mix(200., 120., low), mix(140., 50., low)];
        let power = if rings.is_some() { 0.42 } else { 0.8 };
        self.disc(back, Disc { x, y, r: 10, colour, reach: 50, halo, power, rings, crescent: false });
    }
    fn arc(&self, horizon: i32, high: f64, part: f64) -> (i32, i32) {
        let y = horizon as f64 + 3. - (part * PI).sin() * horizon as f64 * high;
        (round(self.width as f64 * mix(0.1, 0.9, part)), round(y))
    }

    pub fn twinkle(&mut self, stars: &[Star], back: &[u8], now: f64, night: f64) {
        let w = self.width as usize;
        for Star { x, y, size, beat } in stars {
            let i = *y as usize * w + *x as usize;
            if !is_sky(back, i) {
                continue;
            }
            let v = night * (0.35 + 0.65 * size) * (0.72 + 0.28 * (now * 1.7 + beat).sin()) * 215.;
            self.add(i, [v, v * 0.95, v]);
            if *size > 0.965 && *x > 0 && *x < self.width - 1 && *y > 0 {
                for n in [i - 1, i + 1, i - w, i + w] {
                    self.add(n, [v * 0.3, v * 0.32, v * 0.45]);
                }
            }
        }
    }

    /// Clouds go by, lit by the horizon: `colours` are their tops and what is under them.
    pub fn drift(&mut self, clouds: &Streaks, back: &[u8], horizon: i32, now: f64, colours: [u32; 2]) {
        let (wide, deep) = (self.width as f64, horizon as f64);
        for (c, shape) in clouds.iter().enumerate() {
            let c = c as f64;
            let x = (hash(c, 72.) * (wide + 160.) + now * (0.7 + hash(c, 73.))) % (wide + 160.) - 80.;
            let y = deep - 24. - hash(c, 74.) * (deep * 0.42).min(90.);
            for (i, j) in shape {
                self.put_in_sky(back, x + i, y + j, colours[(*j >= 0.) as usize]);
            }
        }
    }

    pub fn birds(&mut self, back: &[u8], horizon: i32, now: f64, colour: u32) {
        for b in 0..5 {
            let n = b as f64;
            let x = (now * 9. + n * 8. + (b & 1) as f64 * 5.) % (self.width as f64 + 60.) - 30.;
            let y = horizon as f64 - 62. + (n - 2.).abs() * 5. + (now + n).sin() * 2.;
            let up = if (now * 7. + n).sin() > 0. { -1. } else { 0. };
            for (i, j) in [(-2., up), (-1., 0.), (0., 0.), (1., 0.), (2., up)] {
                if i != 0. || up != 0. {
                    self.put_in_sky(back, x + i, y + j, colour);
                }
            }
        }
    }
}
