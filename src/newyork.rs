//! New York from the roofs of Brooklyn: the bridge over the East River, and Manhattan behind it.

use crate::art::*;
use crate::stage::*;
use std::f64::consts::PI;

const NIGHT: Key = Key {
    hour: 0., sky: [0x070a20, 0x0d1332, 0x182048, 0x2c2e5c, 0x524468], far: 0x3a3a62, near: 0x080a18,
    cloud: [0x141a3a, 0x343860], light: [0.27, 0.3, 0.48],
};
const NOON: Key = Key {
    hour: 9.5, sky: [0x3484cc, 0x509cdc, 0x7cbce8, 0xacd8f0, 0xdcf0f0], far: 0xb4d4e4, near: 0x24384c,
    cloud: [0xc0d8ec, 0xffffff], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key {
        hour: 7.1, sky: [0x4c64a4, 0x7c80b8, 0xb89cc0, 0xf0b4b4, 0xffd8b8], far: 0xe4b4b4, near: 0x342c4c,
        cloud: [0xa088b4, 0xffd0bc], light: [1.02, 0.82, 0.76],
    },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key {
        hour: 18.2, sky: [0x4870a4, 0x8c88a0, 0xd89c80, 0xfcb45c, 0xffd880], far: 0xf0a868, near: 0x3c2434,
        cloud: [0xac7478, 0xffc474], light: [0.92, 0.66, 0.54],
    },
    Key {
        hour: 19.8, sky: [0x1c2654, 0x443668, 0x8c4870, 0xd8645c, 0xfc9c54], far: 0x8c4c68, near: 0x1a1230,
        cloud: [0x48305c, 0xd0646c], light: [0.5, 0.4, 0.52],
    },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];

/// Walls, each by its light side, its shade, and its windows: sandstone, brick, blue glass, slate and white stone.
const WALLS: [u32; 15] = [
    0xe4cca4, 0xb8967c, 0x907060, 0xbc7c60, 0x8c5448, 0x68403e, 0x8cbcdc, 0x5c90bc, 0x44729c, 0x74879c, 0x4e6078, 0x3a485e, 0xf0ece0, 0xb8bccc, 0x8c9ab0,
];
/// How much air lies before the walls of each row, from Midtown to the river.
const AIR: [f64; 3] = [0.46, 0.24, 0.08];
const OWN: [Paint; 38] = [
    // Granite of the near tower, from light to dark; by night there are lamps at its foot.
    Paint::Lamp(0xecd4b0, 0xc89468), Paint::Lamp(0xd0b494, 0x986c58), Paint::Lamp(0xb0947c, 0x6c4c50), Paint::Lamp(0x8c7468, 0x483848),
    Paint::Lamp(0x665454, 0x2e283a), Paint::Lamp(0x463c42, 0x1c1a2a),
    // The far one.
    Paint::Lit(0xe8cca8, 0.2), Paint::Lit(0xb89c84, 0.2), Paint::Lit(0x806c68, 0.2),
    // Iron of the bridge, and what is under it.
    Paint::Lit(0xd8a47c, 0.), Paint::Lit(0xa87058, 0.), Paint::Lit(0x744844, 0.), Paint::Lit(0x3c2c34, 0.), Paint::Lit(0x28202a, 0.),
    // Lit from below at night: stone of the Empire State, steel of the Chrysler, and its windows.
    Paint::Lamp(0xe4d4b8, 0xffeab0), Paint::Lamp(0xb8a494, 0xcc9860), Paint::Lamp(0xe8f0f4, 0xa8b4d0), Paint::Lamp(0x98a8bc, 0x5c648c), Paint::Lamp(0x68788c, 0xfff4cc),
    // Old copper.
    Paint::Lit(0x8cd0b8, 0.16), Paint::Lit(0x5c9c90, 0.16),
    // Water in its depth, and foam.
    Paint::Lit(0x245c84, 0.), Paint::Lit(0xe4f4f8, 0.),
    // Brick by the water: light, wall, joint, shade, and dark in the windows.
    Paint::Lit(0xb87058, 0.), Paint::Lit(0x8c4a3e, 0.), Paint::Lit(0x703c3a, 0.), Paint::Lit(0x4c2c36, 0.), Paint::Lit(0x261f2c, 0.),
    // Roofs.
    Paint::Lit(0x8c8484, 0.), Paint::Lit(0x5c5860, 0.),
    // Trees.
    Paint::Lit(0xa0bc5c, 0.), Paint::Lit(0x6c944c, 0.), Paint::Lit(0x406c44, 0.), Paint::Lit(0x284838, 0.),
    // The boat: yellow, white, black; and the quay.
    Paint::Lit(0xffc82c, 0.), Paint::Lit(0xf4f0e4, 0.), Paint::Lit(0x2c2c38, 0.), Paint::Lit(0x9c8c80, 0.),
];
const N: usize = 2 + WALLS.len() * AIR.len() + OWN.len();
const PAINTS: [Paint; N] = {
    let mut all = [const { Paint::Depth(0.82) }; N];
    all[1] = Paint::Depth(0.66);
    let mut i = 0;
    while i < WALLS.len() * AIR.len() {
        all[2 + i] = Paint::Lit(WALLS[i % WALLS.len()], AIR[i / WALLS.len()]);
        i += 1;
    }
    let mut i = 0;
    while i < OWN.len() {
        all[2 + WALLS.len() * AIR.len() + i] = match OWN[i] {
            Paint::Lit(c, air) => Paint::Lit(c, air),
            Paint::Lamp(day, on) => Paint::Lamp(day, on),
            Paint::Depth(d) => Paint::Depth(d),
        };
        i += 1;
    }
    all
};
const FAR: u8 = PAINT;
const WALL: u8 = PAINT + 2;
const STONE: u8 = WALL + 45;
const PALE: u8 = STONE + 6;
const IRON: u8 = STONE + 9;
const CROWN: u8 = STONE + 14;
const STEEL: u8 = STONE + 16;
const COPPER: u8 = STONE + 19;
const DEEP: u8 = STONE + 21;
const FOAM: u8 = STONE + 22;
const BRICK: u8 = STONE + 23;
const ROOF: u8 = STONE + 28;
const LEAF: u8 = STONE + 30;
const BOAT: u8 = STONE + 34;
const QUAY: u8 = STONE + 37;

// ------------------------------------------------------------------ The bridge, in metres

/// Where it is seen from: behind its Brooklyn tower, to the right of the road, and how high.
const EYE: (f64, f64, f64) = (-130., -67., 28.);
/// From one tower to the other.
const SPAN: f64 = 486.;
/// Half the way across the road, and to each of the four cables.
const ROAD: f64 = 13.;
const CABLES: [f64; 4] = [13.6, 3., -3., -13.6];

