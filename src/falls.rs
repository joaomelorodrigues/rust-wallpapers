//! A great waterfall in a rainforest: three leaps down a mossy cliff into a turquoise pool.

use crate::art::*;
use crate::stage::*;
use std::f64::consts::PI;

const NIGHT: Key = Key {
    hour: 0., sky: [0x060c22, 0x0a1633, 0x112446, 0x1a3658, 0x244a68], far: 0x26506a, near: 0x030c16,
    cloud: [0x14263f, 0x2c4a66], light: [0.17, 0.3, 0.42],
};
const NOON: Key = Key {
    hour: 9.5, sky: [0x3aa0dc, 0x5cb8e6, 0x8cd2ec, 0xbce8ec, 0xe0f6e8], far: 0xbce8d8, near: 0x0a3024,
    cloud: [0xcdeaf0, 0xffffff], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key { hour: 7., sky: [0x6c8cc4, 0xa4a4cc, 0xe4b4b8, 0xfccca4, 0xffe8b8], far: 0xf0c8a8, near: 0x1a2c34, cloud: [0xdc9ca4, 0xffe4c4], light: [0.98, 0.8, 0.7] },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key { hour: 18.2, sky: [0x5888b8, 0x98a8b0, 0xe4bc88, 0xfcc468, 0xffdc88], far: 0xf0bc74, near: 0x20281c, cloud: [0xd08c5c, 0xffe0a0], light: [1.06, 0.84, 0.6] },
    Key { hour: 19.8, sky: [0x2c2c5c, 0x4c4078, 0x845888, 0xc07488, 0xe89c88], far: 0x84648c, near: 0x121a2c, cloud: [0x5c4470, 0xd88890], light: [0.54, 0.48, 0.66] },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];

const PAINTS: [Paint; 65] = [
    // Far hills and the forest on them, from pale to nearer.
    Paint::Depth(0.92), Paint::Depth(0.82), Paint::Depth(0.72), Paint::Depth(0.62), Paint::Depth(0.52), Paint::Depth(0.42),
    // The wall behind the fall, in its mist: stone.
    Paint::Lit(0x9a9484, 0.2), Paint::Lit(0x747468, 0.17), Paint::Lit(0x525a56, 0.14), Paint::Lit(0x384644, 0.11), Paint::Lit(0x243434, 0.08), Paint::Lit(0x142425, 0.05),
    // Moss on it.
    Paint::Lit(0xa8cc48, 0.1), Paint::Lit(0x74a838, 0.1), Paint::Lit(0x468034, 0.09), Paint::Lit(0x28582e, 0.07), Paint::Lit(0x163c28, 0.05),
    // Leaves on the cliff.
    Paint::Lit(0xb4e058, 0.14), Paint::Lit(0x74bc44, 0.13), Paint::Lit(0x3c9040, 0.12), Paint::Lit(0x1e6838, 0.1), Paint::Lit(0x104630, 0.08), Paint::Lit(0x0a2e26, 0.05),
    // Leaves near us.
    Paint::Lit(0x88cc48, 0.), Paint::Lit(0x48983c, 0.), Paint::Lit(0x1f6a36, 0.), Paint::Lit(0x0f4630, 0.), Paint::Lit(0x092e26, 0.), Paint::Lit(0x061e1c, 0.),
    // Wet stones: the shine on them, and down to their dark side.
    Paint::Lit(0xdcecec, 0.), Paint::Lit(0x8c9a98, 0.), Paint::Lit(0x5c6c6c, 0.), Paint::Lit(0x3c4c50, 0.), Paint::Lit(0x243438, 0.), Paint::Lit(0x122024, 0.),
    // Bark.
    Paint::Lit(0xa08058, 0.), Paint::Lit(0x6c5440, 0.), Paint::Lit(0x443830, 0.), Paint::Lit(0x241f20, 0.),
    // The falling water, from white to where the stone shines through.
    Paint::Lit(0xffffff, 0.), Paint::Lit(0xe4f6fa, 0.), Paint::Lit(0xb8e0ec, 0.), Paint::Lit(0x84bcd0, 0.), Paint::Lit(0x5492a8, 0.),
    // The pool, from foam to its deep.
    Paint::Lit(0xf4fffc, 0.), Paint::Lit(0xa8f4e4, 0.), Paint::Lit(0x60e0cc, 0.), Paint::Lit(0x30c4b8, 0.),
    Paint::Lit(0x18a0a0, 0.), Paint::Lit(0x107c88, 0.), Paint::Lit(0x0c586a, 0.), Paint::Lit(0x0a3c4c, 0.),
    // Birds: red, dark red, yellow, blue, dark blue, black, white, orange.
    Paint::Lit(0xf03c28, 0.), Paint::Lit(0xa81c24, 0.), Paint::Lit(0xffd43c, 0.), Paint::Lit(0x3c8cf0, 0.),
    Paint::Lit(0x2048a8, 0.), Paint::Lit(0x141820, 0.), Paint::Lit(0xfcf8e4, 0.), Paint::Lit(0xf88c20, 0.),
    // Mushrooms: cap, its edge, and stem. They shine once it is dark.
    Paint::Lamp(0xe8a470, 0x6cffd8), Paint::Lamp(0xb06848, 0x2cc8b4), Paint::Lamp(0xf4e4c8, 0xa8f4dc),
    // Flowers.
    Paint::Lit(0xff6484, 0.), Paint::Lit(0xffc83c, 0.),
];
const FAR: u8 = PAINT;
const WALL: u8 = PAINT + 6;
const MOSS: u8 = PAINT + 12;
const LEAF: u8 = PAINT + 17;
const NEAR: u8 = PAINT + 23;
const STONE: u8 = PAINT + 29;
const BARK: u8 = PAINT + 35;
const FALL: u8 = PAINT + 39;
const POOL: u8 = PAINT + 44;
const BIRD: u8 = PAINT + 52;
const SHROOM: u8 = PAINT + 60;
const FLOWER: u8 = PAINT + 63;

type Sprite = &'static [&'static str];

