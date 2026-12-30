//! What the scenes other than the valley stand on: a still picture of colour numbers, and the
//! colours of the hour for them.

use crate::art::*;

/// The colours at one hour. Between two, they mix.
pub struct Key {
    pub hour: f64,
    /// From the top to the horizon.
    pub sky: [u32; 5],
    /// What is farthest, and what is nearest.
    pub far: u32,
    pub near: u32,
    /// Clouds: under them, and where the light falls.
    pub cloud: [u32; 2],
    /// The light on what has a colour of its own.
    pub light: Rgb,
}

pub enum Paint {
    /// A place between near, 0, and far, 1. Below 0 it is darker than near.
    Depth(f64),
    /// A colour of its own, and how much of the distance lies over it.
    Lit(u32, f64),
    /// A colour by day, and another when the lamps are on.
    Lamp(u32, u32),
}

/// Colour numbers after the sky: five for clouds, then the paints of the scene.
pub const CLOUD: u8 = SKY as u8 + 1;
pub const PAINT: u8 = CLOUD + 5;

pub struct Stage {
    pub canvas: Canvas,
    pub back: Vec<u8>,
    pub lut: Vec<u32>,
    pub now: f64,
    pub night: f64,
    pub lamps: f64,
    /// The row where the sky ends.
    pub horizon: i32,
    stars: Vec<Star>,
    keys: &'static [Key],
    paints: &'static [Paint],
}

impl Stage {
    pub fn new(w: i32, h: i32, horizon: i32, keys: &'static [Key], paints: &'static [Paint]) -> Self {
        let (cx, deep) = (w as f64 * 0.5, horizon as f64);
        let mut back = vec![0; (w * h) as usize];
        for y in 0..h {
            for x in 0..w {
                let v = (y as f64 / deep).powf(1.1) - 0.12 * ((x as f64 - cx) / cx).powi(2);
                let last = (SKY - 1) as f64;
                back[(y * w + x) as usize] = 1 + (v * last + dither(x, y)).floor().clamp(0., last) as u8;
            }
        }
        Stage {
            canvas: Canvas::new(w, h),
            back,
            lut: vec![0; PAINT as usize + paints.len()],
            now: 3.,
            night: 0.,
            lamps: 0.,
            horizon,
            stars: stars(w, horizon),
            keys,
            paints,
        }
    }