/// The road above the river, `x` metres from the Brooklyn tower.
fn road(x: f64) -> f64 {
    let out = if x < 0. { -x } else { x - SPAN };
    if out > 0. { 36. - out * 0.03 } else { 36. + 5.5 * (1. - (x / SPAN * 2. - 1.).powi(2)) }
}
/// The big cables, over the towers and down to the road between them.
fn cable(x: f64) -> f64 {
    let out = if x < 0. { -x } else { x - SPAN };
    if out > 0. { 82. - out * 0.2 + out * (out - 284.) * 0.00035 } else { 43.5 + 38.5 * (x / SPAN * 2. - 1.).powi(2) }
}

/// The picture is a pane across the line of the bridge, so what faces us keeps its shape.
#[derive(Clone, Copy)]
struct View {
    x: f64,
    y: f64,
    size: f64,
}

impl View {
    fn at(&self, x: f64, y: f64, z: f64) -> (f64, f64) {
        let k = self.size / (x - EYE.0);
        (self.x - (y - EYE.1) * k, self.y - (z - EYE.2) * k)
    }
}

/// Half as deep as it is, from where to where across, and from where to where up.
type Block = (f64, f64, f64, f64, f64);
const BLOCKS: [Block; 17] = [
    // Up to the road: three piers and the wall between them.
    (9., 13.6, 21.4, 0., 33.), (9., -3.8, 3.8, 0., 33.), (9., -21.4, -13.6, 0., 33.), (6.6, -20., 20., 0., 33.),
    // The ledge there.
    (10., 13., 22.4, 33., 35.4), (10., -4.6, 4.6, 33., 35.4), (10., -22.4, -13., 33., 35.4),
    // The piers on it.
    (7.8, 13.9, 20.8, 35.4, 80.), (7.8, -3.3, 3.3, 35.4, 80.), (7.8, -20.8, -13.9, 35.4, 80.),
    // What crowns them: a band, and the cornice, highest over the piers.
    (8.3, 13.4, 21.3, 76.2, 77.4), (8.3, -3.8, 3.8, 76.2, 77.4), (8.3, -21.3, -13.4, 76.2, 77.4),
    (9.4, 12.6, 22.4, 80., 84.), (9.4, -4.8, 4.8, 80., 84.), (9.4, -22.4, -12.6, 80., 84.), (7.4, -20., 20., 78.6, 82.),
];
/// The wall with the arches: half as deep as it is, how high it goes, and each arch from its left to its right.
const ARCHED: (f64, f64) = (3.6, 79.);
const OPEN: (f64, f64) = (3.4, 13.7);

/// How far a place is within an arch, in metres; below 0 it is stone.
fn within(y: f64, z: f64) -> f64 {
    let wide = OPEN.1 - OPEN.0;
    let u = y.abs() - OPEN.0;
    let spring = 72. - wide * 0.866;
    let side = u.min(wide - u);
    // Two arcs, each about the foot of the other.
    if z > spring { side.min(wide - (wide - side).hypot(z - spring)) } else { side }
}

/// What of a tower is at a pixel: how dark it is, from 0 to 1, or nothing.
fn granite(view: &View, foot: f64, px: f64, py: f64) -> Option<f64> {
    let (left, up) = ((view.x - px) / view.size, (view.y - py) / view.size);
    let (mut near, mut dark) = (f64::MAX, None);
    let middle = foot - EYE.0;
    // Rough blocks in rows, `u` along the face.
    let laid = |u: f64, z: f64| {
        let row = (z / 1.7).floor();
        let joint = (z / 1.7 - row < 0.3) as u8 as f64;
        (hash(row, ((u + (row as i32 & 1) as f64 * 1.6) / 3.3).floor() + 50.) - 0.5) * 0.17 + joint * 0.07
    };
    for (i, (deep, y0, y1, z0, z1)) in BLOCKS.iter().enumerate() {
        // Its front, and then the side that looks at us.
        let t = middle - deep;
        let (y, z) = (EYE.1 + left * t, EYE.2 + up * t);
        if t < near && y >= *y0 && y <= *y1 && z >= *z0 && z <= *z1 {
            near = t;
            let shade = match i { 3 => 0.6, 4..=6 | 13..=16 => 0.3, 10..=12 => 0.36, _ => 0.44 };
            // Shade under a ledge and under the cornice, and wet stone at the water.
            let under = if i < 3 { smooth(29., 33., z) * 0.2 + smooth(5., 0., z) * 0.3 } else if (7..10).contains(&i) { smooth(76., 80., z) * 0.25 } else { 0. };
            dark = Some(shade + under + laid(y, z));
        }
        // What juts out, from below.
        if up > 0. && *z0 > 0. {
            let t = (z0 - EYE.2) / up;
            let y = EYE.1 + left * t;
            if t < near && (t - middle).abs() <= *deep && y >= *y0 && y <= *y1 {
                near = t;
                dark = Some(0.74);
            }
        }
        if left > 0. {
            let t = (y0 - EYE.1) / left;
            let (x, z) = (t - middle, EYE.2 + up * t);
            if t < near && x.abs() <= *deep && z >= *z0 && z <= *z1 {
                near = t;
                let split = if x.abs() < 1.6 && (i < 3 || (7..10).contains(&i)) { 0.22 } else { 0. };
                dark = Some(0.12 + split + laid(x, z));
            }
        }
    }
    let t = middle - ARCHED.0;
    let (y, z) = (EYE.1 + left * t, EYE.2 + up * t);
    if t < near && y.abs() < 20. && (35. ..ARCHED.1).contains(&z) {
        let open = within(y, z);
        if open < 0. {
            // The stones about an arch stand out in a step.
            let ring = z > 62. && y.abs() > OPEN.0 && y.abs() < OPEN.1;
            dark = Some(if ring && open > -1.3 { 0.36 } else if ring && open > -2.2 { 0.8 } else { 0.55 + smooth(74., 79., z) * 0.2 + laid(y, z) });
        } else {
            // In the arch: its far side is stone still, or it is open.
            let back = t + ARCHED.0 * 2.;
            let (y, z) = (EYE.1 + left * back, EYE.2 + up * back);
            if within(y, z) < 0. {
                dark = Some(if z > 64. { 0.92 } else { 0.76 } + laid(z * 0.4, z));
            }
        }
    }
    dark
}

/// A step of `of` shades, 0 the first and lightest.
fn shade(v: f64, of: u8, x: i32, y: i32) -> u8 {
    (v * of as f64 + (dither(x, y) - 0.5) * 0.5).floor().clamp(0., of as f64 - 1.) as u8
}

/// From one packed colour to another, `k` of 256 parts.
fn blend(a: u32, b: u32, k: u32) -> u32 {
    let part = |shift: u32| (((a >> shift & 0xff00ff) * (256 - k) + (b >> shift & 0xff00ff) * k) >> 8) & 0xff00ff;
    part(0) | part(8) << 8 | 0xff000000
}