/// A scarlet macaw that flies to the right: wings up, level, and down.
const MACAW: [Sprite; 3] = [
    &[
        "......bbB..........", ".......bbbB........", ".......bbbbB.......", "........ybbB.......",
        "........yyybR......", ".........ryyrr.....", "........rrrrrrrr...", "...rrrrrrrrrrrrwwk.",
        "rrrRRrrrRRRRrrrrkk.", "bbRR.....RRRR...k..", "...................", "...................", "...................", "...................",
    ],
    &[
        "...................", "...................", "...................", "...................",
        "......BBbbb........", ".....BBbbbyyrr.....", ".......Bbyyrrrrr...", "...rrrrrrrrrrrrwwk.",
        "rrrRRrrrRRRRrrrrkk.", "bbRR.....RRRR...k..", "...................", "...................", "...................", "...................",
    ],
    &[
        "...................", "...................", "...................", "...................",
        "...................", "...................", "........rrrrrrrr...", "...rrrrrryyrrrrwwk.",
        "rrrRRrrryyyRrrrrkk.", "bbRR...ybbyR....k..", "......bbbb.........", ".....bbbB..........", "....bbB............", "...................",
    ],
];
/// A toucan on its branch, looking right and looking left.
const TOUCAN: [Sprite; 2] = [
    &[
        "....kkkk.......", "...kkkkkkoooo..", "...kkkwkkyoooo.", "...kkyyyy...ook", "...kyyyyy......",
        "..kkkyyyk......", "..kkkkkkk......", ".kkkkkkkk......", ".kkkkkkk.......", ".kkkkkk........",
        "..kkrrk........", "..kk.y.y.......", ".kkk...........", ".kkk...........", ".kk............",
    ],
    &[
        ".......kkkk....", "..ooookkkkkk...", ".ooooykkwkkk...", "koo...yyyykk...", "......yyyyyk...",
        "......kyyykkk..", "......kkkkkkk..", "......kkkkkkkk.", ".......kkkkkkk.", "........kkkkkk.",
        "........krrkk..", ".......y.y.kk..", "...........kkk.", "...........kkk.", "............kk.",
    ],
];
const SHROOMS: Sprite = &["...mm.....", "..mmmm....", ".mmmmmm...", ".nnnnnn.m.", "...ss..mmm", "...ss..nnn", "...ss...s."];

fn paint(c: u8) -> u8 {
    match c {
        b'r' => BIRD,
        b'R' => BIRD + 1,
        b'y' => BIRD + 2,
        b'b' => BIRD + 3,
        b'B' => BIRD + 4,
        b'k' => BIRD + 5,
        b'w' => BIRD + 6,
        b'o' => BIRD + 7,
        b'm' => SHROOM,
        b'n' => SHROOM + 1,
        b's' => SHROOM + 2,
        _ => 0,
    }
}

/// Every pixel of a sprite with its foot at a place, `size` times as big.
fn sprite(rows: Sprite, x: f64, foot: f64, size: f64, mut put: impl FnMut(f64, f64, u8)) {
    let (wide, high) = (rows[0].len() as f64 * size, rows.len() as f64 * size);
    for j in 0..round(high) {
        let row = rows[(((j as f64 + 0.5) / size) as usize).min(rows.len() - 1)].as_bytes();
        for i in 0..round(wide) {
            let cell = paint(row.get(((i as f64 + 0.5) / size) as usize).copied().unwrap_or(b'.'));
            if cell != 0 {
                put(x - wide / 2. + i as f64, foot - high + j as f64, cell);
            }
        }
    }
}

/// A step of `of` shades, 0 the first and lightest.
fn shade(v: f64, of: u8, x: i32, y: i32) -> u8 {
    (v * of as f64 + dither(x, y) - 0.5).floor().clamp(0., of as f64 - 1.) as u8
}

/// A heap of leaves, light from above and from `light`: -1 left, 1 right.
fn leaves(stage: &mut Stage, x: f64, y: f64, size: (f64, f64), light: f64, seed: f64, cell: impl Fn(f64, i32, i32) -> u8) {
    for j in -round(size.1)..=round(size.1) {
        for i in -round(size.0)..=round(size.0) {
            let (px, py) = (i as f64 / size.0, j as f64 / size.1);
            if px * px + py * py > 1.12 {
                continue;
            }
            let clump = noise(i as f64 / 4. + seed * 7., j as f64 / 3.) * 0.65 + noise(i as f64 / 1.7, j as f64 / 1.3 + seed) * 0.35;
            if px * px + py * py > 0.5 + clump * 0.62 {
                continue;
            }
            let v = 0.52 + py * 0.36 - px * light * 0.2 + (0.5 - clump) * 0.85;
            let (px, py) = (round(x) + i, round(y) + j);
            stage.set(px, py, cell(v, px, py));
        }
    }
}

/// One leaf of a palm or a tree fern: a rib that rises and falls over, with leaflets on both sides.
/// `way` is where it goes, 0 to the right and PI to the left, `long` in pixels.
fn frond(stage: &mut Stage, (x, y): (f64, f64), way: f64, long: f64, droop: f64, broad: f64, cell: impl Fn(f64) -> u8) {
    let steps = round(long * 1.25).max(4);
    let (mut px, mut py, mut a) = (x, y, way);
    // Which way it falls over.
    let over = if way.cos() >= 0. { 1. } else { -1. };
    for n in 0..steps {
        let k = n as f64 / steps as f64;
        px += a.cos() * long / steps as f64;
        py -= a.sin() * long / steps as f64;
        a -= over * droop / steps as f64 * (0.4 + k * 1.2);
        stage.set(round(px), round(py), cell(0.2));
        if n % 4 != 0 || k < 0.1 {
            continue;
        }
        let leaflet = broad * (k * PI * 0.94 + 0.12).sin().powf(0.7);
        for side in [-1., 1.] {
            // They point to its end, and hang.
            let b = a + side * 1.05;
            for d in 1..=round(leaflet) {
                let d = d as f64;
                let up = b.sin() * d;
                let v = 0.42 - up / broad * 0.34 + d / broad * 0.12;
                let (lx, ly) = (round(px + b.cos() * d), round(py - up + d * d / broad * 0.28));
                stage.set(lx, ly + 1, cell(v + 0.34));
                stage.set(lx, ly, cell(v));
            }
        }
    }
}

/// A long broad leaf that falls over, light on one half and dark on the other, torn here and there.
fn blade(stage: &mut Stage, (x, y): (f64, f64), way: f64, long: f64, droop: f64, broad: f64, dark: f64) {
    let steps = round(long * 2.);
    let over = if way.cos() >= 0. { 1. } else { -1. };
    let (mut px, mut py, mut a) = (x, y, way);
    for n in 0..steps {
        let k = n as f64 / steps as f64;
        px += a.cos() * long / steps as f64;
        py -= a.sin() * long / steps as f64;
        a -= over * droop / steps as f64 * (0.3 + k * 1.4);
        let half = broad * (((k - 0.2) / 0.8).max(0.) * PI).sin().powf(0.6);
        for d in round(-half)..=round(half) {
            let d = d as f64;
            if d.abs() > 2. && hash((k * 13.).floor(), d.signum() + way * 40.) > 0.72 && (k * 13.).fract() < 0.22 {
                continue;
            }
            let upper = d * over < 0.;
            let v = if d.abs() < 0.6 { 0.05 } else if upper { 0.24 } else { 0.56 } + dark + (n / 5 % 2) as f64 * 0.09 + d.abs() / broad * 0.1;
            stage.set(round(px + a.sin() * d), round(py + a.cos() * d), NEAR + (v * 6.).clamp(0., 5.) as u8);
        }
    }
}

/// A palm or a tree fern: a thin stem that leans, and its crown.
struct Palm {
    x: f64,
    foot: f64,
    tall: f64,
    lean: f64,
    /// How long its leaves are, and how many.
    crown: f64,
    count: i32,
    seed: f64,
}

