//! A river in autumn, on its way from the mountains to a covered bridge.

use crate::art::*;
use crate::stage::*;

const NIGHT: Key = Key {
    hour: 0., sky: [0x080c26, 0x10183e, 0x1c2a58, 0x2c4070, 0x425a88], far: 0x3a5078, near: 0x0a0e20,
    cloud: [0x243258, 0x4a6090], light: [0.27, 0.33, 0.56],
};
const NOON: Key = Key {
    hour: 9.5, sky: [0x3c88cc, 0x62a8dc, 0x94c8e8, 0xc4e2f0, 0xf0f0e0], far: 0xb4cce0, near: 0x2a2024,
    cloud: [0xc4d8e8, 0xffffff], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key {
        hour: 7., sky: [0x5478b4, 0x8c98c8, 0xd0acc4, 0xf8c4b0, 0xffe4bc], far: 0xdcb8c0, near: 0x281e30,
        cloud: [0xd098a8, 0xffe0c0], light: [0.94, 0.78, 0.76],
    },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key {
        hour: 18.2, sky: [0x5868a8, 0x9c80a8, 0xe89880, 0xffb860, 0xffdc88], far: 0xe8a478, near: 0x2c1820,
        cloud: [0xc07880, 0xffd090], light: [1.06, 0.78, 0.56],
    },
    Key {
        hour: 19.8, sky: [0x242450, 0x443868, 0x7c4c78, 0xb8647c, 0xec9478], far: 0x80587c, near: 0x180e20,
        cloud: [0x5c4070, 0xd07c80], light: [0.56, 0.44, 0.58],
    },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];

/// Leaves from light to dark: red, orange and gold maples, yellow birches, green firs.
const LEAVES: [[u32; 5]; 5] = [
    [0xf47848, 0xd84830, 0xae2c2c, 0x7c1e2c, 0x4e1628],
    [0xffb450, 0xf08830, 0xcc6024, 0x964020, 0x5e2a20],
    [0xffe070, 0xf4bc3c, 0xd09028, 0x986424, 0x5e4020],
    [0xfff49c, 0xf4d854, 0xd0a834, 0x94782c, 0x5a4c24],
    [0x7c9c58, 0x4c7848, 0x30583e, 0x204034, 0x142a2a],
];
/// How much of the distance lies over a tree, from the nearest to the farthest.
const HAZE: [f64; 4] = [0., 0.12, 0.34, 0.58];
const OTHERS: [Paint; 41] = [
    // Mountains: snow in the light and in the shade, rock the same.
    Paint::Lit(0xffffff, 0.3), Paint::Lit(0xa0b4d4, 0.4), Paint::Lit(0x8c90a8, 0.5), Paint::Lit(0x5c6888, 0.5),
    // Grass, from light to dark.
    Paint::Lit(0xd8c060, 0.02), Paint::Lit(0xb09c44, 0.02), Paint::Lit(0x84803a, 0.02), Paint::Lit(0x5a6034, 0.02), Paint::Lit(0x38442c, 0.02),
    // Stone.
    Paint::Lit(0xd0ccc0, 0.03), Paint::Lit(0x9c9a98, 0.03), Paint::Lit(0x6c6c74, 0.03), Paint::Lit(0x46485a, 0.03), Paint::Lit(0x2a2c3c, 0.03),
    // The boards of the bridge.
    Paint::Lit(0xd84838, 0.03), Paint::Lit(0xb43430, 0.03), Paint::Lit(0x8a2630, 0.03), Paint::Lit(0x5a1c2a, 0.03),
    // Shingles.
    Paint::Lit(0xa09490, 0.06), Paint::Lit(0x786c70, 0.06), Paint::Lit(0x544c58, 0.06),
    // White wood, in the light and in the shade.
    Paint::Lit(0xf8f0e0, 0.02), Paint::Lit(0xa8a0a8, 0.02),
    // Logs and bark.
    Paint::Lit(0xb07c50, 0.03), Paint::Lit(0x80543c, 0.03), Paint::Lit(0x543630, 0.03), Paint::Lit(0x30202a, 0.),
    // The dark under a roof, and a window.
    Paint::Lit(0x1c1420, 0.), Paint::Lamp(0x5c7488, 0xffd878), Paint::Lamp(0x40566c, 0xf09838),
    // The river: what its depth adds, and where the light lies on it.
    Paint::Lit(0x24504c, 0.), Paint::Lit(0xe4f0f0, 0.3),
    // The road.
    Paint::Lit(0xd8b484, 0.04), Paint::Lit(0xa88460, 0.04),
    // The heron: grey, its shade, white, black, bill and legs.
    Paint::Lit(0xa4b4c8, 0.), Paint::Lit(0x6c7c98, 0.), Paint::Lit(0xf8f8f4, 0.), Paint::Lit(0x20222e, 0.), Paint::Lit(0xf0a040, 0.), Paint::Lit(0x786048, 0.),
    // Mist.
    Paint::Lit(0xf4f4f4, 0.4),
];
const PAINTS: [Paint; 100 + OTHERS.len()] = {
    let mut all = [const { Paint::Depth(0.) }; 100 + OTHERS.len()];
    let mut i = 0;
    while i < 100 {
        all[i] = Paint::Lit(LEAVES[i / 5 % 5][i % 5], HAZE[i / 25]);
        i += 1;
    }
    while i < all.len() {
        all[i] = match OTHERS[i - 100] {
            Paint::Lit(c, haze) => Paint::Lit(c, haze),
            Paint::Lamp(day, on) => Paint::Lamp(day, on),
            Paint::Depth(d) => Paint::Depth(d),
        };
        i += 1;
    }
    all
};
const PEAK: u8 = PAINT + 100;
const GRASS: u8 = PEAK + 4;
const STONE: u8 = GRASS + 5;
const BOARD: u8 = STONE + 5;
const SHINGLE: u8 = BOARD + 4;
const WHITE: u8 = SHINGLE + 3;
const LOG: u8 = WHITE + 2;
const DARK: u8 = LOG + 4;
const WINDOW: u8 = DARK + 1;
const WATER: u8 = WINDOW + 2;
const ROAD: u8 = WATER + 2;
const HERON: u8 = ROAD + 2;
const MIST: u8 = HERON + 6;