// ------------------------------------------------------------------ The city

struct Window {
    at: usize,
    /// Who is there: how late they are up, and the colour of their light.
    who: f64,
    light: u8,
    cell: u8,
}
const LIGHTS: [u32; 6] = [0xffd884, 0xffc060, 0xfff0c8, 0xffe0a0, 0xc8e4ff, 0xffa858];

/// What stands still, while it is built.
struct Site {
    stage: Stage,
    windows: Vec<Window>,
    /// How much of a pixel is thin rope.
    ropes: Vec<u8>,
    k: f64,
}

/// Outlines from the tip down, by parts of the height: how far down, and half as wide as it is there.
type Outline = &'static [(f64, f64)];
const EMPIRE: Outline = &[
    (0., 0.004), (0.06, 0.004), (0.06, 0.008), (0.155, 0.008), (0.155, 0.014), (0.18, 0.017), (0.2, 0.018), (0.255, 0.024), (0.27, 0.036), (0.27, 0.048),
    (0.285, 0.048), (0.285, 0.066), (0.33, 0.066), (0.33, 0.078), (0.44, 0.078), (0.44, 0.087), (0.72, 0.087), (0.72, 0.115), (0.84, 0.115), (0.84, 0.15), (1., 0.15),
];
const CHRYSLER: Outline = &[
    (0., 0.004), (0.13, 0.006), (0.17, 0.013), (0.24, 0.027), (0.3, 0.042), (0.355, 0.053), (0.38, 0.056), (0.38, 0.062), (0.4, 0.062), (0.4, 0.056),
    (0.72, 0.056), (0.72, 0.075), (0.84, 0.075), (0.84, 0.1), (1., 0.1),
];
const PINE: Outline = &[
    (0., 0.005), (0.09, 0.005), (0.09, 0.016), (0.13, 0.026), (0.13, 0.04), (0.19, 0.04), (0.19, 0.058), (0.27, 0.058), (0.27, 0.074),
    (0.6, 0.074), (0.6, 0.1), (1., 0.1),
];
const WALL_STREET: Outline = &[(0., 0.004), (0.08, 0.006), (0.27, 0.06), (0.27, 0.072), (0.36, 0.072), (0.36, 0.088), (1., 0.088)];

impl Site {
    /// A tower by its outline, light on its left. `paint` has its last say on each pixel, by how far down and across it is.
    fn outline(&mut self, (x, foot, tall): (i32, i32, f64), shape: Outline, wall: u8, paint: impl Fn(f64, i32, i32) -> Option<u8>) {
        for row in 0..round(tall) {
            let v = (row as f64 + 0.5) / tall;
            let at = shape.windows(2).rfind(|p| p[0].0 <= v).map_or(0., |p| mix(p[0].1, p[1].1, clamp((v - p[0].0) / (p[1].0 - p[0].0).max(1e-9))));
            let half = round(at * tall - 0.3);
            for i in -half..=half {
                let shade = (i > half / 3) as u8;
                let window = half > 2 && i.abs() < half && (i + half) % 2 == 1 && row % 3 != 0;
                let y = foot - round(tall) + row;
                self.stage.set(x + i, y, paint(v, i, half).unwrap_or(if window { wall + 1 + shade } else { wall + shade }));
                if window {
                    self.window(x + i, y, if shade == 1 { 0.9 } else { 0.72 });
                }
            }
        }
    }

    /// Someone may be up at this pixel; the higher `late`, the fewer are.
    fn window(&mut self, x: i32, y: i32, late: f64) {
        let (w, h) = (self.stage.canvas.width, self.stage.canvas.height);
        if x >= 0 && x < w && y >= 0 && y < h {
            let at = (y * w + x) as usize;
            // Whole floors are of one mind, as offices are.
            let floor = hash((x / 14) as f64, y as f64 + 300.);
            let who = (hash(x as f64 * 3.1, y as f64 * 1.7) * 0.7 + floor * 0.3) * 1.25 * late + 0.02;
            self.windows.push(Window { at, who, light: (hash(x as f64 + 7., (y / 2) as f64) * 6.) as u8, cell: self.stage.back[at] });
        }
    }

    /// A plain building: one of five walls, windows in one of three ways, and something on its roof.
    fn building(&mut self, (x, foot): (i32, i32), (across, tall): (i32, i32), row: u8, seed: f64) {
        let kind = [0, 1, 2, 3, 4, 0, 1, 3][(hash(seed, 102.) * 8.) as usize];
        let wall = WALL + row * 15 + kind * 3;
        let side = (across as f64 * (0.2 + hash(seed, 103.) * 0.16)) as i32;
        let (top, style) = (foot - tall, (hash(seed, 104.) * 3.) as i32);
        let narrow = if across > 9 && hash(seed, 105.) > 0.5 { tall / 5 } else { 0 };
        for y in 0..tall {
            let inset = if y < narrow { across / 6 } else { 0 };
            for i in inset..across - inset {
                let dark = i >= across - side;
                let edge = i == inset || i == across - inset - 1 || i == across - side || y < 2 || y == narrow;
                let glass = !edge && match style { 0 => y % 3 != 0 && i % 2 == 1, 1 => y % 3 == 0, _ => y % 2 == 0 && i % 3 != 0 };
                self.stage.set(x + i, top + y, wall + (dark as u8 + glass as u8).min(2));
                if glass {
                    self.window(x + i, top + y, if style == 1 { 1.2 } else { 0.95 });
                }
            }
        }
        let on = across / 3;
        match (hash(seed, 106.) * 5.) as i32 {
            0 | 1 => self.stage.rect(x + on, top - 2 - on / 5, across - on * 2, 2 + on / 5, wall + 1),
            2 if row > 0 => {
                self.stage.rect(x + on, top - 3, 3, 3, wall + 2);
                self.stage.rect(x + across / 2, top - 7, 1, 7, wall + 2);
            }
            _ => {}
        }
    }

    fn rope(&mut self, from: (f64, f64), to: (f64, f64), thick: u8) {
        let (w, h) = (self.stage.canvas.width, self.stage.canvas.height);
        let long = (to.0 - from.0).abs().max((to.1 - from.1).abs()).ceil().max(1.);
        for i in 0..=long as i32 {
            let v = i as f64 / long;
            let (x, y) = (round(mix(from.0, to.0, v)), round(mix(from.1, to.1, v)));
            if x >= 0 && x < w && y >= 0 && y < h {
                let r = &mut self.ropes[(y * w + x) as usize];
                *r = r.saturating_add(thick).min(210);
            }
        }
    }