fn palm(stage: &mut Stage, p: &Palm, thick: f64, bark: impl Fn(f64) -> u8, leaf: impl Fn(f64) -> u8) {
    for d in 0..round(p.tall) {
        let k = d as f64 / p.tall;
        let half = thick * (1. - k * 0.45) + (1. - k).powi(8) * thick * 0.6;
        let x = p.x + p.lean * k * k;
        for i in round(x - half)..=round(x + half) {
            let u = (i as f64 - x) / half.max(0.7);
            stage.set(i, round(p.foot) - d, bark(0.5 + u * 0.35 + if d % 4 == 0 { 0.25 } else { 0. }));
        }
    }
    let top = (p.x + p.lean, p.foot - p.tall);
    for i in 0..p.count {
        // From both sides to the middle, so that the ones that stand up are in front.
        let k = (i / 2) as f64 / (p.count / 2).max(1) as f64;
        let side = if i % 2 == 0 { 1. } else { -1. };
        let up = -0.25 + k * 1.75 + (hash(i as f64, p.seed) - 0.5) * 0.3;
        let way = if side > 0. { up } else { PI - up };
        let long = p.crown * (0.82 + hash(i as f64, p.seed + 1.) * 0.3);
        frond(stage, top, way, long, 1.25 + hash(i as f64, p.seed + 2.) * 0.5, p.crown * 0.2, |v| leaf(v + 0.3 - k * 0.35));
    }
}

/// A boulder, wet, with moss where no water comes: a top, a front and a dark side, its corners broken off.
fn boulder(stage: &mut Stage, x: f64, y: f64, r: (f64, f64), mossy: f64, seed: f64) {
    let part = |n: f64| hash(seed, n) - 0.5;
    let cuts: [(f64, f64, f64); 6] = std::array::from_fn(|i| {
        let a = (i as f64 + 0.5 + part(i as f64) * 0.8) * PI / 3.;
        (a.cos(), a.sin(), 0.74 + part(i as f64 + 10.) * 0.3)
    });
    for j in -round(r.1)..=round(r.1 * 0.7) {
        for i in -round(r.0)..=round(r.0) {
            let (px, py) = (i as f64 / r.0, j as f64 / r.1);
            let rough = (noise(i as f64 / 5. + seed * 9., j as f64 / 4. + seed) - 0.5) * 0.16;
            if px.hypot(py) + rough > 1. || cuts.iter().any(|(a, b, far)| px * a + py * b + rough > *far) {
                continue;
            }
            let (lip, side) = (-0.22 + px * part(20.) * 0.7 + rough, 0.24 + part(21.) * 0.6 + py * 0.35 + rough);
            let (upper, dark) = (py < lip, px > side);
            let grain = noise(i as f64 / 2.6 + seed, j as f64 / 1.7) - 0.5;
            let v = if upper { 0.26 + (py - lip) * 0.16 } else if dark { 0.84 } else { 0.58 + py * 0.24 } + grain * 0.26 - if (py - lip).abs() < 0.07 { 0.14 } else { 0. };
            let (sx, sy) = (round(x) + i, round(y) + j);
            let green = fractal(sx as f64 / 7., sy as f64 / 5. + seed) + if upper { 0.2 } else { -0.12 } - py * 0.12 > 1. - mossy;
            stage.set(sx, sy, if green { MOSS + shade(v + 0.06, 5, sx, sy) } else { STONE + shade(v, 6, sx, sy) });
        }
    }
}

/// A pixel of falling water.
struct Drop {
    at: u32,
    /// Its place in `falling`: the column it is in, and its row there.
    column: u16,
    row: u16,
    /// How dark it is, in sixteenths of a shade.
    dark: u8,
    /// A thin veil lets the stone through sooner.
    thin: u8,
}

/// A pixel of the pool.
struct Ripple {
    at: u32,
    /// How deep, in sixteenths of a shade.
    dark: u8,
    /// How far from the foot of the fall, and how strong a ring is there.
    far: u16,
    ring: u8,
    /// Its place in `glints`.
    x: u16,
    y: u16,
}

/// Both pictures of streaks and of glints are this many columns and rows, and go round.
const LOOP: usize = 256;

struct Leap {
    top: f64,
    foot: f64,
    /// Its middle and half its width, at its top and at its foot.
    from: (f64, f64),
    to: (f64, f64),
}
const LEAPS: [Leap; 3] = [
    Leap { top: 0.18, foot: 0.38, from: (-0.012, 0.022), to: (-0.016, 0.036) },
    Leap { top: 0.355, foot: 0.56, from: (0.004, 0.043), to: (0.014, 0.064) },
    Leap { top: 0.53, foot: 0.755, from: (-0.008, 0.078), to: (-0.012, 0.106) },
];
/// Where the pool begins.
const SHORE: f64 = 0.745;

pub struct Falls {
    stage: Stage,
    clouds: Streaks,
    drops: Vec<Drop>,
    falling: Vec<u8>,
    pool: Vec<Ripple>,
    glints: Vec<u8>,
    /// Mist that goes round, and how much of it there is at each place.
    fog: Vec<u8>,
    misty: Vec<(u32, u8, u16, u16)>,
    bow: Vec<(u32, Rgb)>,
    rays: Vec<(u32, f64)>,
    shrooms: Vec<(f64, f64)>,
    /// Where the toucan sits.
    perch: (f64, f64),
    floor: f64,
    unit: f64,
}

impl Falls {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        // What is in the middle keeps its shape on a narrow or a very wide screen.
        let unit = wide.min(floor * 1.72);
        let mid = |x: f64| wide * 0.5 + x * unit;
        let off = |x: f64| (x - wide * 0.5) / unit;
        let size = floor.min(unit / 1.5);
        let mut stage = Stage::new(w, h, round(floor * 0.3), &KEYS, &PAINTS);

        // Hills far away, with a forest on them.
        for (i, (base, high, step)) in [(0.17, 0.1, 44.), (0.2, 0.09, 30.)].into_iter().enumerate() {
            let seed = i as f64 * 7. + 3.;
            stage.land(|x| floor * (base - high * fractal(x / step + seed, seed)) - noise(x / 3., seed) * 3., FAR + i as u8);
        }
        // The forest above the cliff, in rows, lower towards the river that comes out of it.
        for row in 0..3 {
            let count = w / 9;
            for i in 0..count {
                let n = (row * 200 + i) as f64;
                let x = (i as f64 + hash(n, 1.)) / count as f64 * wide;
                let out = off(x).abs();
                let r = floor * (0.022 + hash(n, 2.) * 0.02);
                let y = floor * (0.15 + row as f64 * 0.022 - smooth(0.02, 0.34, out) * 0.15) + r * hash(n, 3.);
                leaves(&mut stage, x, y, (r * 1.5, r), 0.3, n, |v, x, y| FAR + 1 + row as u8 + shade(v, 3, x, y));
            }
        }
        for (i, (x, y, tall, lean, crown)) in [
            (-0.175, 0.16, 0.075, 0.015, 0.05), (0.225, 0.14, 0.07, -0.02, 0.05), (-0.235, 0.15, 0.085, 0.035, 0.07), (0.17, 0.18, 0.115, 0.03, 0.075),
        ].into_iter().enumerate() {
            let p = Palm { x: mid(x), foot: floor * y, tall: floor * tall, lean: lean * floor, crown: floor * crown, count: 10, seed: i as f64 + 5. };
            palm(&mut stage, &p, 0.8, |_| FAR + 5, |v| if i > 1 { LEAF + (3. + v * 2.).clamp(3., 5.) as u8 } else { FAR + 4 + (v > 0.5) as u8 });
        }