const RED: usize = 0;
const ORANGE: usize = 1;
const GOLD: usize = 2;
const BIRCH: usize = 3;
const FIR: usize = 4;

/// The river from the mountains to us: how far down, and its middle and half its width, in units.
const RIVER: [(f64, f64, f64); 12] = [
    (EDGE, 0.38, 0.006), (0.39, 0.22, 0.016), (0.412, -0.04, 0.026), (0.437, -0.19, 0.034), (0.47, -0.2, 0.046), (0.53, -0.08, 0.07),
    (0.6, 0.02, 0.11), (0.68, 0.03, 0.17), (0.77, -0.03, 0.235), (0.88, -0.02, 0.32), (1., 0.09, 0.4), (1.3, 0.3, 0.6),
];
/// Where the mountains end and the land begins.
const EDGE: f64 = 0.37;
/// Down to here the river is too far off to mirror more than the sky.
const FAR: f64 = 0.53;
/// Where the bridge stands in the water.
const BRIDGE: f64 = 0.69;

// g and s grey, w white, k black, o its bill, l its legs.
const HERONS: [[&[&str]; 3]; 2] = [
    [
        &[
            "...kkww.........", "..kkwwwko.......", ".k..wwwwooooo...", "....www.........", ".....www........", "......www.......", ".......ww.......",
            ".......ww.......", "......ww........", ".....www........", "....gwww........", "..ggggwwg.......", ".gggggggw.......", "gggggggggw......",
            "gsggggggg.......", "gssgggggg.......", "kssssggg........", "kkssssg.........", "kk.sss..........", "k..l.l..........", "...l.l..........",
            "...l.l..........", "...l.l..........", "...l.l..........", "...l.l..........", "...l.l..........", "...l.ll.........",
        ],
        &[
            "................", "................", "................", "................", "................", "................", "................",
            "................", "....kkkww.......", ".......wwwkoo...", "....ggwwwwwoooo.", "..ggggwww....ooo", ".gggggwww.......", "gggggggwww......",
            "gsggggggw.......", "gssgggggg.......", "kssssggg........", "kkssssg.........", "kk.sss..........", "k..l.l..........", "...l.l..........",
            "...l.l..........", "...l.l..........", "...l.l..........", "...l.l..........", "...l.l..........", "...l.ll.........",
        ],
        &[
            ".....wwkk.......", "...okwwwkk......", ".oooowwww.k.....", ".....www........", ".....www........", "......www.......", ".......ww.......",
            ".......ww.......", "......ww........", ".....www........", "....gwww........", "..ggggwwg.......", ".gggggggw.......", "gggggggggw......",
            "gsggggggg.......", "gssgggggg.......", "kssssggg........", "kkssssg.........", "kk.sss..........", "k..l.l..........", "...l.l..........",
            "...l.l..........", "...l.l..........", "...l.l..........", "...l.l..........", "...l.l..........", "...l.ll.........",
        ],
    ],
    // The same on a small canvas.
    [
        &["..kw....", ".kwwkoo.", "...w....", "...ww...", "....w...", "...ww...", ".ggww...",
            "ggggw...", "gsggg...", "kssg....", "k.l.....", "..ll....", "..ll....", "..ll...."],
        &["........", "........", "........", "........", "..kw....", "...wkoo.", ".ggww...",
            "ggggw...", "gsggg...", "kssg....", "k.l.....", "..ll....", "..ll....", "..ll...."],
        &["...wk...", ".ookwk..", "...w....", "...ww...", "....w...", "...ww...", ".ggww...",
            "ggggw...", "gsggg...", "kssg....", "k.l.....", "..ll....", "..ll....", "..ll...."],
    ],
];

pub struct Autumn {
    stage: Stage,
    clouds: Streaks,
    /// What the river shows at each place, as colour numbers.
    mirror: Vec<u8>,
    /// Where a ripple is in its turn.
    ripple: Vec<u8>,
    /// Rows of the river: which, and from where to where.
    water: Vec<(i32, i32, i32)>,
    /// How much mist there is at each place, twice as wide as the canvas, from `mist_top` down.
    mist: Vec<u8>,
    mist_top: i32,
    /// Crowns that leaves fall from: middle, half their width, and colour.
    crowns: Vec<(f64, f64, f64, usize)>,
    /// Where the smoke, the window and the lantern are, and the heron's feet.
    chimney: (f64, f64),
    window: (f64, f64),
    lantern: (f64, f64),
    heron: (f64, f64),
    cx: f64,
    unit: f64,
    span: f64,
    floor: f64,
}

/// A step of `of` shades, 0 the first and lightest, with little dither: leaves are blocks of colour.
fn shade(v: f64, of: u8, x: i32, y: i32) -> u8 {
    (v * of as f64 + (dither(x, y) - 0.5) * 0.45).floor().clamp(0., of as f64 - 1.) as u8
}

fn leaf(hue: usize, far: usize, tone: u8) -> u8 {
    PAINT + (far * 25 + hue * 5) as u8 + tone
}

/// The river `v` down the picture: its middle and half its width, in units. `span` makes it slimmer for a narrow screen.
fn river(v: f64, span: f64) -> (f64, f64) {
    let i = RIVER.iter().rposition(|r| r.0 <= v).unwrap_or(0).min(RIVER.len() - 2);
    let at = |n: usize| RIVER[n.min(RIVER.len() - 1)];
    let (a, b, c, d) = (at(i.saturating_sub(1)), at(i), at(i + 1), at(i + 2));
    let k = clamp((v - b.0) / (c.0 - b.0));
    let slope = |p: f64, q: f64, from: f64, to: f64| (q - p) / (to - from).max(1e-6) * (c.0 - b.0);
    let (m, n) = (slope(a.1, c.1, a.0, c.0), slope(b.1, d.1, b.0, d.0));
    let (k2, k3) = (k * k, k * k * k);
    let middle = (2. * k3 - 3. * k2 + 1.) * b.1 + (k3 - 2. * k2 + k) * m + (3. * k2 - 2. * k3) * c.1 + (k3 - k2) * n;
    (middle * span, mix(b.2, c.2, k) * span)
}

/// Draws what stands at `foot`, and the same upside down in the river.
struct Pen<'a> {
    stage: &'a mut Stage,
    mirror: &'a mut [u8],
    foot: f64,
}