    pub fn set(&mut self, x: i32, y: i32, cell: u8) {
        let (w, h) = (self.canvas.width, self.canvas.height);
        if x >= 0 && x < w && y >= 0 && y < h {
            self.back[(y * w + x) as usize] = cell;
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, cell: u8) {
        for j in 0..h {
            for i in 0..w {
                self.set(x + i, y + j, cell);
            }
        }
    }
    /// Land from `top` down to the last row.
    pub fn land(&mut self, top: impl Fn(f64) -> f64, cell: u8) {
        for x in 0..self.canvas.width {
            let y = round(top(x as f64)).max(0);
            self.rect(x, y, 1, self.canvas.height - y, cell);
        }
    }
    /// The outline of a pine, in tiers that grow with it.
    pub fn pine(&mut self, x: i32, foot: i32, tall: i32, cell: u8) {
        let tier = (tall / 8).max(4);
        self.rect(x - tall / 50, foot - tall / 9, 1 + tall / 25, tall / 9 + 2, cell);
        for d in 0..tall - tall / 12 {
            let ragged = hash((x + d / 2) as f64, d as f64) * tall as f64 * 0.03;
            let half = d as f64 * 0.17 + (d % tier) as f64 / tier as f64 * (2. + d as f64 * 0.13) - ragged;
            let half = round(half.max(0.));
            self.rect(x - half, foot - tall + d, half * 2 + 1, 1, cell);
        }
    }
    /// Draws a silhouette on the frame, its left side at `x`.
    pub fn draw(&mut self, rows: &[&str], x: f64, foot: f64, cell: u8) {
        let colour = self.lut[cell as usize];
        for (j, row) in rows.iter().enumerate() {
            for (i, c) in row.bytes().enumerate() {
                if c == b'#' {
                    self.canvas.put(x + i as f64, foot - rows.len() as f64 + j as f64, colour);
                }
            }
        }
    }

    /// Starts a frame: the colours of the hour, the still picture in them, and the stars.
    pub fn begin(&mut self, h: f64, dt: f64) {
        self.now += dt;
        self.night = night(h);
        self.lamps = lamps(h);
        let at = self.keys.iter().rposition(|k| k.hour <= h).unwrap_or(0).min(self.keys.len() - 2);
        let (a, b) = (&self.keys[at], &self.keys[at + 1]);
        let k = clamp((h - a.hour) / (b.hour - a.hour));
        let blend = |a: u32, b: u32| mix3(hex(a), hex(b), k);
        for i in 0..SKY {
            let v = i as f64 / (SKY - 1) as f64 * 4.;
            let s = (v as usize).min(3);
            self.lut[i + 1] = pack(mix3(blend(a.sky[s], b.sky[s]), blend(a.sky[s + 1], b.sky[s + 1]), v - s as f64));
        }
        let (under, top) = (blend(a.cloud[0], b.cloud[0]), blend(a.cloud[1], b.cloud[1]));
        for i in 0..5 {
            self.lut[CLOUD as usize + i] = pack(mix3(under, top, i as f64 / 4.));
        }
        let (far, near, light) = (blend(a.far, b.far), blend(a.near, b.near), mix3(a.light, b.light, k));
        for (i, paint) in self.paints.iter().enumerate() {
            let lit = |c: u32| -> Rgb { let c = hex(c); std::array::from_fn(|j| c[j] * light[j]) };
            self.lut[PAINT as usize + i] = pack(match *paint {
                Paint::Depth(d) if d < 0. => near.map(|c| c * (1. + d)),
                Paint::Depth(d) => mix3(near, far, d),
                Paint::Lit(c, haze) => mix3(lit(c), far, haze),
                Paint::Lamp(day, on) => mix3(lit(day), hex(on), self.lamps),
            });
        }
        for (pixel, cell) in self.canvas.pixels.iter_mut().zip(&self.back) {
            *pixel = self.lut[*cell as usize];
        }
        if self.night > 0. {
            self.canvas.twinkle(&self.stars, &self.back, self.now, self.night);
        }
    }

    /// A star falls now and then, once it is dark.
    pub fn meteor(&mut self) {
        let (turn, t) = ((self.now / 11.).floor(), self.now % 11.);
        if self.night < 0.5 || t > 0.9 {
            return;
        }
        let (w, h) = (self.canvas.width as f64, self.horizon as f64);
        let (x, y) = (w * (0.15 + hash(turn, 80.) * 0.8) - t * 90., h * (0.05 + hash(turn, 81.) * 0.35) + t * 45.);
        for i in 0..18 {
            let (px, py) = (round(x + i as f64), round(y - i as f64 * 0.5));
            let at = (py * self.canvas.width + px) as usize;
            if px >= 0 && px < self.canvas.width && py >= 0 && is_sky(&self.back, at) {
                let v = (1. - i as f64 / 18.) * (1. - t / 0.9) * 230.;
                self.canvas.add(at, [v, v, v]);
            }
        }
    }
}

/// Heavy clouds as one wide picture that goes round: 0 is sky, 1 to 5 a colour from `CLOUD` on.
pub struct Bank {
    width: i32,
    cells: Vec<u8>,
}

impl Bank {
    /// `thick` says, from the top of the sky at 0 to the horizon at 1, how much of it is cloud.
    pub fn new(w: i32, rows: i32, size: (f64, f64), seed: f64, thick: impl Fn(f64) -> f64) -> Self {
        let width = w + w / 2;
        let seam = width as f64 * 0.3;
        let at = |x: f64, y: f64| {
            let f = |x: f64| fractal(x / size.0 + seed, y / size.1 + seed) * 0.86 + noise(x / size.0 * 9., y / size.1 * 9.) * 0.14;
            // Its end flows into its beginning.
            mix(f(x), f(x - width as f64), smooth(width as f64 - seam, width as f64, x))
        };
        let mut cells = vec![0; (width * rows) as usize];
        for y in 0..rows {
            let cover = thick(y as f64 / rows as f64);
            for x in 0..width {
                let (px, py) = (x as f64, y as f64);
                let v = at(px, py) - 1. + cover;
                if v * 14. > dither(x, y) {
                    // Bright where the cloud ends towards the light, dark in its belly.
                    let edge = at(px, py) - at(px + 2., py - size.1 * 0.22);
                    let shade = 2.6 + edge * 17. - v * 5. + dither(x, y);
                    cells[(y * width + x) as usize] = 1 + shade.floor().clamp(0., 4.) as u8;
                }
            }
        }
        Bank { width, cells }
    }

    pub fn draw(&self, stage: &mut Stage, speed: f64) {
        let shift = (stage.now * speed) as usize % self.width as usize;
        let (w, row) = (stage.canvas.width as usize, self.width as usize);
        for (y, cells) in self.cells.chunks_exact(row).enumerate() {
            let still = &stage.back[y * w..][..w];
            let pixels = &mut stage.canvas.pixels[y * w..][..w];
            for ((pixel, cell), back) in pixels.iter_mut().zip(cells[shift..].iter().chain(cells)).zip(still) {
                if *cell != 0 && *back as usize <= SKY {
                    *pixel = stage.lut[(CLOUD - 1 + cell) as usize];
                }
            }
        }
    }
}