        // The cliff: stone in upright blocks, each with a light side and a dark one.
        let top = |x: f64| {
            let out = off(x).abs();
            floor * (0.185 - smooth(0.03, 0.32, out) * 0.11) + (noise(x / 7., 4.) - 0.5) * floor * 0.03 * smooth(0.02, 0.06, out)
        };
        for x in 0..w {
            let px = x as f64;
            let out = off(px).abs();
            for y in round(top(px)).max(0)..h {
                let py = y as f64;
                let (u, v) = (px + (noise(px / 19., py / 23.) - 0.5) * 15., py + (noise(px / 13., py / 17. + 40.) - 0.5) * 12.);
                let column = (u / 11.).floor();
                let across = u / 11. - column;
                let block = ((v + hash(column, 7.) * 40.) / 27.).floor();
                let down = (v + hash(column, 7.) * 40.) / 27. - block;
                let grain = noise(px / 2.4, py / 5.) - 0.5;
                let k = 0.56 + (hash(column, block + 90.) - 0.5) * 0.34 + (across - 0.5) * 0.3 + (down - 0.5) * 0.22 + grain * 0.3
                    + if across < 0.09 || down > 0.95 { 0.3 } else { 0. }
                    // The sides stand nearer, in their own shade; deep in under the ledges it is dark.
                    + smooth(0.13, 0.4, out) * 0.18 + smooth(0.52, 0.7, py / floor) * 0.14;
                let green = fractal(px / 16. + 3., py / 11.) + (0.5 - down) * 0.16 + smooth(0.56, 0.68, py / floor) * 0.1;
                stage.set(x, y, if green > 0.57 { MOSS + shade(k + 0.03, 5, x, y) } else { WALL + shade(k, 6, x, y) });
            }
        }
        // The steps the water comes down, each standing out before the one above.
        for (i, (from, to, y, end)) in [(-0.075, 0.1, 0.362, 0.6), (-0.165, 0.125, 0.54, 0.78)].into_iter().enumerate() {
            let seed = i as f64 * 5. + 2.;
            for x in round(mid(from))..=round(mid(to)) {
                let px = x as f64;
                let t = ((px - mid(from)) / (mid(to) - mid(from)) * 2. - 1.).clamp(-1., 1.);
                let start = floor * (y + t.abs().powi(3) * 0.075) + (noise(px / 9., seed) - 0.5) * 16. * t.abs().sqrt() + (noise(px / 3., seed) - 0.5) * 3.;
                for y in round(start)..round(floor * end) {
                    let down = (y as f64 - start) / floor;
                    let edge = noise(px / 5. + seed, y as f64 / 9.);
                    if t.abs() > 0.94 + edge * 0.1 - (0.05 - down).max(0.) {
                        continue;
                    }
                    let lines = noise(px / 3.6 + seed * 3., y as f64 / 15.) - 0.5;
                    let v = 0.2 + smooth(0., 0.05, down) * 0.42 + down * 1. + lines * 0.6 + t * 0.12;
                    let green = down < 0.012 + noise(px / 4., seed) * 0.03 || fractal(px / 9., y as f64 / 12. + seed) > 0.6;
                    stage.set(x, y, if green { MOSS + shade(v, 5, x, y) } else { WALL + shade(v, 6, x, y) });
                }
            }
        }

        // The falling water. Every pixel of it once, with its shade there.
        let mut water = vec![(255u8, 0u8); (w * h) as usize];
        let mut wet = |x: i32, y: i32, dark: f64, thin: f64| {
            if x >= 0 && x < w && y >= 0 && y < h {
                water[(y * w + x) as usize] = ((dark.clamp(0., 4.9) * 16.) as u8, (thin.clamp(0., 1.) * 80.) as u8);
            }
        };
        // Threads beside it, from a crack in the stone to the pool.
        for (i, (x, from, to, half)) in [
            (-0.122, 0.31, 0.6, 1.2), (-0.138, 0.6, SHORE, 2.6), (-0.187, 0.24, SHORE, 1.7), (-0.2, 0.36, SHORE, 0.9),
            (0.142, 0.29, SHORE, 1.2), (0.166, 0.21, 0.47, 1.5), (0.175, 0.47, SHORE, 2.8), (0.24, 0.35, SHORE, 0.9),
        ].into_iter().enumerate() {
            let half = half * unit / 494.;
            for y in round(floor * from)..round(floor * (to + 0.01)) {
                let k = (y as f64 / floor - from) / (to - from);
                let cx = mid(x) + (noise(y as f64 / 26., i as f64 + 20.) - 0.5) * 3. * k;
                let half = half * (0.6 + k * 1.1);
                for px in round(cx - half)..=round(cx + half) {
                    let u = (px as f64 - cx).abs() / (half + 0.5);
                    wet(px, y, 1.3 + u * 1.5 + k * 0.4, 0.3 + u * 0.4);
                }
            }
        }
        for (n, leap) in LEAPS.iter().enumerate() {
            let last = round(floor * leap.foot);
            for y in round(floor * leap.top)..last {
                let k = (y as f64 / floor - leap.top) / (leap.foot - leap.top);
                // Over the edge it goes round, and then it falls almost straight.
                let lip = 1. - (1. - (k / 0.09).min(1.)).powi(2) * 0.2;
                let (cx, half) = (mid(mix(leap.from.0, leap.to.0, k)), unit * mix(leap.from.1, leap.to.1, k.sqrt()) * lip);
                for x in round(cx - half - 2.)..=round(cx + half + 2.) {
                    let px = x as f64;
                    let ragged = (noise(px / 1.6, k * 2.5 + n as f64 * 9.) - 0.5) * 3.;
                    let u = (px - cx).abs() / half;
                    if (px - cx).abs() > half + ragged {
                        continue;
                    }
                    // Folds that run all the way down, and one place where the stone stands out.
                    let folds = noise((px - cx) / half * 6. + n as f64 * 13., k * 0.8) - 0.5;
                    // The stone that parts the last leap, narrow above and below.
                    let bare = n == 2 && (0.1..0.66).contains(&k) && ((px - cx) / unit - 0.05 - (noise(k * 9., 3.) - 0.5) * 0.012).abs() < 0.013 * ((k - 0.1) / 0.56 * PI).sin().sqrt();
                    if bare {
                        continue;
                    }
                    // Each leap goes over its edge a little lower at one side.
                    let slope = ((px - cx) / half * [0.05, 0.13, -0.1][n] + (noise(px / 5., n as f64 + 60.) - 0.5) * 0.09).max(-0.03);
                    if n > 0 && k < slope {
                        continue;
                    }
                    let v = 0.5 + folds * 2.6 + u.powi(4) * 1.5 + (px - cx) / half * 0.35 + smooth(0.03, 0.2, k) * 0.3 - smooth(0.8, 1., k) * 0.9 - (1. - (k - slope).max(0.) / 0.07).max(0.) * 0.8;
                    wet(x, y, v, (u.powi(6) * 0.5 + (folds - 0.22).max(0.)).min(0.7));
                }
            }
        }