impl Pen<'_> {
    fn set(&mut self, x: i32, y: i32, cell: u8) {
        self.stage.set(x, y, cell);
        let (w, h, down) = (self.stage.canvas.width, self.stage.canvas.height, round(self.foot * 2.) - y);
        if x >= 0 && x < w && down >= 0 && down < h {
            self.mirror[(down * w + x) as usize] = cell;
        }
    }

    /// One heap of leaves of a crown. `light` is how dark it is there, from 0 to 1.
    fn clump(&mut self, x: f64, y: f64, r: f64, light: f64, seed: f64, hue: usize, far: usize) {
        for j in -round(r)..=round(r) {
            for i in -round(r * 1.25)..=round(r * 1.25) {
                let (px, py) = (i as f64 / r / 1.15, j as f64 / r / 0.86);
                let d = px.hypot(py);
                let rim = || (py.atan2(px) * 5. + seed * 6.3).sin() * 0.09 + (hash(i as f64 + seed * 90., j as f64) - 0.5) * 0.7 / r.max(2.);
                if d > 1.2 || d > 0.6 && d > 0.9 + rim() {
                    continue;
                }
                let tuft = noise(i as f64 / 2.6 + seed * 70., j as f64 / 1.8 + seed * 30.) - 0.5;
                let v = light + py * 0.3 + px * 0.15 + tuft * 0.26;
                let (px, py) = (round(x) + i, round(y) + j);
                self.set(px, py, leaf(hue, far, shade(v, 5, px, py)));
            }
        }
    }

    /// A round crown on a trunk, `r` half its width.
    fn maple(&mut self, x: f64, r: f64, hue: usize, far: usize, seed: f64) {
        let foot = self.foot;
        let y = foot - r * 1.35;
        let bark = if hue == BIRCH { WHITE } else { LOG + 2 };
        let half = (r * 0.07).max(0.4);
        for py in round(y)..=round(foot) {
            for i in -round(half)..=round(half) {
                let mark = hue == BIRCH && hash((py / 2) as f64, seed * 40. + (i > 0) as i32 as f64) > 0.72;
                self.set(round(x) + i, py, if far > 0 { leaf(hue, far, 4) } else if mark { LOG + 3 } else { bark + (i > 0) as u8 });
            }
        }
        // Tall and slim, if it is a birch.
        let (wide, tall) = if hue == BIRCH { (0.6, 1.12) } else { (0.8, 0.8) };
        if r < 4.5 {
            self.clump(x, y, r, 0.42, seed, hue, far);
            return;
        }
        let n = 11 + (r * 0.35) as i32;
        for i in 0..n {
            // From the ones behind, low and in the shade, to the ones in front and on top.
            let k = i as f64 / n as f64;
            let turn = i as f64 * 2.4 + seed * 6.;
            let out = 0.78 * (1. - k * k * 0.75).sqrt();
            let (px, py) = (turn.cos() * out * wide, (turn.sin() * out * 0.8 + 0.22 - k * 0.45) * tall);
            let size = r * mix(0.42, 0.3, k) * (0.85 + hash(i as f64, seed * 50.) * 0.35);
            self.clump(x + px * r, y + py * r, size, 0.47 + py * 0.34 + px * 0.14, seed + k, hue, far);
        }
    }

    /// A fir in tiers, `tall` rows high.
    fn fir(&mut self, x: f64, tall: f64, far: usize, seed: f64) {
        let tier = (tall / 7.).max(3.);
        for d in 0..round(tall) {
            let d = d as f64;
            let part = d % tier / tier;
            let half = d * 0.15 + part * (1. + d * 0.1) - hash(d, seed * 90.) * tall * 0.03;
            for i in -round(half)..=round(half) {
                let (px, py) = (round(x) + i, round(self.foot - tall + d));
                let v = 0.42 + i as f64 / half.max(1.) * 0.22 + (0.5 - part) * 0.5 + (hash(i as f64, d + seed * 9.) - 0.5) * 0.12;
                self.set(px, py, leaf(FIR, far, shade(v, 5, px, py)));
            }
        }
    }

    /// A boulder: its top in the light, moss and a few leaves on it, its foot in the wet.
    fn rock(&mut self, x: f64, r: f64, seed: f64) {
        let slant = (hash(seed, 1.) - 0.5) * 0.5;
        for j in -round(r * 0.75)..=1 {
            for i in -round(r * 1.2)..=round(r * 1.2) {
                let (px, py) = (i as f64 / r, j as f64 / r);
                let top = -0.72 + (px * slant).abs() + px * slant + (px.abs() - 0.5 - hash(seed, 2.) * 0.2).max(0.) * 1.25;
                if py < top + (noise(px * 3. + seed * 5., 1.) - 0.5) * 0.16 {
                    continue;
                }
                let face = py - top;
                let crack = (noise(px * 3.2 + seed * 9., py * 4.) - 0.5) * 0.3;
                let v = if face < 0.2 { 0.1 } else if px < slant { 0.42 } else { 0.66 } + crack + if py > -0.1 { 0.18 } else { 0. };
                let (at, row) = (round(x) + i, round(self.foot) + j);
                let moss = face < 0.17 && noise(px * 2.6 + seed * 13., 5.) > 0.56 && r > 5.;
                self.set(at, row, if moss { GRASS + 2 + (px > 0.) as u8 } else { STONE + shade(v, 5, at, row) });
            }
        }
    }

    /// The covered bridge, `h` high without its piers. Its parts are measured from the Everett bridge in Ohio.
    fn bridge(&mut self, x: f64, long: f64, h: f64) {
        let door = h * 0.66;
        let (from, to) = (x - long / 2., x + long / 2. - door);
        let top = self.foot - h * 1.5;
        // Stone under both ends.
        for (a, b) in [(from + h * 0.05, from + h * 0.42), (to - h * 0.05, to + door * 0.96)] {
            for py in round(top + h)..=round(self.foot) + 1 {
                let row = ((py as f64 - top) / (h * 0.11).max(2.)).floor();
                for px in round(a)..=round(b) {
                    let v = 0.36 + hash((px as f64 / (h * 0.2).max(3.) + (row % 2.) * 0.5).floor(), row) * 0.36 + if px as f64 > to { 0.16 } else { 0. };
                    self.set(px, py, STONE + shade(v, 5, px, py));
                }
            }
        }
        for py in round(top)..=round(top + h) {
            let v = (py as f64 - top) / h;
            // The long side: roof, the open strip under it with the tops of the truss, and boards.
            let back = (1. - v / 0.27).max(0.) * door / 2.;
            for px in round(from - h * 0.05 + back)..=round(to + back + h * 0.03) {
                let along = px as f64 - from;
                let cell = if v < 0.27 {
                    let row = ((py - round(top)) / 2) as f64;
                    SHINGLE + if v < 0.04 { 0 } else { shade(0.32 + (hash((along / 4. + row * 0.5).floor(), row) - 0.5) * 0.5 + v, 3, px, py) }
                } else if v < 0.31 {
                    BOARD + 3
                } else if along < 0. || px as f64 > to {
                    continue;
                } else if v < 0.42 {
                    let off = (along / h / 0.46).fract() - 0.5;
                    if (off.abs() - (v - 0.29) * 1.3).abs() < 0.09 { WHITE } else { DARK }
                } else if v > 0.97 {
                    DARK
                } else {
                    let board = (along / 3.).floor();
                    let joint = h > 24. && px.rem_euclid(3) == 0;
                    BOARD + shade(0.3 + (hash(board, 3.) - 0.5) * 0.24 + (v - 0.42) * 0.34 + if v < 0.5 { 0.3 } else { 0. } + if joint { 0.2 } else { 0. }, 4, px, py)
                };
                self.set(px, py, cell);
            }
            // The end one goes in by, under its gable.
            for px in round(to)..=round(to + door) {
                let u = (px as f64 - to) / door;
                let roof = (u - 0.5).abs() * 0.54;
                if v < roof {
                    continue;
                }
                let brace = v > 0.44 && (u - 0.5).abs() > 0.62 - v * 0.55 && v < 0.7;
                let hole = v > 0.44 && (0.17..0.83).contains(&u);
                let cell = if v < roof + 0.07 {
                    WHITE
                } else if hole {
                    if brace && (u - 0.5).abs() < 0.76 - v * 0.55 { WHITE + 1 } else if v > 0.9 { ROAD + 1 } else { DARK }
                } else if (0.1..0.9).contains(&u) && v > 0.42 {
                    WHITE + (u > 0.5) as u8
                } else {
                    BOARD + 1 + (u > 0.5) as u8
                };
                self.set(px, py, cell);
            }
        }
    }

    /// A cabin of logs, `wide` across. Gives where its chimney ends and where its window is.
    fn cabin(&mut self, x: f64, wide: f64) -> ((f64, f64), (f64, f64)) {
        let (left, wall, roof) = (x - wide / 2., wide * 0.4, wide * 0.36);
        let (sill, top) = (self.foot - wall, self.foot - wall - roof);
        let flue = left + wide * 0.76;
        for py in round(top - wide * 0.14)..round(sill) {
            for i in 0..round(wide * 0.13).max(2) {
                self.set(round(flue) + i, py, STONE + 1 + (i > 0) as u8 * 2);
            }
        }
        for py in round(sill)..=round(self.foot) {
            for px in round(left)..=round(left + wide) {
                let row = (py - round(sill)) % 3;
                let end = px as f64 > left + wide * 0.95 || (px as f64) < left + wide * 0.05;
                self.set(px, py, LOG + if end { 2 } else { [0, 1, 2][row as usize] });
            }
        }
        for py in round(top)..=round(sill) {
            let v = (py as f64 - top) / roof;
            let out = wide * (0.1 - 0.18 * (1. - v));
            for px in round(left - out)..=round(left + wide + out) {
                let cell = if v > 0.93 { DARK } else { SHINGLE + shade(v * 0.5 + (hash((px / 3) as f64, py as f64) - 0.5) * 0.4 + 0.1, 3, px, py) };
                self.set(px, py, cell);
            }
        }
        let (wx, wy) = (left + wide * 0.3, sill + wall * 0.5);
        let half = round(wide * 0.08).max(1);
        for j in -half..=half {
            for i in -half..=half {
                let frame = half > 1 && i == 0;
                self.set(round(wx) + i, round(wy) + j, if frame { LOG + 3 } else { WINDOW + (j > 0) as u8 });
            }
        }
        for py in round(sill + wall * 0.28)..=round(self.foot) {
            for i in 0..=round(wide * 0.13) {
                self.set(round(left + wide * 0.6) + i, py, LOG + 3);
            }
        }
        ((flue + wide * 0.06, top - wide * 0.16), (wx, wy))
    }
}