    /// Cables, what hangs from them, and the ropes that fan out from a tower, from `a` to `b` metres along.
    fn cables(&mut self, view: &View, a: f64, b: f64, towers: &[f64]) {
        for y in CABLES {
            let near = if y < -5. { 1. } else { 0.6 };
            let mut x = (a / 9.).ceil() * 9.;
            while x < b {
                let fade = clamp(150. / (x - EYE.0)) * near;
                self.rope(view.at(x, y, cable(x)), view.at(x, y, road(x) + 2.), (80. * fade) as u8);
                x += if y.abs() > 5. { 9. } else { 18. };
            }
            for tower in towers {
                for i in 1..=14 {
                    for way in [-1., 1.] {
                        let end = tower + way * (8. + i as f64 * 8.);
                        if end > a && end < b && (y.abs() > 5. || i % 2 == 0) {
                            let fade = clamp(150. / (end - EYE.0)) * near;
                            self.rope(view.at(tower + way * 8., y, 80.), view.at(end, y, road(end) + 2.), (105. * fade) as u8);
                        }
                    }
                }
            }
            let n = 60;
            for i in 0..n {
                let part = |i: i32| view.at(mix(a, b, i as f64 / n as f64), y, cable(mix(a, b, i as f64 / n as f64)));
                let (p, q) = (part(i), part(i + 1));
                let size = view.size / (mix(a, b, i as f64 / n as f64) - EYE.0);
                for j in 0..round(size * 0.7).clamp(1, 4) {
                    self.rope((p.0, p.1 + j as f64), (q.0, q.1 + j as f64), if size > 0.9 { 200 } else { 130 });
                }
            }
        }
    }

    /// The road and its trusses, from `a` to `b` metres along.
    fn deck(&mut self, view: &View, a: f64, b: f64) {
        let w = self.stage.canvas.width;
        let (near, far) = (-ROAD - EYE.1, ROAD - EYE.1);
        for px in 0..w {
            let left = view.x - px as f64;
            if left <= 0. {
                break;
            }
            let along = view.size * near / left;
            let x = along + EYE.0;
            if x < a || x > b {
                continue;
            }
            let size = view.size / along;
            let row = |z: f64| view.y - (z - EYE.2) * size;
            let (top, low) = (round(row(road(x) + 3.4)), round(row(road(x) - 2.)));
            // Seen from below: its beams, as far as the other side.
            let beyond = (view.size * far / left).min(b - EYE.0);
            let end = round(view.y - (road(beyond + EYE.0) - 2. - EYE.2) * view.size / beyond);
            for y in low..=end {
                let v = along + (beyond - along) * (y - low) as f64 / (end - low).max(1) as f64;
                self.lay(px, y, IRON + if (v / 5.).fract() < 0.35 { 3 } else { 4 });
            }
            let thin = low - top;
            for y in top..=low {
                let (v, u) = ((y - top) as f64 / thin.max(1) as f64, x / 5.);
                let u = u - u.floor();
                let line = size.recip() / 5.;
                let post = u < line * 1.2;
                let brace = (u - v).abs() < line * 1.1 || (1. - u - v).abs() < line * 1.1;
                let rail = y == top || (thin > 9 && (v - 0.4).abs() * (thin as f64) < 0.6);
                let cell = if y >= low - thin / 7 { 1 } else if rail { 0 } else if thin > 5 && (post || brace) { 1 } else if thin > 5 { 3 } else { 2 };
                self.lay(px, y, IRON + cell);
            }
        }
    }

    /// Sets a pixel in front of all ropes so far.
    fn lay(&mut self, x: i32, y: i32, cell: u8) {
        let (w, h) = (self.stage.canvas.width, self.stage.canvas.height);
        if x >= 0 && x < w && y >= 0 && y < h {
            self.ropes[(y * w + x) as usize] = 0;
            self.stage.set(x, y, cell);
        }
    }

    fn tower(&mut self, view: &View, foot: f64, cell: u8, of: u8) {
        let (from, to) = (view.at(foot - 10., 23., 85.), view.at(foot - 10., -23., 0.));
        let to = (view.at(foot + 10., -21., 0.).0, to.1);
        for y in round(from.1)..=round(to.1) {
            for x in round(from.0)..=round(to.0) {
                if let Some(dark) = granite(view, foot, x as f64, y as f64) {
                    self.lay(x, y, cell + shade(dark, of, x, y));
                }
            }
        }
    }

    /// A round head of leaves, lit from the upper left.
    fn tree(&mut self, x: i32, y: i32, r: f64) {
        let n = r.ceil() as i32 + 1;
        for j in -n..=n {
            for i in -n..=n {
                let ragged = 0.72 + noise((x + i) as f64 / 2.2, (y + j) as f64 / 2.2) * 0.5;
                if (i as f64).hypot(j as f64 * 1.1) < r * ragged {
                    let v = 0.42 + (i as f64 * 0.5 + j as f64) / r * 0.32 + (noise((x + i) as f64 / 2., (y + j) as f64 / 1.5 + 60.) - 0.5) * 0.7;
                    self.lay(x + i, y + j, LEAF + shade(v, 4, i, j));
                }
            }
        }
    }

    /// A warehouse of brick with round windows, its roof at `top`.
    fn warehouse(&mut self, x: i32, top: i32, across: i32, seed: f64) {
        let (h, k) = (self.stage.canvas.height, self.k);
        let deep = round(5. * k).max(2);
        let wall = BRICK + 1 + (hash(seed, 142.) > 0.5) as u8;
        for y in top - deep..h {
            for i in 0..across {
                let down = y - top;
                let cell = if down < 0 {
                    // The roof, seen from above.
                    if down == -deep || i == 0 || i == across - 1 { BRICK } else { ROOF + (down > -deep + 1) as u8 }
                } else if down < 2 {
                    BRICK
                } else if down == 2 || (down == 5 && i % 2 == 0) {
                    BRICK + 3
                } else {
                    let row = down / 2;
                    let block = hash(((i + row % 2 * 2) / 4) as f64 + seed, row as f64);
                    if down % 2 == 1 && block > 0.6 { wall + 1 } else if block < 0.04 { wall - 1 } else { wall }
                };
                self.lay(x + i, y, cell);
            }
        }
        let (step, high) = (round(13. * k).max(8), round(11. * k).max(6));
        let wide = step * 5 / 12;
        for wy in (top + 8..h).step_by(high as usize + 6) {
            for wx in (x + (across % step + step - wide) / 2..x + across - wide).step_by(step as usize) {
                for j in -1..high {
                    for i in -1..=wide {
                        let (u, half) = (i as f64 + 0.5 - wide as f64 / 2., wide as f64 / 2.);
                        let arch = |more: f64| u.abs() < half + more && (j as f64 + 0.5 > half || u.hypot(j as f64 + 0.5 - half) < half + more);
                        if arch(0.) {
                            let bar = i == wide / 2 || j == high / 2;
                            self.lay(wx + i, wy + j, BRICK + if bar { 3 } else { 4 });
                            if !bar {
                                // One light for the whole of it.
                                let who = hash(wx as f64, wy as f64 + 40.) * 1.3 + 0.03;
                                let at = ((wy + j) * self.stage.canvas.width + wx + i) as usize;
                                if wx + i >= 0 && wx + i < self.stage.canvas.width && wy + j < h {
                                    self.windows.push(Window { at, who, light: (hash(wx as f64, 5.) * 4.) as u8, cell: BRICK + 4 });
                                }
                            }
                        } else if arch(1.) && j as f64 <= half {
                            self.lay(wx + i, wy + j, BRICK);
                        }
                    }
                }
                self.lay(wx - 1, wy + high, BRICK);
                (0..=wide).for_each(|i| self.lay(wx + i, wy + high, BRICK));
            }
        }
    }