        // Green on the cliff: heaps of leaves on its blocks, most of it on the sides, and over its edge.
        let dry = |x: f64, y: f64| {
            let o = off(x);
            let half = if y < floor * 0.36 { 0.052 } else if y < floor * 0.54 { 0.088 } else { 0.128 };
            o.abs() > half
        };
        let count = round(420. * wide / unit);
        for i in 0..count {
            let n = i as f64;
            let k = n / count as f64;
            let x = hash(n, 11.) * wide;
            let out = off(x).abs();
            let y = top(x) + (floor * 0.73 - top(x)) * k;
            let r = floor * (0.011 + hash(n, 13.).powi(2) * 0.026 + smooth(0.2, 0.42, out) * 0.018);
            let half = if y < floor * 0.34 { 0.045 } else if y < floor * 0.52 { 0.085 } else { 0.13 };
            // It grows in masses, with bare stone between, and only little grows by the water.
            if out - r * 1.6 / unit < half || fractal(x / 46. + 8., y / 30.) + smooth(0.14, 0.42, out) * 0.34 - 0.04 < 0.5 {
                continue;
            }
            // Far in, it has the mist's light; near us it is in shade.
            let dark = smooth(0.16, 0.46, out) * 0.3 + k * 0.06 + hash(n, 15.) * 0.14 - 0.04;
            let old = hash(n, 16.) > 0.72;
            leaves(&mut stage, x, y, (r * (1.2 + hash(n, 12.) * 0.8), r), -off(x).signum(), n + 40., |v, x, y| if old { MOSS + shade(v + dark, 5, x, y) } else { LEAF + shade(v + dark, 6, x, y) });
            if hash(n, 9.) > 0.93 {
                for m in 0..7 {
                    let m = m as f64;
                    stage.set(round(x + (hash(n, m + 50.) - 0.5) * r * 2.), round(y + (hash(n, m + 60.) - 0.6) * r * 1.2), FLOWER + (i % 2) as u8);
                }
            }
        }
        // What hangs from it.
        for i in 0..round(46. * wide / unit) {
            let n = i as f64;
            let x = hash(n, 17.) * wide;
            let y = top(x) + floor * hash(n, 18.) * 0.36;
            let long = floor * (0.05 + hash(n, 19.) * 0.15);
            if !dry(x - 4. * off(x).signum(), y + long) {
                continue;
            }
            for d in 0..round(long) {
                let px = round(x + (d as f64 / 11. + n).sin() * 1.2);
                let cell = LEAF + 1 + (d as f64 / long * 3.) as u8 + (d % 5 > 2) as u8;
                stage.set(px, round(y) + d, cell);
                if d % 3 == i % 3 {
                    stage.set(px + if d % 6 < 3 { 1 } else { -1 }, round(y) + d, cell);
                }
            }
        }
        // Tree ferns on the cliff.
        for (i, (x, y, tall, lean, crown)) in [
            (-0.27, 0.36, 0.07, 0.03, 0.075), (0.275, 0.33, 0.08, -0.03, 0.08), (-0.34, 0.55, 0.09, 0.03, 0.085),
            (0.33, 0.56, 0.1, -0.035, 0.09), (-0.2, 0.2, 0.05, 0.02, 0.055), (0.24, 0.16, 0.05, -0.02, 0.05),
        ].into_iter().enumerate() {
            let p = Palm { x: mid(x), foot: floor * y, tall: floor * tall, lean: lean * floor, crown: floor * crown, count: 12, seed: i as f64 + 30. };
            palm(&mut stage, &p, 1.1, |v| BARK + 2 + (v > 0.6) as u8, |v| LEAF + (v * 6.).clamp(0., 5.) as u8);
        }

        // The pool, and its banks.
        let bank = |y: f64| 0.27 + 0.2 * smooth(SHORE, 0.93, y / floor);
        let shore = round(floor * SHORE);
        let mut pool = vec![];
        for y in shore..h {
            let k = (y - shore) as f64 / (floor - shore as f64);
            for x in 0..w {
                let px = x as f64;
                let o = off(px);
                let edge = bank(y as f64) + (noise(px / 9., y as f64 / 4.) - 0.5) * 0.03;
                if o.abs() > edge || y as f64 - (noise(px / 11., 8.) * 5. * smooth(0.11, 0.15, o.abs())) < shore as f64 {
                    continue;
                }
                // Light where the fall stirs it, green and shallow by the banks, deep between.
                let far = (o * 1.05).hypot(k * 0.42);
                let foam = 1. - smooth(0.06, 0.17, (o * 0.8).hypot(k * 0.5) + (noise(px / 7., y as f64 / 2.5) - 0.5) * 0.09);
                let foam = [-0.138, -0.187, 0.142, 0.175, 0.24].iter().fold(foam, |f, at| f.max(0.8 - ((o - at) / 0.022).hypot((k - 0.02) / 0.05) * 0.6 - noise(px / 3., y as f64) * 0.3));
                let deep = 3.1 + smooth(0.08, 0.4, far) * 1.9 + k * 0.6 - smooth(0.06, 0., edge - o.abs()) * 1.2 - foam * 3.;
                pool.push(Ripple {
                    at: (y * w + x) as u32,
                    dark: ((deep + dither(x, y) - 0.5) * 16.).clamp(0., 127.) as u8,
                    far: (far * floor * 1.5 + noise(px / 15., y as f64 / 6.) * 7.) as u16,
                    ring: ((1. - smooth(0.12, 0.42, far)) * 15.) as u8,
                    x: x as u16,
                    y: (y - shore) as u16,
                });
                stage.set(x, y, 0);
            }
        }
        // Banks: earth and leaves down to the water, and stones along it.
        for i in 0..round(76. * wide / unit) {
            let n = i as f64;
            let side = if i % 2 == 0 { -1. } else { 1. };
            let k = (i / 2) as f64 / (38. * wide / unit);
            let y = floor * (SHORE - 0.02 + k * 0.4);
            let x = mid(side * (bank(y) + 0.045 + hash(n, 21.) * (wide / unit * 0.5 - bank(y)).max(0.04)));
            let r = floor * (0.028 + hash(n, 22.) * 0.03);
            leaves(&mut stage, x, y, (r * 1.7, r), -side, n + 160., |v, x, y| LEAF + 1 + shade(v + 0.06, 5, x, y));
        }
        for i in 0..56 {
            let n = i as f64;
            let side = if i % 2 == 0 { -1. } else { 1. };
            let k = (i / 2) as f64 / 28.;
            let y = floor * (SHORE + 0.004 + k * 0.36);
            let x = mid(side * (bank(y) + (hash(n, 24.) - 0.35) * 0.06));
            let r = floor * (0.009 + hash(n, 25.).powi(3) * 0.034 + k * 0.008);
            boulder(&mut stage, x, y, (r * (1.3 + hash(n, 26.) * 0.7), r), 0.36 + hash(n, 27.) * 0.2, n + 3.);
            if hash(n, 28.) > 0.5 {
                leaves(&mut stage, x + side * floor * 0.03, y - r * 0.6, (r * 2.4, r * 1.4), -side, n + 260., |v, x, y| LEAF + 1 + shade(v + 0.1, 5, x, y));
            }
        }
        // Stones that fell into the pool, more on the left, and the wet ones before us.
        for (i, (x, y, r, mossy)) in [
            (-0.142, 0.765, 0.026, 0.4), (-0.17, 0.775, 0.016, 0.2), (0.122, 0.762, 0.018, 0.25), (0.215, 0.785, 0.027, 0.42),
            (0.19, 0.798, 0.013, 0.2), (-0.255, 0.845, 0.03, 0.4), (-0.222, 0.862, 0.016, 0.2),
            (-0.335, 0.9, 0.062, 0.48), (-0.262, 0.93, 0.036, 0.3), (0.325, 0.905, 0.05, 0.46), (0.385, 0.93, 0.07, 0.5), (-0.4, 0.96, 0.075, 0.5), (0.27, 0.955, 0.03, 0.25),
            (-0.21, 1.0, 0.045, 0.4), (0.2, 1.02, 0.05, 0.42), (-0.1, 1.04, 0.036, 0.3), (0.31, 1.02, 0.06, 0.45), (0.05, 1.065, 0.04, 0.35), (-0.31, 1.03, 0.06, 0.45),
        ].into_iter().enumerate() {
            boulder(&mut stage, mid(x), floor * y, (floor * r * 1.7, floor * r), mossy, i as f64 + 50.);
        }