/// Leaves that lie under the tree they fell from.
fn carpet(stage: &mut Stage, x: f64, y: f64, r: f64, hue: usize, seed: f64) {
    let w = stage.canvas.width;
    for j in -round(r * 0.32)..=round(r * 0.36) {
        for i in -round(r * 1.2)..=round(r * 1.2) {
            let (px, py) = (round(x) + i, round(y) + j);
            let d = (i as f64 / r / 1.2).hypot(j as f64 / r / 0.36) + (noise(i as f64 / 5. + seed * 50., j as f64 / 1.5) - 0.5) * 0.9;
            if d < 0.8 && px >= 0 && px < w && py < stage.canvas.height && (GRASS..GRASS + 5).contains(&stage.back[(py * w + px) as usize]) {
                stage.set(px, py, leaf(hue, 0, 1 + shade(0.35 + noise(i as f64 / 3., j as f64 + seed * 9.) * 0.6, 3, px, py)));
            }
        }
    }
}

/// What is to stand on the land.
struct Plant {
    x: f64,
    foot: f64,
    r: f64,
    hue: usize,
    far: usize,
    seed: f64,
}

impl Autumn {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        let unit = floor.min(wide * 1.25);
        let cx = (w / 2) as f64;
        let span = (wide / unit / 1.3).min(1.);
        let horizon = round(floor * EDGE);
        let mut stage = Stage::new(w, h, horizon, &KEYS, &PAINTS);
        let mut mirror = vec![0; (w * h) as usize];
        let edge = floor * EDGE;