    /// A tank of wood on legs, as on so many roofs here.
    fn tank(&mut self, x: i32, foot: i32, r: i32) {
        let (legs, body) = (r * 5 / 4, r * 9 / 4);
        for j in 0..legs {
            for i in [-r + 1, -r / 3, r / 3, r - 1] {
                self.lay(x + i, foot - j, BRICK + 4);
            }
            let across = (j as f64 / legs as f64 * 2. * (r - 1) as f64) as i32;
            self.lay(x - r + 1 + across, foot - j, BRICK + 3);
            self.lay(x + r - 1 - across, foot - j, BRICK + 3);
        }
        for j in 0..body {
            for i in -r..=r {
                let round_ = (i as f64 / r as f64 + 0.35).abs();
                let hoop = j % (r / 2).max(3) == 1;
                let v = 0.25 + round_ * 0.42 + hoop as u8 as f64 * 0.2 + hash(i as f64, 9.) * 0.14;
                self.lay(x + i, foot - legs - j, IRON + shade(v, 5, i, j));
            }
        }
        for j in 0..=r * 3 / 4 {
            let half = r + 1 - j * 4 / 3;
            for i in -half..=half {
                self.lay(x + i, foot - legs - body - j, if i < -half / 4 { ROOF } else { ROOF + 1 });
            }
        }
    }
}

struct Car {
    /// Metres from the farther end, how fast, and whether it drives to Manhattan, on our side of the road.
    from: f64,
    away: bool,
    cab: bool,
}

pub struct NewYork {
    stage: Stage,
    clouds: Bank,
    view: View,
    windows: Vec<Window>,
    ropes: Vec<(usize, u8)>,
    /// Lamps along the cables, and along the farther shore: where, and how long they are in the water.
    beads: Vec<(f64, f64, i32)>,
    shore: Vec<(i32, i32)>,
    /// Water: from which row on, the row it mirrors about in each column, and its waves.
    water: i32,
    foot: Vec<i32>,
    waves: Vec<u8>,
    cars: Vec<Car>,
    tips: Vec<(i32, i32)>,
    /// Where steam comes from, and how big it gets.
    steam: Vec<(f64, f64, f64)>,
    empire: (f64, f64, f64),
    flag: (i32, i32),
    boat: i32,
    k: f64,
}

/// A taxi of the river: y yellow, w white, b black, g its glass.
const TAXI: [&str; 10] = [
    "..........w.................", "..........w.wwwwww..........", "......yyyyyywgwgwgw.........", "......wwwwwwwwwwwwww........", "...wggwggwggwggwggwgw.......",
    "...wggwggwggwggwggwggw......", "yyyyyyyyyyyyyyyyyyyyyyyyyyy.", "ybwbwbwbwbwbwbwbwbwbwbyyyyy.", "yyyyyyyyyyyyyyyyyyyyyyyyyy..", ".bbbbbbbbbbbbbbbbbbbbbbb....",
];

impl NewYork {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        // On a narrow screen all is smaller, under more sky.
        let size = floor.min(wide * 0.98);
        let k = size / 294.;
        let sill = round(mix(floor * 0.625, floor - size * 0.3, 0.6));
        let at = (wide * 0.235).max(size * 0.23);
        let view = View { x: at + size * 0.6, y: sill as f64, size: size * 1.08 };
        let stage = Stage::new(w, h, sill, &KEYS, &PAINTS);
        let mut site = Site { stage, windows: vec![], ropes: vec![0; (w * h) as usize], k };

        // Where the water begins on the other side, and what is behind it from left to right.
        let water = round(view.at(SPAN + 60., 0., 0.).1);
        let edge = at + size * 0.27;
        let place = |v: f64| edge + (wide - edge) * v;
        let (trade, empire, chrysler) = (round(place(0.24)), round(place(0.66)), round(place(0.88)));
        let mut tips = vec![];
        for (row, high) in [(0u8, 46.), (1, 34.)] {
            for x in 0..w {
                let n = ((x + row as i32 * 5) as f64 / (6. + row as f64 * 3.)).floor();
                let tall = high * k * (0.5 + hash(n, 90. + row as f64) * 0.7);
                site.stage.rect(x, water - round(tall), 1, round(tall), FAR + row);
            }
        }
        // How high the town goes: over Wall Street, less by the shore between, and again in Midtown.
        let town = |x: f64| {
            let (a, b) = ((x - trade as f64) / (120. * k), (x - (empire + chrysler) as f64 / 2.) / (75. * k));
            (0.32 + 0.6 * (-a * a).exp()).max(0.3 + 0.36 * (-b * b).exp())
        };
        let mut n = 0.;
        let mut fill = |site: &mut Site, row: u8, high: f64, narrow: f64, clear: &[(i32, f64)]| {
            let mut x = -4;
            while x < w {
                n += 1.;
                let across = round((narrow + hash(n, 100.) * narrow * 0.9) * k).max(5);
                let mid = x as f64 + across as f64 / 2.;
                let mut tall = high * k * town(mid) * (0.45 + hash(n, 101.) * 0.65);
                // Nothing tall in front of what the city is known by.
                for (x, most) in clear {
                    if (mid - *x as f64).abs() < 15. * k + across as f64 / 2. {
                        tall = tall.min(most * k * (0.8 + hash(n, 107.) * 0.3));
                    }
                }
                site.building((x, water), (across, round(tall).max(6)), row, n);
                x += across + (hash(n, 108.) * 3.) as i32 - 1;
            }
        };
        fill(&mut site, 0, 104., 11., &[(empire, 44.), (chrysler, 38.), (trade, 60.)]);