        // Near us: big trees at both ends, palms, and leaves in the corners.
        let near = |v: f64, x: i32, y: i32| NEAR + shade(v + 0.24, 6, x, y);
        for side in [-1., 1.] {
            let edge = |x: f64| wide * 0.5 + side * (wide * 0.5 - x * unit);
            let trunk = edge(0.035);
            for y in 0..h {
                let down = y as f64 / floor;
                let half = floor * (0.032 + smooth(0.75, 1.05, down) * 0.05) * (0.9 + noise(y as f64 / 24., side + 3.) * 0.2);
                let cx = trunk + side * (1. - down) * floor * 0.02;
                for x in round(cx - half)..=round(cx + half) {
                    let u = (x as f64 - cx) / half * side;
                    let lines = noise(x as f64 / 2.3, y as f64 / 17.) - 0.5;
                    let v = 0.56 + u * 0.34 + lines * 0.6;
                    let mossy = fractal(x as f64 / 6., y as f64 / 11.) > 0.56;
                    stage.set(x, y, if mossy { NEAR + 1 + shade(v, 4, x, y) } else { BARK + shade(v, 4, x, y) });
                }
            }
            for i in 0..26 {
                let n = i as f64 + side * 50. + 100.;
                let out = hash(n, 31.);
                let r = floor * (0.03 + hash(n, 32.) * 0.035);
                leaves(&mut stage, edge(out * 0.24), floor * (hash(n, 33.) * (0.22 - out * 0.2) - 0.01), (r * 1.7, r), -side, n, near);
            }
            for i in 0..12 {
                let n = i as f64 + side * 50. + 200.;
                let out = hash(n, 34.);
                let r = floor * (0.035 + hash(n, 35.) * 0.03);
                leaves(&mut stage, edge(out * 0.2), floor * (1.02 - (1. - out) * hash(n, 36.) * 0.16), (r * 1.6, r), -side, n, near);
            }
            leaves(&mut stage, edge(0.), floor * 0.04, (floor * 0.12, floor * 0.1), -side, side + 90., near);
            // Vines before it all.
            for i in 0..9 {
                let n = i as f64 + side * 20. + 70.;
                let (x, long) = (edge(0.03 + hash(n, 37.) * 0.2), floor * (0.16 + hash(n, 38.) * 0.3));
                for d in 0..round(long) {
                    let px = round(x + (d as f64 / 13. + n).sin() * 1.6);
                    stage.set(px, d, NEAR + 2 + (d % 6 > 3) as u8);
                    if d % 4 < 2 {
                        stage.set(px + if d % 8 < 4 { 1 } else { -1 }, d, NEAR + 1 + (d % 3) as u8);
                    }
                }
            }
            // In each corner a fern, and the long leaves of a banana behind it; more on the left.
            let toward = |up: f64| if side < 0. { up } else { PI - up };
            let much = size * if side < 0. { 1. } else { 0.82 };
            for i in 0..5 {
                let n = i as f64;
                let up = 0.42 + n * 0.27 + hash(n, side + 14.) * 0.12;
                let (foot, long) = ((edge(0.02 + hash(n, side + 24.) * 0.04), floor), much * (0.24 + hash(n, side + 4.) * 0.13));
                blade(&mut stage, foot, toward(up), long, 1. + hash(n, side + 34.) * 0.7, much * 0.024, (i % 2) as f64 * 0.12 + 0.1);
            }
            for i in 0..7 {
                let n = i as f64;
                let long = much * (0.17 + hash(n, side + 8.) * 0.1);
                frond(&mut stage, (edge(0.045), floor * 1.05), toward(-0.1 + n * 0.25), long, 1.3, much * 0.04, |v| NEAR + (v * 4.6 + 0.4 + (i % 2) as f64 * 0.8).clamp(0., 5.) as u8);
            }
        }
        // A bough for the toucan.
        let perch = (wide * 0.5 - (wide * 0.5 - 0.135 * unit), floor * 0.385);
        for d in 0..round(0.17 * unit) {
            let k = d as f64 / (0.17 * unit);
            let half = floor * mix(0.011, 0.004, k);
            let y = perch.1 + (0.8 - k) * floor * 0.03 + (noise(d as f64 / 9., 2.) - 0.5) * 3.;
            for j in round(-half)..=round(half) {
                let bark = BARK + 1 + (j as f64 > -half * 0.3) as u8 + (j as f64 > half * 0.5) as u8;
                stage.set(round(0.02 * unit) + d, round(y) + j, if j < 0 && noise(d as f64 / 4., 8.) > 0.45 { NEAR } else { bark });
            }
        }
        leaves(&mut stage, 0.185 * unit, floor * 0.385, (floor * 0.035, floor * 0.018), 1., 777., near);