        // The mountains, each with a side in the light and one in the shade.
        let mut peaks = vec![(-0.3, 0.2, 0.34), (0.3, 0.17, 0.3), (0.02, 0.25, 0.32), (0.16, 0.18, 0.2)];
        for i in 1..=(wide / unit / 0.5) as i32 {
            for side in [-1., 1.] {
                peaks.push((side * (0.24 + i as f64 * 0.32), 0.12 + hash(i as f64, side) * 0.1, 0.3));
            }
        }
        peaks.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut pen = Pen { stage: &mut stage, mirror: &mut mirror, foot: edge };
        for (at, high, half) in peaks {
            for x in round(cx + (at - half) * unit)..=round(cx + (at + half) * unit) {
                let u = (x as f64 - cx) / unit;
                let jag = (fractal(u * 14. + 40., at * 9. + 20.) - 0.5) * 0.06;
                let rise = high * (1. - (u - at).abs() / half).max(0.).powf(1.15) + jag * (1. - (u - at).abs() / half);
                for y in round(edge - rise * floor)..=round(edge) {
                    let down = (y as f64 - edge) / floor + high;
                    // The ridge comes down from the top, now left, now right.
                    let ridge = at + (fractal(down * 16., at * 9. + 30.) - 0.42) * 0.16 * (down * 9.).min(1.);
                    let shadow = u + (noise(u * 40. + down * 30., down * 12.) - 0.5) * 0.05 > ridge;
                    // Snow, with tongues of it down the gullies.
                    let snow = down + (noise(u * 46. + 9., down * 9.) - 0.5) * 0.13 < 0.085;
                    pen.set(x, y, PEAK + if snow { 0 } else { 2 } + shadow as u8);
                }
            }
        }

        // The land, in long patches of light and dark, and the river in it.
        let mut water = vec![];
        for y in round(edge)..h {
            let v = y as f64 / floor;
            let near = (v - 0.35) / 0.65;
            let (middle, half) = river(v, span);
            let ragged = |side: f64| (noise(y as f64 / 5., side) - 0.5) * 0.09 * near * unit;
            let (from, to) = (cx + (middle - half) * unit + ragged(3.), cx + (middle + half) * unit + ragged(8.));
            for x in 0..w {
                let px = x as f64;
                let patch = fractal((px - cx) / near / unit * 5. + 60., v * 26.);
                let bank = (from - px).max(px - to) / unit / near;
                let v = 0.2 + patch * 0.5 + near * 0.12 + if bank < 0.025 { 0.35 } else { 0. };
                stage.set(x, y, if px >= from && px <= to { WATER } else { GRASS + shade(v, 5, x, y) });
            }
            water.push((y, round(from).max(0), round(to).min(w - 1)));
        }

        let long = unit * 0.56;
        let high = long / 4.3;
        let foot = floor * BRIDGE;
        // The river runs under its middle, not under the end with the door.
        let mid = cx + unit * 0.02;
        let hut = ((cx - unit * 0.36).max(unit * 0.08), floor * 0.6, unit * 0.12);
        // The banks rise to the ends of the bridge, and a road goes off to the right.
        for x in 0..w {
            let off = (x as f64 - mid).abs() - long / 2. + high * 0.5;
            if off < 0. {
                continue;
            }
            let up = high * 0.52 * (1. - smooth(0.1, 1., off / unit / 0.42));
            for y in round(foot - up)..=round(foot + high * 0.1) {
                let deep = y as f64 - foot + up;
                let road = x as f64 > mid && deep < high * 0.16 && up > 1.;
                let v = 0.3 + deep / high * 0.7 + (fractal(x as f64 / 9., y as f64 / 4.) - 0.5) * 0.5;
                Pen { stage: &mut stage, mirror: &mut mirror, foot }.set(x, y, if road { ROAD + (deep > high * 0.08) as u8 } else { GRASS + shade(v, 5, x, y) });
            }
        }

        // The woods, row by row towards us, in stands of one colour with firs between them.
        let mut plants: Vec<Plant> = vec![];
        let mut v = EDGE + 0.004;
        let mut row = 0.;
        while v < 0.9 {
            let near = (v - 0.35) / 0.65;
            let r = unit * (0.013 + near * 0.105);
            let far = if v < 0.41 { 3 } else if v < 0.49 { 2 } else if v < 0.68 { 1 } else { 0 };
            for i in 0..=(wide / r / 1.15) as i32 {
                let (n, s) = (i as f64, hash(i as f64, row + 200.));
                let x = (n + (s - 0.5) * 0.9 + (row % 2.) * 0.5) * r * 1.15;
                let foot = floor * v + (hash(n, row + 300.) - 0.5) * r * 0.5;
                let stand = noise((x - cx) / unit * 7. + 30., row * 0.7);
                let hue = if hash(n, row + 400.) < 0.2 { FIR } else if stand < 0.3 { RED } else if stand < 0.52 { ORANGE } else if stand < 0.72 { GOLD } else { BIRCH };
                let r = r * (0.8 + s * 0.45);
                let away = |at: f64| { let (middle, half) = river(at, span); (x - cx - middle * unit).abs() - half * unit };
                let off = away(foot / floor);
                // Far off, nothing hides the bends of the river.
                let veils = v < 0.56 && (1..7).any(|n| foot - n as f64 * r * 0.38 > edge && away((foot - n as f64 * r * 0.38) / floor) < r * 0.6);
                // Nothing in the river, nor in front of the bridge or the cabin; the view opens in the middle.
                let hides = |x0: f64, x1: f64, base: f64| foot > base && foot - r * 2.4 < base && x + r > x0 && x - r < x1;
                let open = v > 0.72 && (x - cx).abs() < unit * 0.5;
                if veils || off < r * 0.75 || open {
                    continue;
                }
                if hides(mid - long * 0.5, mid + long * 0.56, floor * BRIDGE) || hides(hut.0 - hut.2 * 0.7, hut.0 + hut.2 * 0.7, hut.1) {
                    continue;
                }
                plants.push(Plant { x, foot, r, hue, far, seed: hash(n, row + 500.) });
            }
            v += near * 0.075 + 0.009;
            row += 1.;
        }
        plants.sort_by(|a, b| a.foot.total_cmp(&b.foot));