        // The Empire State, lit from its setbacks up.
        let tall = (118. * k).max(62.);
        site.outline((empire, water, tall), EMPIRE, WALL + 15, |v, i, half| {
            let lit = (0.155..0.44).contains(&v);
            let rib = i.abs() < half && (i + half) % 2 == 1 && v > 0.29;
            if v < 0.155 { Some(STEEL + 1) } else if lit { Some(CROWN + (rib || i > half / 3) as u8) } else { None }
        });
        tips.push((empire, water - round(tall)));
        let glow = (empire as f64, water as f64 - tall * 0.72, tall);
        // The Chrysler: arches of steel, one on the other, with windows like rays.
        let tall = (100. * k).max(54.);
        site.outline((chrysler, water, tall), CHRYSLER, WALL + 27, |v, i, half| {
            if v >= 0.38 {
                return None;
            }
            let arch = ((v - 0.13) / 0.05 - (i as f64 / (half as f64 + 0.5)).powi(2) * 0.9).rem_euclid(1.);
            let ray = v > 0.17 && v < 0.365 && i.abs() < half && arch < 0.42;
            Some(if ray { STEEL + 2 } else if i > half / 3 { STEEL + 1 } else { STEEL })
        });
        tips.push((chrysler, water - round(tall)));

        fill(&mut site, 1, 118., 14., &[(empire, 26.), (chrysler, 22.), (trade, 40.)]);
        // Two old towers downtown, one with a roof of copper.
        let (pine, street) = (trade - round(66. * k), trade - round(47. * k));
        site.outline((pine, water, 104. * k), PINE, WALL + 15, |_, _, _| None);
        site.outline((street, water, 95. * k), WALL_STREET, WALL + 15, |v, i, half| (v < 0.27).then_some(COPPER + (i > half / 4) as u8));
        // One World Trade Center: its corners lean, so that a long triangle shows on its front.
        let (tall, spire) = (round((140. * k).max(74.)), round((31. * k).max(15.)));
        let half = round((8.6 * k).max(4.));
        for y in 0..tall - spire {
            let v = y as f64 / (tall - spire) as f64;
            for i in -half..=half {
                let facet = (i as f64 + k).abs() < v * half as f64 * 0.8;
                let cap = y < (3. * k) as i32;
                let cell = if cap { 11 } else if facet { 6 - 6 * (v < 0.02) as u8 } else if i < 0 { 7 } else { 8 };
                let glass = WALL + 15 + if cap { 11 } else { cell };
                site.stage.set(trade + i, water - tall + spire + y, glass);
                if !cap && y % 2 == 0 && i.abs() < half {
                    site.window(trade + i, water - tall + spire + y, 1.15);
                }
            }
        }
        let ring = round(4. * k);
        site.stage.rect(trade - ring, water - tall + spire - 2, ring * 2 + 1, 2, WALL + 26);
        for y in 0..spire {
            let thick = (y > spire * 2 / 3) as i32;
            site.stage.rect(trade - thick, water - tall + y, thick * 2 + 1, 1, STEEL + (y % 5 != 3) as u8);
        }
        tips.push((trade, water - tall));
        // The rippled one beside it.
        let (x, tall, across) = (trade + round(24. * k), round(96. * k), round(16. * k));
        for y in 0..tall {
            for i in 0..across {
                let fold = ((i as f64 * 1.9 / k.max(0.6)) + (y as f64 / (9. * k)).sin() * 1.3 + (i / 4) as f64).sin();
                let cell = WALL + 15 + if fold > 0.3 { 12 } else if fold > -0.4 { 13 } else { 14 };
                site.stage.set(x + i, water - tall + y, cell);
                if y % 3 != 0 && fold <= 0.3 {
                    site.window(x + i, water - tall + y, 0.85);
                }
            }
        }
        fill(&mut site, 2, 50., 17., &[(trade, 24.), (empire, 17.), (chrysler, 15.)]);
        site.stage.rect(0, water - 2, w, 1, IRON + 1);
        site.stage.rect(0, water - 1, w, 1, IRON + 4);

        // The river, down to the roofs.
        site.stage.rect(0, water, w, h - water, 0);
        site.deck(&view, SPAN, SPAN + 200.);
        site.tower(&view, SPAN, PALE, 3);
        site.cables(&view, 0., SPAN, &[0., SPAN]);
        site.deck(&view, 0., SPAN);
        site.tower(&view, 0., STONE, 6);
        site.cables(&view, -90., -8., &[0.]);
        site.deck(&view, -110., -8.);

        // Each column mirrors about where what is on it meets the water.
        let base = round(view.at(-9., 0., 0.).1);
        let (left, right) = (round(view.at(-9., 21.4, 0.).0), round(view.at(9., -21.4, 0.).0));
        let corner = round(view.at(-9., -21.4, 0.).0);
        let shade = round(view.at(9., -21.4, 0.).1);
        let foot = (0..w).map(|x| if x < left || x > right { water } else if x > corner { shade } else { base }).collect();

        // Brooklyn: a quay, trees at the foot of the tower, and brick.
        let bank = |x: f64| base as f64 + 2. * k + smooth(right as f64 - 10. * k, right as f64 + 90. * k, x) * 14. * k;
        for x in 0..w {
            let top = round(bank(x as f64));
            for y in top..h {
                site.lay(x, y, if y < top + 2 { QUAY } else if y == top + 2 { BRICK + 4 } else { LEAF + 2 + (dither(x, y) > 0.6) as u8 });
            }
        }
        // Row behind row, as far down as there is ground before the roofs.
        let rows = 1 + (((h - LIFT - base) as f64 / k - 24.) / 9.).max(0.) as i32;
        for i in 0..w / 5 * rows {
            let (v, down) = ((i % (w / 5)) as f64, (i / (w / 5)) as f64);
            let x = v * 5. + hash(v, 130. + down * 7.) * 4.;
            let low = smooth(left as f64 + 20. * k, right as f64, x);
            if hash(v, 133. + down * 7.) > low * 0.55 {
                let y = bank(x) + (3. - 8. * (1. - low) + hash(v, 131. + down * 7.) * 9. + down * 9.) * k;
                site.tree(round(x), round(y), (5.5 + hash(v, 132.) * 5.) * k.max(0.6) * (1.3 - low * 0.4));
            }
        }
        let mut steam = vec![];
        let mut x = -round(8. * k);
        let mut n = 0.;
        while x < w {
            n += 1.;
            let across = round((44. + hash(n, 140.) * 34.) * k.max(0.6));
            let mid = x as f64 + across as f64 / 2.;
            let top = round(floor - (3. + hash(n, 141.) * 17. + 10. * smooth(0.72, 1., mid / wide)) * k);
            site.warehouse(x, top, across, n);
            // A chimney.
            if n as i32 % 2 == 1 {
                let (cx, high) = (x + across / 4, round(9. * k).max(5));
                for j in 0..high {
                    (0..4).for_each(|i| site.lay(cx + i, top - j, BRICK + if j + 1 == high { 0 } else if i > 1 { 3 } else { 1 }));
                }
                steam.push((cx as f64 + 1.5, (top - high) as f64, k.max(0.6)));
            }
            x += across;
        }
        let r = round(8. * k).max(4);
        let x = w - round(26. * k);
        let roof = (0..h).rev().find(|y| site.stage.back[(y * w + x) as usize] < BRICK || site.stage.back[(y * w + x) as usize] > ROOF + 1).unwrap_or(0);
        site.tank(x, roof + 3, r);