        // Mushrooms, on what moss there is on the stones at these places, unless leaves hide it.
        let shrooms = [
            (-0.345, 0.9), (-0.31, 0.9), (0.31, 0.905), (0.35, 0.905), (-0.255, 0.845), (0.24, 0.87), (-0.225, 1.), (0.21, 1.02), (0.395, 0.93),
        ].into_iter().filter_map(|(x, y)| {
            let (x, y) = (round(mid(x)), round(floor * y));
            let stone = |y: i32| stage.back[(y * w + x) as usize];
            let top = (y - round(floor * 0.08)..y).filter(|y| *y > round(floor * 0.78)).find(|y| (MOSS..LEAF).contains(&stone(*y)) && !(MOSS..LEAF).contains(&stone(*y - 1)))?;
            Some((x as f64, top as f64 + 1.))
        }).collect();

        // Of the water, only what nothing is before.
        let mut drops = vec![];
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                let (dark, thin) = water[i];
                let cell = stage.back[i];
                if dark != 255 && (WALL..LEAF).contains(&cell) || dark != 255 && cell == 0 {
                    drops.push(Drop { at: i as u32, column: (x % LOOP as i32) as u16, row: (y % LOOP as i32) as u16, dark: (dark as f64 + dither(x, y) * 8.) as u8, thin });
                }
            }
        }
        pool.retain(|p| stage.back[p.at as usize] == 0);
        for p in &mut pool {
            // The water is white where it touches a stone, and dark in its shade.
            let above = |rows: usize| (p.at as usize).checked_sub(rows * w as usize).is_some_and(|i| (MOSS..LEAF).contains(&stage.back[i]) || (STONE..BARK).contains(&stage.back[i]));
            if above(1) && noise(p.x as f64 / 4., p.y as f64) > 0.3 {
                p.dark = 34;
            } else if above(2) || above(4) {
                p.dark = (p.dark + 26).min(127);
            }
        }

        // Long streaks, light and dark, in columns one or two wide.
        let round_about = |f: &dyn Fn(f64) -> f64, y: f64| {
            let end = LOOP as f64;
            mix(f(y), f(y - end), smooth(end * 0.8, end, y))
        };
        let grid = |f: &dyn Fn(f64, f64) -> f64| -> Vec<u8> { (0..LOOP * LOOP).map(|i| (f((i / LOOP) as f64, (i % LOOP) as f64) * 255.).clamp(0., 255.) as u8).collect() };
        let falling = grid(&|x, y| round_about(&|y| noise(x / 1.5, y / 17. + hash(x, 5.) * 9.) * 0.6 + noise(x + 0.5, y / 6. + 70.) * 0.4, y));
        let glints = grid(&|y, x| round_about(&|x| noise(x / 9., y * 1.3) * 0.7 + noise(x / 3.5, y + 60.) * 0.3, x));
        let fog = grid(&|y, x| round_about(&|y| round_about(&|x| fractal(x / 34., y / 17. + 5.), x), y));

        // Mist about the foot of the fall, and a little at each leap.
        let mut misty = vec![];
        for y in 0..round(floor * 0.9) {
            for x in 0..w {
                let (o, d) = (off(x as f64), y as f64 / floor);
                let puff = |cx: f64, cy: f64, rx: f64, up: f64, down: f64| {
                    let dy = d - cy;
                    (1. - ((o - cx) / rx).hypot(dy / if dy < 0. { up } else { down })).max(0.)
                };
                let v = puff(0., 0.75, 0.32, 0.21, 0.07) * 1.9 + puff(0., 0.545, 0.13, 0.06, 0.03) * 0.7 + puff(0., 0.37, 0.09, 0.05, 0.025) * 0.6;
                if v > 0.03 && stage.back[(y * w + x) as usize] < NEAR {
                    misty.push(((y * w + x) as u32, (v.min(1.) * 255.) as u8, (x % LOOP as i32) as u16, (y % LOOP as i32) as u16));
                }
            }
        }
        // The rainbow stands in it, to the right.
        let mut bow = vec![];
                let (cx, cy, r, band) = (mid(0.04), floor * 0.86, size * 0.3, size * 0.036);
        for y in 0..round(floor * 0.82) {
            for x in 0..w {
                let k = ((x as f64 - cx).hypot(y as f64 - cy) - r) / band;
                let i = (y * w + x) as usize;
                if !(0. ..1.).contains(&k) || stage.back[i] >= NEAR || (x as f64) < cx {
                    continue;
                }
                const BOW: [Rgb; 6] = [[70., 30., 130.], [20., 70., 170.], [10., 140., 80.], [130., 150., 10.], [190., 100., 0.], [190., 30., 30.]];
                let a = ((x as f64 - cx) / r).clamp(0., 1.);
                let v = smooth(0.15, 0.5, a) * (1. - smooth(0.9, 1., a));
                let v = (v * 5. + dither(x, y)).floor() / 5.;
                if v > 0. {
                    bow.push((i as u32, BOW[(k * 6.) as usize].map(|c| c * v * 0.5)));
                }
            }
        }
        // Light that comes in low through the leaves, from the left.
        let mut rays = vec![];
        for y in 0..round(floor * 0.8) {
            for x in 0..w {
                let across = off(x as f64) - y as f64 / floor * 0.5;
                let end = 1. - smooth(0.3, 0.8, y as f64 / floor);
                let v: f64 = [(-0.34, 0.045), (-0.22, 0.03), (-0.12, 0.05)].iter().map(|(at, half)| (1. - ((across - at) / half).abs()).max(0.)).sum();
                let v = (v.powf(0.7) * end * 5. + dither(x, y)).floor() / 5.;
                if v > 0. && stage.back[(y * w + x) as usize] < NEAR {
                    rays.push(((y * w + x) as u32, v));
                }
            }
        }
        Falls { rays, perch, stage, clouds: streaks(), drops, falling, pool, glints, fog, misty, bow, shrooms, floor, unit }
    }
}

impl Scene for Falls {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        let Stage { canvas, back, lut, now, night, lamps, horizon, .. } = &mut self.stage;
        let (now, night, lamps, horizon) = (*now, *night, *lamps, *horizon);
        let (wide, floor, unit) = (canvas.width as f64, self.floor, self.unit);
        let (mid, k) = (|x: f64| wide * 0.5 + x * unit, floor / 294.);

        // Water keeps the light of the moon.
        const MOONLIT: [u32; 13] = [
            0xd0ecff, 0xa0cce8, 0x6c9cc4, 0x44709c, 0x2c5078, 0xb8e4f4, 0x70b4d0, 0x40849c, 0x286684, 0x1c4e6c, 0x143c58, 0x0e2c44, 0x0a2034,
        ];
        for (i, c) in MOONLIT.into_iter().enumerate() {
            let at = FALL as usize + i;
            lut[at] = pack(mix3(rgb(lut[at]), hex(c), night * 0.85));
        }