        // On the hills behind, as far as their woods go.
        for ridge in 0..3 {
            let (n, high) = (ridge as f64, [0.105, 0.075, 0.04][ridge]);
            let r = unit * (0.011 + n * 0.003);
            for step in 0..5 {
                for i in 0..=(wide / r) as i32 {
                    let s = hash(i as f64, n * 7. + step as f64 + 600.);
                    let x = (i as f64 + s) * r;
                    let u = (x - cx) / unit;
                    let side = smooth(0.02, 0.55, (u - 0.1 + n * 0.04).abs());
                    let top = high * (0.25 + side * 1.1) * (0.6 + fractal(u * 5. + n * 20., n) * 0.9);
                    let stand = noise(u * 9. + n * 11., step as f64 * 0.5 + n * 5.);
                    let hue = if s < 0.22 { FIR } else if stand < 0.36 { RED } else if stand < 0.62 { ORANGE } else { GOLD };
                    let foot = edge - top * floor * (1. - step as f64 / 5.) + r;
                    let mut pen = Pen { stage: &mut stage, mirror: &mut mirror, foot: edge.max(foot) };
                    if hue == FIR {
                        pen.foot = foot;
                        pen.fir(x, r * 3.2, 3, s);
                    } else {
                        pen.clump(x, foot - r, r, 0.3 + step as f64 * 0.05 + s * 0.1, s, hue, 3);
                    }
                }
            }
        }

        let (mut chimney, mut window) = ((0., 0.), (0., 0.));
        let mut crowns = vec![];
        let before = |y: f64| plants.partition_point(|p| p.foot <= y);
        for i in 0..=plants.len() {
            let mut pen = Pen { stage: &mut stage, mirror: &mut mirror, foot };
            if i == before(hut.1) {
                pen.foot = hut.1;
                (chimney, window) = pen.cabin(hut.0, hut.2);
            }
            if i == before(foot) {
                pen.foot = foot;
                pen.bridge(mid, long, high);
            }
            let Some(&Plant { x, foot: at, r, hue, far, seed }) = plants.get(i) else { break };
            pen.foot = at;
            if far < 2 && hue != FIR {
                carpet(pen.stage, x, at, r, hue, seed);
            }
            if hue == FIR {
                pen.fir(x, r * 3.1, far, seed);
            } else {
                pen.maple(x, r, hue, far, seed);
                if at > foot {
                    crowns.push((x, at - r * 1.4, r, hue));
                }
            }
        }

        // Stones along both banks, larger towards us, and the big ones in the river.
        let mut rocks = vec![];
        for i in 0..76 {
            let n = i as f64;
            let v = BRIDGE + 0.012 + n / 76. * 0.42;
            let side = if i % 2 == 0 { -1. } else { 1. };
            let (middle, half) = river(v, span);
            let r = unit * (v - 0.35) * (0.025 + hash(n, 700.).powi(3) * 0.09);
            let x = cx + (middle + side * (half + (hash(n, 701.) - 0.45) * 0.05)) * unit;
            if noise(v * 16., side + 5.) > 0.42 {
                rocks.push((x, v * floor, r, STONE));
            } else if i % 4 < 2 && v > BRIDGE + 0.05 {
                // A bush where there are no stones.
                let hue = [RED, ORANGE, GOLD, RED][(hash(n, 702.) * 4.) as usize];
                rocks.push((x + side * unit * 0.03, v * floor, unit * (v - 0.35) * (0.1 + hash(n, 703.) * 0.06), leaf(hue, 0, 0)));
            }
        }
        for (x, v, r) in [(-0.17, 0.745, 0.02), (0.13, 0.77, 0.026), (0.2, 0.89, 0.042), (0.15, 0.91, 0.02), (-0.2, 0.975, 0.034), (0.04, 1.05, 0.04)] {
            rocks.push((cx + x * span * unit, v * floor, r * unit, STONE));
        }
        rocks.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (i, (x, at, r, kind)) in rocks.into_iter().enumerate() {
            let (n, mut pen) = (i as f64, Pen { stage: &mut stage, mirror: &mut mirror, foot: at });
            if kind == STONE {
                pen.rock(x, r.max(1.5), n);
                continue;
            }
            let hue = ((kind - PAINT) / 5) as usize;
            for (off, up, size) in [(-0.7, 0.35, 0.55), (0.75, 0.3, 0.5), (0., 0.6, 0.75), (0.35, 0.25, 0.5), (-0.25, 0.2, 0.5)] {
                pen.clump(x + off * r, at - up * r, r * size, 0.6 - up * 0.4 + off * 0.1, hash(n, 704. + off * 9.), hue, 0);
            }
        }

        // Fallen leaves lie in heaps on the grass.
        for i in 0..round(wide * floor / 260.) {
            let n = i as f64;
            let (x, y) = (hash(n, 800.) * wide, floor * (0.68 + hash(n, 801.) * 0.42));
            if noise(x / 26., y / 9.) < 0.62 {
                continue;
            }
            let hue = if noise(x / 60., 7.) < 0.5 { RED } else { ORANGE };
            for (j, tone) in [(0, 0), (1, 1), (2, 2)] {
                let (px, py) = (round(x) + j, round(y) + (j == 2) as i32);
                let on = |c: u8| (GRASS..GRASS + 5).contains(&c);
                if px < w && py < h && on(stage.back[(py * w + px) as usize]) {
                    stage.set(px, py, leaf(hue, 0, tone));
                }
            }
        }

        // A maple and birches close by, one on each side, and more of them where the screen goes on.
        let mut side = (wide / 2. - unit * 0.05 * smooth(0.8, 1.2, wide / unit)).min(unit * 0.8);
        let mut n = 0.;
        while side < wide / 2. + unit * 0.3 {
            let mut pen = Pen { stage: &mut stage, mirror: &mut mirror, foot: floor * (0.95 + n * 0.02) };
            pen.great(cx - side, unit * 0.034, floor * 0.16, unit * 0.27, RED + (n as usize % 2), n);
            crowns.push((cx - side, floor * 0.2, unit * 0.27, RED));
            for (off, thin, r) in [(0., 0.02, 0.2), (0.085, 0.013, 0.15)] {
                pen.foot = floor * (0.93 - off * 0.5);
                pen.great(cx + side + (off - 0.02) * unit, unit * thin, floor * (0.13 + off), unit * r, BIRCH, n + off * 9. + 3.);
            }
            crowns.push((cx + side, floor * 0.2, unit * 0.2, BIRCH));
            side += unit * 0.52;
            n += 1.;
        }