        let Site { stage, mut windows, ropes, .. } = site;
        // Only what nothing was built in front of.
        windows.retain(|v| stage.back[v.at] == v.cell);
        let mut lit = std::collections::HashSet::new();
        windows.retain(|v| lit.insert(v.at));
        tips.retain(|(x, y)| *x < w && *y >= 0 && stage.back[(y * w + x) as usize] >= WALL);
        // Steam from two roofs over there.
        for v in [0.42, 0.78] {
            let x = round(place(v)).min(w - 1);
            let y = (0..water).find(|y| stage.back[(y * w + x) as usize] >= WALL).unwrap_or(water);
            steam.push((x as f64, y as f64, 0.55 * k.max(0.6)));
        }
        let mut beads = vec![];
        for y in [CABLES[0], CABLES[3]] {
            for x in (-6..36).map(|i| i as f64 * 13.5).filter(|x| x.abs() > 9. && *x < SPAN - 30.) {
                let (px, py) = view.at(x, y, cable(x) + 0.6);
                let (i, j) = (round(px), round(py));
                let seen = i >= 0 && i < w && j >= 0 && (x < 0. || !(STONE..PALE).contains(&stage.back[(j * w + i) as usize]));
                // Far off they would run into one another.
                let apart = beads.last().is_none_or(|b: &(f64, f64, i32)| (b.0 - px).hypot(b.1 - py) > 4.5);
                if seen && apart {
                    beads.push((px, py, round(view.size / (x - EYE.0) * 1.3).clamp(1, 4)));
                }
            }
        }
        let shore = (0..w).step_by(7).map(|x| x + (hash(x as f64, 150.) * 6.) as i32).map(|x| (x, 8 + (hash(x as f64, 151.) * 34. * k) as i32));
        let waves = (0..w * (h - water)).map(|i| {
            let (x, d) = ((i % w) as f64, (i / w) as f64);
            let long = 3. + d * 0.16;
            // Its end flows into its beginning.
            let f = |x: f64| noise(x / long, d * 1.7 + 11.);
            (mix(f(x), f(x - wide), smooth(wide - 40., wide, x)) * 255.) as u8
        });
        let cars = (0..26).map(|i| i as f64).map(|i| Car { from: hash(i, 160.), away: i as i32 % 2 == 0, cab: hash(i, 161.) > 0.45 });
        NewYork {
            clouds: Bank::new(w, sill, (74., 15.), 12.7, |v| 0.4 + 0.1 * smooth(0., 0.35, v) - 0.3 * smooth(0.4, 0.85, v)),
            view, windows, beads, water, foot, tips, steam, k,
            ropes: ropes.into_iter().enumerate().filter(|r| r.1 > 0).collect(),
            shore: shore.filter(|s| s.0 < w && !(STONE..IRON).contains(&stage.back[((water - 3) * w + s.0) as usize])).collect(),
            waves: waves.collect(),
            cars: cars.collect(),
            empire: glow,
            flag: { let p = view.at(0., 0., 84.); (round(p.0), round(p.1)) },
            boat: round(mix(water as f64, base as f64, 0.62)),
            stage,
        }
    }
}

/// How many are up, or at work, from 0 to 1.
fn awake(h: f64) -> f64 {
    let (morning, evening) = (smooth(5.4, 6.8, h) * (1. - smooth(7.2, 8.8, h)), smooth(17.2, 19.9, h) - smooth(22., 24., h));
    // At midnight it is 0.36 from both sides.
    0.16 + 0.34 * morning + 0.72 * evening + 0.2 * smooth(22., 24., h) + 0.2 - 0.08 * smooth(0., 2., h) - 0.12 * smooth(4.6, 6., h)
}

impl Scene for NewYork {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        let sill = self.stage.horizon;
        let (wide, high) = (self.stage.canvas.width as f64, sill as f64);
        // We look west: the sun comes over from the left after noon and goes down behind the city.
        let part = (h - 12.2) / 7.9;
        if (0. ..=1.).contains(&part) {
            let low = smooth(0.45, 1., part);
            let (x, y) = (round(wide * mix(0.3, 0.68, part)), round(high * mix(-0.16, 1.02, part.powf(1.9))));
            let colour = pack(mix3([255., 252., 232.], [255., 214., 132.], low));
            let halo = [255., mix(210., 130., low), mix(160., 56., low)];
            self.stage.canvas.disc(&self.stage.back, Disc { x, y, r: 9, colour, reach: 62, halo, power: 0.7, rings: None, crescent: false });
        }
        let part = (h + 24. - 20.4) % 24. / 9.;
        if part <= 1. {
            let (x, y) = (round(wide * mix(0.4, 0.76, part)), round(high * mix(0.2, 0.5, part * part)));
            let (colour, halo, power) = (pack([244., 238., 220.]), [110., 124., 190.], 0.42 * self.stage.night);
            let disc = Disc { x, y, r: 7, colour, reach: 36, halo, power, rings: None, crescent: true };
            self.stage.canvas.disc(&self.stage.back, disc);
        }
        self.clouds.draw(&mut self.stage, 0.7);

        let Stage { canvas, back, lut, now, night, lamps, .. } = &mut self.stage;
        let (now, night, lamps, w, rows) = (*now, *night, *lamps, canvas.width, canvas.height);
        let lights = LIGHTS.map(|c| pack(hex(c)));
        let up = awake(h);
        for window in &self.windows {
            let on = clamp((up - window.who) * 24.);
            if on > 0. {
                let i = window.at;
                canvas.pixels[i] = blend(canvas.pixels[i], lights[window.light as usize], (on * 225.) as u32);
            }
        }
        let (x, y, tall) = self.empire;
        canvas.glow(x, y, round(tall * 0.36), [150., 120., 80.], 0.24 * lamps);