        // The pool has something of the sky in it, more when that is all the light there is.
        let sky = rgb(lut[SKY - 8]);
        let much = 0.1 + 0.26 * (smooth(16., 18., h) * (1. - night) + 1. - smooth(6.6, 9.5, h) - night).clamp(0., 1.);
        for i in 1..6 {
            let at = POOL as usize + i;
            lut[at] = pack(mix3(rgb(lut[at]), sky, much * (1.2 - i as f64 * 0.12)));
        }

        canvas.sun(back, horizon, 0.86, h, None);
        if night > 0. {
            // It comes up behind the hills at 20:00, goes over the fall, and is down again at 6:00.
            let part = ((h + 4.) % 24. / 10.).min(1.);
            let (x, y) = (round(mid(-0.13 + part * 0.26)), round(floor * (0.15 - (part * PI).sin().max(0.).powf(0.6) * 0.095)));
            let (r, reach, colour) = (round(8. * k), round(46. * k), pack([244., 240., 220.]));
            canvas.disc(back, Disc { x, y, r, colour, reach, halo: [120., 140., 190.], power: 0.5 * night, rings: None, crescent: false });
        }
        // On a card there is no room for clouds.
        if horizon > 56 {
            canvas.drift(&self.clouds, back, horizon, now, [lut[CLOUD as usize + 4], lut[CLOUD as usize + 1]]);
        }

        // The pool: rings go out from the fall, and glints come and go on it.
        let (out, sway) = ((now * 8. * k) as usize % 24, (now * 3.) as usize);
        let (moon, middle) = (258 - round(night * 120.), round(mid(0.)));
        for p in &self.pool {
            let ring = (p.far as usize + 24 - out) % 24;
            let glint = self.glints[(p.y as usize % LOOP) * LOOP + (p.x as usize + if p.y & 1 == 0 { sway } else { LOOP - sway % LOOP }) % LOOP];
            let mut v = p.dark as i32;
            // The moon lies on it in a broken line, wider towards us.
            if (p.x as i32 - middle).abs() < 14 + p.y as i32 / 3 && glint as i32 > moon + (p.x as i32 - middle).abs() {
                v -= 34;
            }
            if ring < 3 {
                v -= p.ring as i32;
            }
            if glint > 186 {
                v -= 20;
            } else if glint < 70 {
                v += 14;
            }
            canvas.pixels[p.at as usize] = lut[POOL as usize + (v >> 4).clamp(0, 7) as usize];
        }

        // The fall: every column's streaks go down by whole pixels, some a little faster.
        let fallen: [usize; 4] = std::array::from_fn(|i| (now * (38. + i as f64 * 4.) * k) as usize % LOOP);
        for d in &self.drops {
            let column = d.column as usize;
            let streak = self.falling[column * LOOP + (d.row as usize + LOOP - fallen[column * 7 / 3 & 3]) % LOOP] as i32;
            if streak > 226 - d.thin as i32 * 2 {
                continue;
            }
            let v = d.dark as i32 + (streak - 124) * 5 / 9;
            canvas.pixels[d.at as usize] = lut[FALL as usize + (v >> 4).clamp(0, 4) as usize];
        }

        // Mist drifts away from it, in steps.
        let (drift, rise) = ((now * 5. * k) as usize, (now * 3. * k) as usize);
        let mist = rgb(lut[FALL as usize + 1]);
        for (at, much, x, y) in &self.misty {
            let v = self.fog[((*y as usize + rise) % LOOP) * LOOP + (*x as usize + drift) % LOOP] as f64 / 255.;
            let (px, py) = (*at as i32 % canvas.width, *at as i32 / canvas.width);
            let v = ((*much as f64 / 255. * (v * 1.9 - 0.2)).min(0.85) * 7. + dither(px, py)).floor() / 7.;
            if v > 0. {
                let at = *at as usize;
                canvas.pixels[at] = pack(mix3(rgb(canvas.pixels[at]), mist, v));
            }
        }
        let sun = smooth(9., 10.5, h) * (1. - smooth(15., 16.5, h)) * (0.85 + 0.15 * (now * 0.2).sin());
        if sun > 0. {
            for (at, c) in &self.bow {
                canvas.add(*at as usize, c.map(|c| c * sun));
            }
        }

        // Drops spring up where it lands.
        for i in 0..40 {
            let n = i as f64;
            let life = now * (0.7 + hash(n, 41.) * 0.5) + hash(n, 42.);
            let (turn, t) = (life.floor() % 4096., life.fract());
            let x = (hash(n, turn + 43.) - 0.5) * 2.;
            let high = (4. + hash(n, turn + 44.) * 9.) * k;
            let (x, y) = (mid(-0.012 + x * 0.105 + x * t * 0.025), floor * 0.757 - (t * PI).sin() * high);
            canvas.put(x, y, lut[(FALL + (i % 2) as u8) as usize]);
        }
        // Low light in the leaves, morning and evening.
        let low = smooth(6.4, 7.2, h) * (1. - smooth(8.4, 10., h)) + smooth(16., 17.6, h) * (1. - smooth(18.6, 19.8, h));
        if low > 0. {
            for (at, v) in &self.rays {
                canvas.add(*at as usize, [74., 50., 18.].map(|c| c * v * low));
            }
        }

        // The toucan looks one way and then the other.
        let looks = (now % 23. > 15.) as usize;
        sprite(TOUCAN[looks], self.perch.0, self.perch.1 + 5. * k, k * 1.15, |x, y, cell| canvas.put(x, y, lut[cell as usize]));

        // Mushrooms.
        for (i, (x, y)) in self.shrooms.iter().enumerate() {
            sprite(SHROOMS, *x, *y, k, |x, y, cell| canvas.put(x, y, lut[cell as usize]));
            canvas.glow(*x, *y - 4. * k, round(17. * k), [20., 150., 120.], lamps * (0.55 + 0.12 * (now * 0.8 + i as f64).sin()));
        }

        // Two macaws go by.
        let t = now % 46.;
        // Only those that set out before dark.
        if crate::art::night(h - t / 3600.) < 0.5 {
            for n in 0..2 {
                let n = n as f64;
                let x = -30. + (t - n * 1.1) * 26. * k;
                let y = floor * (0.42 + n * 0.05) - t * 2. * k + (now * 0.9 + n * 2.).sin() * 4.;
                let size = k * 1.3;
                sprite(MACAW[[0, 1, 2, 1][(now * 6. + n * 2.) as usize & 3]], x, y, size, |x, y, cell| canvas.put(x, y, lut[cell as usize]));
            }
        }

        if night > 0.1 {
            for i in 0..30 {
                let i = i as f64;
                let on = (now * 1.1 + hash(i, 70.) * 9.).sin().max(0.);
                let (x, y) = (hash(i, 71.) * wide + (now * 0.5 + i).sin() * 8., floor * (0.45 + hash(i, 72.) * 0.5) + (now * 0.7 + i * 2.).sin() * 5.);
                canvas.glow(x, y, 3, [220., 230., 110.], on * night);
            }
        }
    }
}

fn rgb(pixel: u32) -> Rgb {
    let c = pixel.to_le_bytes();
    [c[0] as f64, c[1] as f64, c[2] as f64]
}