        // Where nothing stands over the river, it has the sky.
        for y in 0..h {
            for x in 0..w {
                let cell = &mut mirror[(y * w + x) as usize];
                // Far off it is only a bright band.
                if *cell == 0 || *cell == WATER || (y as f64) < floor * FAR {
                    let up = if (y as f64) < floor * FAR { 16. } else { (y - horizon) as f64 / horizon as f64 * 30. };
                    *cell = (47. - up + dither(x, y)).clamp(1., 48.) as u8;
                }
            }
        }
        let ripple = (0..w * h).map(|i| {
            let (x, y) = ((i % w) as f64, (i / w) as f64);
            let near = ((y / floor - 0.35) / 0.65).max(0.05);
            (noise(x / (8. + near * 34.), y / (0.7 + near * 0.7)) * 210. + noise(x / 60., y / 7. + 50.) * 150.) as i32 as u8
        });
        let mist_top = round(floor * 0.58);
        let rows = round(floor * 0.27);
        let mist = (0..rows * w * 2).map(|i| {
            let (x, y) = ((i % (w * 2)) as f64, (i / (w * 2)) as f64 / rows as f64);
            let f = |x: f64| fractal(x / unit * 3.2, y * 11.);
            let whole = wide * 2.;
            let v = mix(f(x), f(x - whole), smooth(whole * 0.8, whole, x));
            (clamp((v - 0.36) * 2.4) * (y * std::f64::consts::PI).sin() * 255.) as u8
        });
        Autumn {
            clouds: streaks(),
            ripple: ripple.collect(),
            water,
            mist: mist.collect(),
            mist_top,
            crowns,
            chimney,
            window,
            lantern: (mid + long / 2. - high * 0.33, foot - high * 0.98),
            heron: (round(cx - unit * span * 0.16) as f64, round(floor * 0.965) as f64),
            cx,
            unit,
            span,
            floor,
            mirror,
            stage,
        }
    }
}

impl Pen<'_> {
    /// A tree close by: a trunk `r` thick at half, up to a crown `size` wide about `y`, that goes out of the picture.
    fn great(&mut self, x: f64, r: f64, y: f64, size: f64, hue: usize, seed: f64) {
        let birch = hue == BIRCH;
        for py in round(y)..=round(self.foot + r * 0.5) {
            let up = self.foot - py as f64;
            let bend = (up / self.foot * 2.4 + seed).sin() * r * 0.8;
            let half = r * (0.62 + 0.8 * (-up / (r * 1.4)).exp() + 0.3 * (up / self.foot).max(0.).powi(2) * -1.);
            for px in round(x + bend - half)..=round(x + bend + half) {
                let u = (px as f64 - x - bend) / half.max(1.);
                let cell = if birch {
                    let mark = noise(px as f64 / 5. + seed * 9., py as f64 / 1.7) + u.abs() * 0.1 > 0.8;
                    if mark || (up < r * 2. && noise(px as f64 / 2., py as f64 / 4.) > 0.6) { LOG + 3 } else { WHITE + (u > 0.25) as u8 }
                } else {
                    let line = noise(u * 6. + seed * 5., py as f64 / r / 1.1) - 0.5;
                    LOG + shade(0.5 + u * 0.4 + line * 0.7, 4, px, py)
                };
                self.set(px, py, cell);
            }
        }
        self.clump(x, y, size * 0.55, 0.62, seed, hue, 0);
        let n = 34;
        for i in 0..n {
            let k = i as f64 / n as f64;
            let turn = i as f64 * 2.4 + seed;
            let out = (1. - k * 0.9).sqrt();
            let (px, py) = (turn.cos() * out, turn.sin() * out * 0.62 + 0.1 - k * 0.2);
            let r = size * mix(0.25, 0.17, k) * (0.8 + hash(i as f64, seed + 9.) * 0.4);
            self.clump(x + px * size, y + py * size, r, 0.5 + py * 0.36 + px * 0.12, seed * 0.37 + k, hue, 0);
        }
    }
}

impl Scene for Autumn {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        self.stage.meteor();
        let Stage { canvas, back, lut, now, night, lamps, horizon, .. } = &mut self.stage;
        let (now, night, lamps, horizon) = (*now, *night, *lamps, *horizon);
        let (w, unit, floor, span) = (canvas.width, self.unit, self.floor, self.span);
        canvas.sun_and_moon(back, horizon, 0.8, h, night);
        canvas.drift(&self.clouds, back, horizon, now, [lut[CLOUD as usize + 4], lut[CLOUD as usize]]);
        if night < 0.1 {
            canvas.birds(back, horizon, now * 0.7, lut[PEAK as usize + 3]);
        }

        // The river: what stands over it, a little darker and never quite still.
        let deep = colour(lut[WATER as usize]);
        let wet: Vec<u32> = lut.iter().map(|c| pack(mix3(colour(*c), deep, 0.36))).collect();
        let bright: Vec<u32> = lut.iter().map(|c| pack(mix3(colour(*c), colour(lut[WATER as usize + 1]), 0.42))).collect();
        let turn = (now * 14.) as i64 as u8;
        for (y, from, to) in &self.water {
            let near = (*y as f64 / floor - 0.35) / 0.65;
            let sway = round((*y as f64 * 1.3 / (0.5 + near) - now * 1.6).sin() * (0.3 + near * 1.7));
            let row = (y * w) as usize;
            let far = (*y as f64) < floor * FAR;
            for x in *from..=*to {
                let i = row + x as usize;
                if back[i] == WATER {
                    let cell = self.mirror[row + (x + sway).clamp(0, w - 1) as usize] as usize;
                    canvas.pixels[i] = if self.ripple[i].wrapping_add(turn) < 9 { bright[cell] } else if far { lut[cell] } else { wet[cell] };
                }
            }
        }