        // The water: what is over it, upside down and torn by the waves, and its own colour.
        let deep = lut[DEEP as usize];
        let (light, town) = (lut[SKY - 4], lut[FAR as usize + 1]);
        for y in self.water..rows {
            let d = y - self.water;
            let drift = (now * (1.2 + d as f64 * 0.05)) as i32 % w;
            let own = (118 - d / 2).max(70) as u32;
            let line = &self.waves[(d * w) as usize..][..w as usize];
            for x in 0..w {
                let i = (y * w + x) as usize;
                if back[i] != 0 {
                    continue;
                }
                let wave = line[((x + drift) % w) as usize] as i32;
                let foot = self.foot[x as usize].min(y);
                let sway = ((wave - 128) * (3 + d)) >> 10;
                let over = (foot - 1 - (y - foot) * 5 / 4 - (wave >> 6)).max(0) * w + (x + sway).clamp(0, w - 1);
                // The road is so high over the river that its picture would lie at our feet.
                let iron = (IRON..IRON + 5).contains(&back[over as usize]);
                let seen = blend(if iron { town } else { canvas.pixels[over as usize] }, deep, own);
                canvas.pixels[i] = if wave > 196 { blend(seen, light, 46) } else if wave < 74 { blend(seen, deep, 90) } else { seen };
            }
        }
        for (x, long) in &self.shore {
            canvas.glow(*x as f64, self.water as f64 - 3., 4, [255., 170., 80.], (0.3 + (*long % 7) as f64 * 0.06) * lamps);
            for d in 0..*long {
                let i = ((self.water + d) * w + x) as usize;
                let sway = (now * 1.3 + d as f64 * 0.9 + *x as f64).sin();
                if back.get(i) == Some(&0) && (d + x) % 3 != 0 {
                    let v = (1. - d as f64 / *long as f64) * (0.6 + 0.3 * sway) * lamps;
                    canvas.add(i, [190. * v, 116. * v, 56. * v]);
                }
            }
        }

        // The taxi on the river, with its wake.
        let x = round((now * 4.5 + wide * 0.5) % (wide + 110.)) - 60;
        let y = self.boat + ((now * 0.9).sin() > 0.4) as i32;
        let wet = |canvas: &mut Canvas, x: i32, y: i32, c: u32, k: u32| {
            if x >= 0 && x < w && y < rows && back[(y * w + x) as usize] == 0 {
                let i = (y * w + x) as usize;
                canvas.pixels[i] = blend(canvas.pixels[i], c, k);
            }
        };
        for i in 0..44 {
            let v = i as f64 / 44.;
            if hash(i as f64 - (now * 3.).floor(), 170.) > v {
                wet(canvas, x - i, y + (i & 1) * (i / 16), lut[FOAM as usize], ((1. - v) * 190.) as u32);
            }
        }
        for (j, line) in TAXI.iter().enumerate() {
            for (i, c) in line.bytes().enumerate() {
                let glass = blend(lut[BOAT as usize + 2], lights[0], (lamps * 256.) as u32);
                let c = match c { b'y' => lut[BOAT as usize], b'w' => lut[BOAT as usize + 1], b'b' => lut[BOAT as usize + 2], b'g' => glass, _ => continue };
                let j = j as i32;
                wet(canvas, x + i as i32, y - 9 + j, c, 256);
                if (j + round(now)) % 3 != 0 {
                    wet(canvas, x + i as i32, y + 10 - j, c, 80);
                }
            }
        }

        // Ropes are thinner than a pixel: what is behind them shows.
        let rope = lut[IRON as usize + 2];
        for (i, k) in &self.ropes {
            canvas.pixels[*i] = blend(canvas.pixels[*i], rope, *k as u32);
        }
        // Cars: red lamps go to Manhattan, white ones come from there.
        for (n, car) in self.cars.iter().enumerate() {
            let trip = SPAN + 150.;
            let gone = (car.from * trip + now * 11.) % trip;
            let x = if car.away { gone - 90. } else { trip - 90. - gone };
            if x < -100. {
                continue;
            }
            let (px, py) = self.view.at(x, if car.away { -10. } else { -6. }, road(x) + 3.8);
            let (i, j) = (round(px), round(py));
            let size = self.view.size / (x - EYE.0);
            if i < 0 || i >= w || j < 0 || (x > -9. && (STONE..PALE).contains(&back[(j * w + i) as usize])) {
                continue;
            }
            let body = if car.cab { lut[BOAT as usize] } else { lut[BOAT as usize + 1 + n % 2] };
            for a in 0..round(size * 3.).clamp(1, 9) {
                for b in 0..round(size * 1.3).clamp(1, 4) {
                    if b > 1 && (a < 2 || a > round(size * 3.) - 3) {
                        continue;
                    }
                    canvas.put((i + a) as f64, (j - b) as f64, body);
                }
            }
            let colour = if car.away { [255., 50., 30.] } else { [255., 236., 180.] };
            canvas.glow(px, py, round(size * 3.).clamp(2, 7), colour, 0.95 * lamps);
        }
        for (x, y, r) in &self.beads {
            canvas.glow(*x, *y, *r + 1, [150., 200., 180.], mix(0.45, 0.9, *r as f64 / 4.) * lamps);
        }

        // The flag on the tower.
        let (x, y) = self.flag;
        let long = round(12. * self.k).max(6);
        (0..long + 2).for_each(|j| canvas.put(x as f64, (y - j) as f64, lut[IRON as usize + 3]));
        for i in 0..long {
            let wave = (i as f64 * 0.8 - now * 3.).sin() * i as f64 / long as f64;
            for j in 0..long * 5 / 9 {
                let c = if i < long * 2 / 5 && j < long / 3 { WALL + 38 } else if j % 2 == 0 { BRICK + 1 } else { BOAT + 1 };
                canvas.put((x - 1 - i) as f64, (y - long - 1 + j) as f64 + wave, lut[c as usize]);
            }
        }

        // Steam, a puff after the other.
        let white = mix3(hex(0xf0f4f8), hex(0x646480), night);
        let white = pack(mix3(white, hex(0xd08c84), clamp(lamps - night) * 0.6));
        for (n, (x, y, size)) in self.steam.iter().enumerate() {
            for i in 0..8 {
                let age = (now / 9. + i as f64 / 8. + n as f64 * 0.37).fract();
                let (px, py) = (x + (age * 1.6 + (age * 5. + n as f64).sin() * 0.25) * 13. * size, y - age * 30. * size);
                let r = (1.4 + age * 6.) * size;
                let power = (age * PI).sin() * (1. - age) * 0.85;
                for b in -round(r)..=round(r) {
                    for a in -round(r)..=round(r) {
                        let (i, j) = (round(px) + a, round(py) + b);
                        let v = 1. - (a as f64).hypot(b as f64) / (r + 0.5);
                        if v > 0. && i >= 0 && i < w && j >= 0 && j < rows {
                            let k = ((v * 1.6).min(1.) * power * 5. + dither(i, j)).floor() * 0.2;
                            let at = (j * w + i) as usize;
                            canvas.pixels[at] = blend(canvas.pixels[at], white, (k * 230.).min(230.) as u32);
                        }
                    }
                }
            }
        }
        // Red lights on the tips, each with a breath of its own.
        for (n, (x, y)) in self.tips.iter().enumerate() {
            let breath = 0.45 + 0.4 * (now * 1.1 + n as f64 * 2.1).sin();
            canvas.glow(*x as f64, *y as f64, 4, [255., 40., 40.], breath * lamps);
        }
    }
}