        // Leaves go down the river, slowly far off and faster near us.
        for i in 0..34 {
            let n = i as f64;
            let t = now / 46. + hash(n, 900.);
            let (lap, part) = (t.floor(), t.fract());
            let v = BRIDGE + 0.45 * part.powf(1.5);
            let (middle, half) = river(v, span);
            let lane = (hash(n, 901. + lap % 50.) - 0.5) * 1.5 + (now * 0.3 + n).sin() * 0.03;
            let (x, y) = (self.cx + (middle + lane * half) * unit, v * floor);
            let hue = [RED, ORANGE, GOLD][i % 3];
            let near = unit * (v - 0.35) / 0.65;
            let long = round(near * 0.013).max(1);
            for j in 0..=long {
                for (up, tone) in [(0, 1), (1, 0)] {
                    let (px, py) = (round(x) + j + up, round(y) - up);
                    if up == 1 && (j == long || near < 110.) || px < 0 || px >= w || py >= canvas.height {
                        continue;
                    }
                    let at = (py * w + px) as usize;
                    if back[at] == WATER {
                        canvas.pixels[at] = lut[leaf(hue, 0, tone) as usize];
                    }
                }
            }
        }

        // Smoke goes up and to the side.
        let (sx, sy) = self.chimney;
        let smoke = colour(lut[MIST as usize]);
        for i in 0..9 {
            let t = (now / 9. + i as f64 / 9.).fract();
            let r = unit * (0.006 + t * 0.018);
            let (x, y) = (sx + (t * t * 0.09 + (t * 7. + now * 0.4).sin() * 0.006 * t) * unit, sy - t * unit * 0.15);
            for py in round(y - r)..=round(y + r) {
                for px in round(x - r)..=round(x + r) {
                    let d = (px as f64 - x).hypot(py as f64 - y) / r;
                    if px >= 0 && px < w && py >= 0 && (1. - t) * (1.6 - d) > dither(px, py) && d < 1. {
                        let at = (py * w + px) as usize;
                        canvas.pixels[at] = pack(mix3(colour(canvas.pixels[at]), smoke, 0.7));
                    }
                }
            }
        }

        // Light in the window and in the door of the bridge, and what of it falls on the river.
        let warm = [255., 150., 50.];
        let (wx, wy) = self.window;
        canvas.glow(wx, wy, round(unit * 0.07), warm, 0.55 * lamps);
        let (lx, ly) = self.lantern;
        if lamps > 0.05 {
            let c = pack(mix3(colour(lut[DARK as usize]), [255., 226., 150.], lamps));
            for (i, j) in [(0., 0.), (0., 1.), (1., 0.), (1., 1.)] {
                canvas.put(lx + i, ly + j, c);
            }
        }
        canvas.glow(lx, ly, round(unit * 0.1), warm, 0.75 * lamps);
        let shore = floor * BRIDGE;
        for j in 0..round(unit * 0.15) {
            let y = round(shore * 2. - ly) - round(unit * 0.03) + j;
            let half = 1. + (j as f64 * 0.9 + now * 2.).sin() + unit * 0.006;
            for px in round(lx - half)..=round(lx + half) {
                let at = (y * w + px) as usize;
                if px >= 0 && px < w && y < canvas.height && back[at] == WATER {
                    canvas.add(at, warm.map(|c| c * lamps * 0.5 * (1. - j as f64 / unit / 0.15)));
                }
            }
        }

        // Mist lies on the river in the morning, and a little of it all night.
        let thick = smooth(3.5, 6., h) * (1. - smooth(8., 10.5, h)) * 0.75 + night * 0.25;
        if thick > 0.02 {
            let shift = (now * 2.2) as usize % (w as usize * 2);
            let c = lut[MIST as usize] & 0xffffff;
            // Thickest over the water, thin in the woods.
            let over: Vec<f64> = (0..w).map(|x| thick * mix(1.25, 0.3, smooth(0.15, 0.5, (x as f64 - self.cx).abs() / unit / span))).collect();
            let from = (self.mist_top * w) as usize;
            for (y, cells) in self.mist.chunks_exact(w as usize * 2).enumerate() {
                let row = &mut canvas.pixels[from + y * w as usize..][..w as usize];
                for (x, ((pixel, v), over)) in row.iter_mut().zip(cells[shift..].iter().chain(cells)).zip(&over).enumerate() {
                    // In three steps, dithered where they meet.
                    let step = (*v as f64 * over / 42. + dither(x as i32, y as i32) - 0.5) as u32;
                    if step > 0 {
                        let part = |m: u32| ((*pixel & m) * (4 - step.min(3)) + (c & m) * step.min(3)) >> 2 & m;
                        *pixel = part(0xff00ff) | part(0xff00) | 0xff000000;
                    }
                }
            }
        }

        // The heron looks out, looks into the water, and looks round.
        let small = floor < 170.;
        let pose = [0, 0, 1, 1, 1, 0, 2, 0][(now / 5.) as usize % 8];
        let rows = HERONS[small as usize][pose];
        let (x, y) = self.heron;
        for (j, line) in rows.iter().enumerate() {
            for (i, c) in line.bytes().enumerate() {
                let Some(kind) = b"gswkol".iter().position(|k| *k == c) else { continue };
                let cell = HERON as usize + kind;
                let up = (rows.len() - j) as f64;
                canvas.put(x + i as f64, y - up, lut[cell]);
                let sway = (up * 0.9 - now * 1.6).sin() * 0.8;
                let (px, py) = (round(x + i as f64 + sway), round(y + up) - 1);
                if px >= 0 && px < w && py < canvas.height && back[(py * w + px) as usize] == WATER {
                    canvas.pixels[(py * w + px) as usize] = wet[cell];
                }
            }
        }

        // Leaves let go of the trees.
        for i in 0..22 {
            let n = i as f64;
            let t = now / (11. + hash(n, 950.) * 7.) + hash(n, 951.);
            let (lap, t) = (t.floor() % 97., t.fract());
            let (cx, cy, r, hue) = self.crowns[(hash(n, 952. + lap) * self.crowns.len() as f64) as usize];
            let x = cx + (hash(n, 1052. + lap) - 0.5) * r * 1.5 + t * unit * 0.12 + (t * 19. + n).sin() * unit * 0.014;
            let y = mix(cy + r * 0.3, floor * (0.78 + hash(n, 1152. + lap) * 0.3), t);
            let flat = (t * 38. + n).sin() > 0.;
            canvas.put(x, y, lut[leaf(hue, 0, 0) as usize]);
            canvas.put(x + flat as i32 as f64, y + !flat as i32 as f64, lut[leaf(hue, 0, 1) as usize]);
        }
    }
}

fn colour(pixel: u32) -> Rgb {
    let c = pixel.to_le_bytes();
    [c[0] as f64, c[1] as f64, c[2] as f64]
}
