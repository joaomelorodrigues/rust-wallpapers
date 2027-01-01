//! Tokyo Tower over the city in blossom time, with Mount Fuji far behind and a canal in front.

use crate::art::*;
use crate::stage::*;

const NIGHT: Key = Key {
    hour: 0., sky: [0x0a0a26, 0x14123a, 0x241a52, 0x3c2466, 0x64306e], far: 0x46306c, near: 0x0c0a1c,
    cloud: [0x1c1640, 0x4a2c68], light: [0.24, 0.23, 0.42],
};
const NOON: Key = Key {
    hour: 9.5, sky: [0x3c88d0, 0x5ca4e0, 0x84c0ec, 0xaed8f4, 0xdceefa], far: 0xb4cce0, near: 0x2c3c50,
    cloud: [0xb8d0e8, 0xffffff], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5., ..NIGHT },
    Key { hour: 7., sky: [0x6c8ccc, 0x9c9cd0, 0xd4a8c8, 0xf8bcb4, 0xffdcb0], far: 0xd4a8b8, near: 0x383450, cloud: [0xc08cb0, 0xffe0c8], light: [0.94, 0.8, 0.8] },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key { hour: 18.1, sky: [0x5c78b8, 0x9c8cb4, 0xe0a090, 0xfcb068, 0xffd884], far: 0xdc9c80, near: 0x3c2c40, cloud: [0xb87078, 0xffd49c], light: [1.04, 0.78, 0.6] },
    Key { hour: 19.7, sky: [0x201c58, 0x40307c, 0x74408c, 0xb85888, 0xf48878], far: 0x8c5084, near: 0x1a142c, cloud: [0x4c2c68, 0xd86888], light: [0.5, 0.4, 0.58] },
    Key { hour: 21.6, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];

const PAINTS: [Paint; 64] = [
    // Mount Fuji: snow in the light, in the shade, and the bare rock under it, twice.
    Paint::Lit(0xffffff, 0.25), Paint::Lit(0xc4d4ec, 0.4), Paint::Lit(0x6c8cb8, 0.62), Paint::Lit(0x5878a8, 0.6),
    // Skyscrapers far off, from pale to less so, a lit and a dark side each.
    Paint::Depth(0.86), Paint::Depth(0.78), Paint::Depth(0.7), Paint::Depth(0.61), Paint::Depth(0.52), Paint::Depth(0.43),
    // Seven walls, each with its shade: white, sand, grey, brown tile, blue grey, brick and cream.
    Paint::Lit(0xf0ece4, 0.05), Paint::Lit(0xb8b4bc, 0.05), Paint::Lit(0xdcc8a8, 0.05), Paint::Lit(0xa89080, 0.05),
    Paint::Lit(0xb0b8c4, 0.05), Paint::Lit(0x7c8498, 0.05), Paint::Lit(0x9c7460, 0.05), Paint::Lit(0x6c4c4c, 0.05),
    Paint::Lit(0x7c98b4, 0.05), Paint::Lit(0x546c8c, 0.05), Paint::Lit(0xc07860, 0.05), Paint::Lit(0x885050, 0.05),
    Paint::Lit(0xe8dcc0, 0.05), Paint::Lit(0xb0a094, 0.05),
    // Panes, pipes and frames, and what stands on roofs.
    Paint::Lit(0x4c6480, 0.05), Paint::Lit(0x3c4454, 0.05), Paint::Lit(0xccd4d8, 0.05), Paint::Lit(0x909ca8, 0.05),
    // The orange of the tower, from light to dark. By night it is lit from inside.
    Paint::Lamp(0xff6c38, 0xffc050), Paint::Lamp(0xec4c20, 0xff9028), Paint::Lamp(0xb83418, 0xe85c14), Paint::Lamp(0x7c2820, 0x98300c),
    // Its white, and the panes of the decks.
    Paint::Lamp(0xffffff, 0xfff8d0), Paint::Lamp(0xe4e4e8, 0xffdc88), Paint::Lamp(0xa4a8b8, 0xe89840), Paint::Lamp(0x445468, 0x8c5448),
    // Signs: pink, cyan, violet, amber, white, and the board they are on.
    Paint::Lamp(0xd85c88, 0xff4c9c), Paint::Lamp(0x4ca4b8, 0x44f0ff), Paint::Lamp(0x7c68b4, 0xa468ff), Paint::Lamp(0xe0a850, 0xffa838),
    Paint::Lamp(0xe8e8e8, 0xfff0ff), Paint::Lamp(0x38405c, 0x201440),
    // Blossom far and near, from light to dark.
    Paint::Lamp(0xffe8f0, 0xe8a0d0), Paint::Lamp(0xfcc8dc, 0xb46cac), Paint::Lamp(0xe89cbc, 0x784484), Paint::Lamp(0xb06c94, 0x442c5c),
    // Bark.
    Paint::Lit(0x6c4c4c, 0.), Paint::Lit(0x40303c, 0.),
    // Leaves.
    Paint::Lit(0x7ca858, 0.05), Paint::Lit(0x4c7c4c, 0.05), Paint::Lit(0x2c5444, 0.05),
    // Concrete and stone of the line and the banks.
    Paint::Lit(0xd0ccc8, 0.02), Paint::Lit(0xa09ca4, 0.02), Paint::Lit(0x6c6c7c, 0.02), Paint::Lit(0x444458, 0.02),
    // The shrine: vermilion, its shade, the roof, its shade, and what is lit in it.
    Paint::Lamp(0xe84c30, 0xd84430), Paint::Lamp(0xa83028, 0x842830), Paint::Lit(0x84a4a8, 0.), Paint::Lit(0x4c6878, 0.), Paint::Lamp(0xf8ecd0, 0xffd880),
    // The train: steel, the band along it, its panes, and what is under it.
    Paint::Lamp(0xe4e8ec, 0x8c8cb0), Paint::Lamp(0x54b45c, 0x3c9460), Paint::Lamp(0x384858, 0xffecb0), Paint::Lamp(0x505868, 0x28263c),
];
const FUJI: u8 = PAINT;
const FAR: u8 = PAINT + 4;
const WALL: u8 = PAINT + 10;
const PANE: u8 = PAINT + 24;
const FRAME: u8 = PAINT + 25;
const TANK: u8 = PAINT + 26;
const RED: u8 = PAINT + 28;
const PALE: u8 = PAINT + 32;
const DECK: u8 = PAINT + 35;
const NEON: u8 = PAINT + 36;
const BOARD: u8 = PAINT + 41;
const BLOOM: u8 = PAINT + 42;
const BARK: u8 = PAINT + 46;
const LEAF: u8 = PAINT + 48;
const STONE: u8 = PAINT + 51;
const SHRINE: u8 = PAINT + 55;
const TRAIN: u8 = PAINT + 60;

const GLOWS: [Rgb; 5] = [[255., 60., 150.], [50., 220., 255.], [150., 80., 255.], [230., 110., 30.], [230., 210., 255.]];
const LIGHTS: [u32; 6] = [0xffd890, 0xffc070, 0xfff0c8, 0xd8ecff, 0xffb060, 0xa8dcff];

/// Half as wide as the tower is, by the height above its feet, in metres. Its feet are 88 m apart; the rest is
/// measured from photographs, between the decks at 125 and 224 m and the tip at 333 m.
const HALF: [(f64, f64); 11] =
    [(0., 44.), (20., 33.), (48., 23.), (75., 18.), (103., 15.), (128., 11.8), (157., 9.2), (186., 7.4), (215., 6.2), (238., 5.8), (334., 5.8)];
/// Where its white begins and ends; the rest is orange.
const WHITES: [(f64, f64); 4] = [(115., 128.), (157., 186.), (215., 245.), (274., 302.)];
/// The floors between its braces.
const FLOORS: [f64; 19] = [27., 38., 53., 66., 79., 91., 103., 115., 128., 138., 147.5, 157., 166.5, 176., 186., 195.5, 205., 215., 224.];

struct Window {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    who: f64,
    light: u32,
    cell: u8,
}

struct Sign {
    x: i32,
    y: i32,
    reach: i32,
    colour: Rgb,
}

pub struct Tokyo {
    stage: Stage,
    clouds: Bank,
    windows: Vec<Window>,
    signs: Vec<Sign>,
    /// The light of the tower on the air: where, and how much of it in steps.
    halo: Vec<(u32, u8)>,
    /// The tower: its middle, its foot, and pixels in a metre.
    tower: (f64, f64, f64),
    /// Row the train runs on.
    rail: i32,
    /// First row of water.
    water: i32,
    /// How far the old tree reaches from the left.
    tree: i32,
    k: f64,
}

fn half(high: f64) -> f64 {
    HALF.windows(2).find(|p| high <= p[1].0).map_or(5.8, |p| mix(p[0].1, p[1].1, (high - p[0].0) / (p[1].0 - p[0].0)))
}

fn line(stage: &mut Stage, (x0, y0): (f64, f64), (x1, y1): (f64, f64), cell: impl Fn(i32) -> u8) {
    let n = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.);
    for i in steps(0., n) {
        let y = round(mix(y0, y1, i / n));
        stage.set(round(mix(x0, x1, i / n)), y, cell(y));
    }
}

/// One tone of `cells` for `v`, 0 the lightest, 1 the darkest.
fn shade(v: f64, cells: u8, x: i32, y: i32) -> u8 {
    (v * cells as f64 + dither(x, y) - 0.5).floor().clamp(0., cells as f64 - 1.) as u8
}

/// A ball of leaves or blossom, lit from above on the left, ragged at its rim.
fn ball(stage: &mut Stage, x: f64, y: f64, r: f64, cell: u8, tones: u8) {
    for j in -round(r * 0.85)..=round(r * 0.8) {
        for i in -round(r * 1.2)..=round(r * 1.2) {
            let (px, py) = (round(x) + i, round(y) + j);
            let (u, v) = (i as f64 / r / 1.15, j as f64 / r / 0.8);
            let lump = noise(px as f64 / 2.6, py as f64 / 2.2);
            if u.hypot(v) < 0.72 + lump * 0.4 {
                stage.set(px, py, cell + shade(0.42 + v * 0.36 + u * 0.16 + (lump - 0.5) * 0.9, tones, px, py));
            }
        }
    }
}

/// A branch, wide at `a` and thin at `b`.
fn branch(stage: &mut Stage, a: (f64, f64), b: (f64, f64), wide: (f64, f64)) {
    let n = (b.0 - a.0).hypot(b.1 - a.1).ceil().max(1.);
    for i in steps(0., n) {
        let (x, y, r) = (mix(a.0, b.0, i / n), mix(a.1, b.1, i / n), mix(wide.0, wide.1, i / n));
        let across = round(r).max(1);
        for d in 0..across {
            stage.set(round(x - r / 2.) + d, round(y), BARK + (d * 2 >= across) as u8);
            stage.set(round(x - r / 2.) + d, round(y) + 1, BARK + 1);
        }
    }
}

/// The tower, `s` pixels a metre, its feet at `foot`.
fn tower(stage: &mut Stage, cx: f64, foot: f64, s: f64) {
    let at = |side: f64, half: f64, high: f64| (cx + side * half * s, foot - high * s);
    let paint = |tone: u8| {
        move |y: i32| {
            let high = (foot - y as f64) / s;
            if WHITES.iter().any(|w| high >= w.0 && high < w.1) { PALE + tone.min(2) } else { RED + tone }
        }
    };
    // The shaft with the lifts, seen through the braces, and the far side of them.
    for y in round(foot - 238. * s)..=round(foot) {
        let high = (foot - y as f64) / s;
        let white = (157. ..186.).contains(&high) || (215. ..238.).contains(&high);
        let r = if high < 115. { 5. } else { half(high) * if white { 0.24 } else { 0.42 } };
        for x in round(cx - r * s)..=round(cx + r * s) {
            stage.set(x, y, paint(if (x - round(cx)) % 3 == 0 || x as f64 > cx + r * s * 0.4 { 3 } else { 2 })(y));
        }
        let dark = high > 103. && high < 116.;
        let wide = half(high) * s;
        for x in round(cx - wide)..=round(cx + wide) {
            if dark || (high > 128. && (x + y * 2) % 4 == 0) {
                stage.set(x, y, paint(if dark && dither(x, y) > 0.4 { 2 } else { 3 })(y));
            }
        }
    }
    // Braces: crosses between the floors, two or four of them side by side where it is wide.
    for pair in FLOORS.windows(2) {
        let (low, high) = (pair[0], pair[1]);
        let (a, b) = (half(low), half(high));
        let parts = if a * s > 11. { 4 } else if a * s > 5. { 2 } else { 1 };
        for i in 0..parts {
            let (l, r) = (i as f64 / parts as f64 * 2. - 1., (i + 1) as f64 / parts as f64 * 2. - 1.);
            line(stage, at(l, a, low), at(r, b, high), paint(2));
            line(stage, at(r, a, low), at(l, b, high), paint(1));
        }
        line(stage, at(-1., a, low), at(1., a, low), paint(1));
    }
    // Its feet, with the arches between them.
    let inner = |high: f64| 30. * (1. - (high / 27.).powi(2)).max(0.).sqrt();
    for y in round(foot - 27. * s)..=round(foot) {
        let high = (foot - y as f64) / s;
        let (i, o) = (inner(high) * s, half(high) * s);
        for x in round(i)..=round(o) {
            let edge = x == round(i) || x == round(o);
            let brace = (x + y).rem_euclid(5) == 0 || (x - y).rem_euclid(5) == 0;
            if edge || brace {
                for side in [-1., 1.] {
                    stage.set(round(cx + side * x as f64), y, RED + if edge { 1 } else { 2 });
                }
            }
        }
    }
    // Its four edges, thicker towards the ground, the left ones in the light.
    for y in round(foot - 215. * s)..=round(foot) {
        let high = (foot - y as f64) / s;
        let thick = if high < 100. && s > 0.5 { 2 } else { 1 };
        for d in 0..thick {
            stage.set(round(cx - half(high) * s) + d, y, paint(0)(y));
            stage.set(round(cx + half(high) * s) - d, y, paint(1)(y));
        }
    }
    // What is round it or a box: from, to, half as wide, and whether it is a deck with panes.
    let mut drum = |from: f64, to: f64, wide: (f64, f64), cell: u8, panes: bool| {
        let (top, end) = (round(foot - to * s), round(foot - from * s).max(round(foot - to * s) + 1));
        for y in top..end {
            let v = (y - top) as f64 / (end - top) as f64;
            let r = round(mix(wide.0, wide.1, v) * s).max(1);
            for i in -r..=r {
                let tone = if i < -r / 2 { 0 } else if i > r / 2 { 2 } else { 1 };
                let row = y - top;
                let pane = panes && (row % 3 == 1 || end - top < 5 && row == 1) && i.abs() < r && (r < 9 || i.rem_euclid(3) != 0);
                stage.set(round(cx) + i, y, if pane { DECK } else { cell + if row == 0 { 0 } else { tone } });
            }
        }
    };
    drum(115., 129., (18.5, 17.), PALE, true);
    drum(129., 135., (7., 7.), PALE, false);
    drum(221., 227., (8., 6.8), PALE, true);
    drum(238., 245., (7., 7.), PALE, false);
    drum(245., 252., (6.6, 6.8), RED, false);
    // The aerial, in five pieces.
    for (from, to, wide, cell) in [(252., 274., 2.3, RED), (274., 302., 2.2, PALE), (302., 312., 1.9, RED), (312., 333., 0., RED)] {
        for y in round(foot - to * s)..round(foot - from * s) {
            let r = if wide == 0. { 0 } else { round(wide * s).max(if s > 0.5 { 1 } else { 0 }) };
            for i in -r..=r {
                stage.set(round(cx) + i, y, cell + if i < 0 { 0 } else if r > 0 && i == 0 && y & 1 == 0 { 2 } else { 1 });
            }
        }
    }
    // Round aerials that stick out at its sides.
    if s > 0.5 {
        for (high, side) in [(140., -1.), (147., 1.), (166., 1.), (176., -1.), (196., 1.), (233., -1.), (230., 1.)] {
            let (x, y) = at(side, half(high) + 1.5, high);
            stage.rect(round(x), round(y), 2, 2, PALE + 1);
        }
    }
}

/// What a roof carries: a house for the stairs, a tank on legs, boxes, and a mast.
fn roof(stage: &mut Stage, x: i32, top: i32, across: i32, k: f64, seed: f64) {
    let u = |v: f64| round(v * k).max(1);
    let at = |v: f64| x + round(v * across as f64);
    stage.rect(at(0.12), top - u(4.), u(8.), u(4.), TANK + 1);
    if hash(seed, 1.) > 0.35 {
        let (tx, wide, tall) = (at(0.5), u(8.), u(7.));
        for leg in [0, wide / 2, wide - 1] {
            stage.rect(tx + leg, top - u(3.), 1, u(3.), FRAME);
        }
        stage.rect(tx, top - u(3.) - tall, wide, tall, TANK);
        stage.rect(tx + wide * 2 / 3, top - u(3.) - tall, wide - wide * 2 / 3, tall, TANK + 1);
        stage.rect(tx + 1, top - u(3.) - tall - 1, (wide - 2).max(1), 1, TANK + 1);
    } else {
        for i in 0..3 {
            stage.rect(at(0.42) + i * u(5.), top - u(3.), u(4.) - 1, u(3.), TANK + (i & 1) as u8);
        }
    }
    if hash(seed, 2.) > 0.5 {
        stage.rect(at(0.2), top - u(15.), 1, u(12.), FRAME);
        stage.rect(at(0.2) - 1, top - u(13.), 3, 1, FRAME);
    }
}

/// A shape on a board: stripes, a ring, steps, waves, or a drop. No letters.
fn sign(stage: &mut Stage, x: i32, y: i32, w: i32, h: i32, kind: i32, colours: (u8, u8)) {
    stage.rect(x, y, w, h, BOARD);
    let r = w.min(h) as f64 / 2. - 1.2;
    let upright = h > w;
    for j in 1..h - 1 {
        for i in 1..w - 1 {
            let (dx, dy) = (i as f64 - (w - 1) as f64 / 2., j as f64 - (h - 1) as f64 / 2.);
            let dy = if upright && kind == 1 { (j % w) as f64 - (w - 1) as f64 / 2. } else { dy };
            let on = match kind {
                0 => (j % 4 < 2).then_some(colours.0),
                // On a tall board, one ring under the other.
                1 if upright && j >= h / w * w => None,
                1 => if dx.hypot(dy) <= r * 0.4 { Some(colours.1) } else { ((dx.hypot(dy) - r * 0.9).abs() < 0.8).then_some(colours.0) },
                2 => ((i + j) % 6 < 3).then_some(if j * 2 < h { colours.0 } else { colours.1 }),
                3 if upright => ((dx - (j as f64 * 0.8).sin() * w as f64 * 0.2).abs() < 1.1).then_some(colours.0),
                3 => ((dy - (i as f64 * 0.8).sin() * h as f64 * 0.2).abs() < 1.1).then_some(colours.0),
                _ => Some(if dx.abs() < r * 0.45 { colours.1 } else { colours.0 }),
            };
            if let Some(c) = on {
                stage.set(x + i, y + j, NEON + c);
            }
        }
    }
}

/// A gate and a small hall under a roof whose ends turn up, `k` times 26 rows tall.
fn shrine(stage: &mut Stage, x: i32, foot: i32, k: f64) {
    let u = |v: f64| round(v * k).max(1);
    // The hall.
    let (hx, wide) = (x + u(17.), u(17.));
    stage.rect(hx - wide, foot - u(3.), wide * 2 + 1, u(3.), STONE + 1);
    stage.rect(hx - u(13.), foot - u(14.), u(13.) * 2 + 1, u(11.), SHRINE + 4);
    for i in [-13., -6.5, 6.5, 13.] {
        stage.rect(hx + round(i * k), foot - u(14.), u(1.5), u(11.), SHRINE);
    }
    stage.rect(hx - u(13.), foot - u(14.), u(13.) * 2 + 1, u(1.6), SHRINE + 1);
    stage.rect(hx - u(4.), foot - u(10.), u(4.) * 2 + 1, u(7.), SHRINE + 1);
    let tall = u(10.);
    for j in 0..tall {
        let v = j as f64 / tall as f64;
        let r = round((5. + 14. * v.powf(1.7)) * k);
        stage.rect(hx - r, foot - u(14.) - tall + j, r * 2 + 1, 1, SHRINE + if j * 3 < tall * 2 { 2 } else { 3 });
    }
    for side in [-1, 1] {
        stage.rect(hx + side * u(20.) - (side < 0) as i32, foot - u(15.), 2, 1, SHRINE + 3);
    }
    stage.rect(hx - u(6.), foot - u(25.), u(6.) * 2 + 1, u(1.4), SHRINE + 3);
    // The gate.
    let (gx, r) = (x - u(13.), u(9.));
    for side in [-1, 1] {
        stage.rect(gx + side * r - (side < 0) as i32 * (u(2.) - 1), foot - u(20.), u(2.), u(20.), if side < 0 { SHRINE } else { SHRINE + 1 });
    }
    stage.rect(gx - r - u(2.), foot - u(16.), (r + u(2.)) * 2 + 1, u(1.6), SHRINE);
    stage.rect(gx - r - u(3.), foot - u(22.), (r + u(3.)) * 2 + 1, u(2.), SHRINE);
    stage.rect(gx - r - u(4.), foot - u(23.), (r + u(4.)) * 2 + 1, 1, SHRINE + 3);
    stage.rect(gx, foot - u(20.), 1, u(4.), SHRINE + 1);
}

impl Tokyo {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        let (cx, k) = ((w / 2) as f64, floor / 294.);
        let u = |v: f64| round(v * k).max(1);
        let ground = round(floor * 0.76);
        let mut stage = Stage::new(w, h, ground, &KEYS, &PAINTS);
        let (mut windows, mut signs) = (vec![], vec![]);
        let (rail, water) = (round(floor * 0.762), round(floor * 0.862));

        // Mount Fuji: a flat top, sides that run out, and snow that comes down them in tongues.
        let (fx, top) = (cx - (floor * 0.37).min(wide * 0.29), floor * 0.42);
        for x in 0..w {
            let d = (x as f64 - fx) / floor;
            let off = (d.abs() - 0.03).max(0.);
            let crater = if off == 0. { hash((x / 2) as f64, 5.) * 0.006 } else { 0. };
            let ridge = top + floor * (0.36 * off / (off + 0.36) + crater);
            // Tongues of snow, long and short, one beside the other.
            let snow = 0.12 + (noise(d * 45. + 60., 3.) - 0.5) * 0.07 + (noise(d * 130. + 60., 8.) - 0.5) * 0.06;
            for y in round(ridge)..ground {
                let v = (y as f64 - top) / floor;
                // Ribs run from the top down, and the right side lies away from the light.
                let rib = noise(d / (0.05 + v) * 3.4 + 40., v * 9.) - 0.5;
                let dark = clamp(d * 5. + 0.42 + rib * 1.5) > dither(x, y) * 0.5 + 0.25;
                stage.set(x, y, FUJI + if v < snow { dark as u8 } else { 2 + dark as u8 });
            }
        }

        // Three rows of skyscrapers, each nearer and less pale. They leave the tower free.
        let mut n = 0.;
        for row in 0..3u8 {
            let near = row as f64;
            let mut x = -8;
            while x < w {
                n += 1.;
                let across = u(13. + hash(n, 11.) * 15. + near * 3.);
                let off = ((x + across / 2) as f64 - cx).abs() / floor;
                let rise = smooth(0.05, 0.5, off) * 0.12 + hash(n, 12.) * 0.13;
                let hides = ((x + across / 2) as f64 - fx).abs() < floor * 0.2;
                let tall = floor * (0.1 + if hides { rise * 0.4 } else { rise } - near * 0.012);
                let (y, cell) = (ground - round(tall), FAR + row * 2);
                stage.rect(x, y, across, ground - y, cell);
                let side = across / 3;
                stage.rect(x + across - side, y, side, ground - y, cell + 1);
                match (hash(n, 13.) * 5.) as i32 {
                    0 => stage.rect(x + u(3.), y - u(4.), across - u(6.), u(4.), cell),
                    1 => {
                        stage.rect(x, y - u(9.), across / 3, u(9.), cell);
                        stage.rect(x + across - side, y - u(9.), side, u(9.), cell + 1);
                    }
                    2 => stage.rect(x + across / 2, y - u(12.), 1, u(12.), cell + 1),
                    _ => {}
                }
                for wy in (y + 3..ground).step_by(u(4.).max(3) as usize).filter(|_| k > 0.6) {
                    for wx in (x + 2..x + across - side - 1).step_by(3) {
                        stage.set(wx, wy + 1, cell + 1);
                    }
                }
                for wy in (y + 3..ground).step_by(u(4.).max(3) as usize) {
                    for wx in (x + 2..x + across - 2).step_by(u(3.).max(2) as usize) {
                        let who = hash(wx as f64 * 3.1 + near, wy as f64 * 1.7) * 1.3;
                        let light = LIGHTS[(hash(wx as f64, wy as f64 + 9.) * 6.) as usize];
                        let side = (wx >= x + across - side) as u8;
                        windows.push(Window { x: wx, y: wy, w: 1, h: 1, who, light, cell: cell + side });
                    }
                }
                x += across + round(hash(n, 14.) * 5. * k);
            }
        }

        // The park at the foot of the tower.
        for i in 0..26 {
            let v = i as f64;
            let x = cx + (v / 12.5 - 1.) * floor * 0.3;
            let (cell, tones) = if hash(v, 21.) > 0.66 { (BLOOM, 4) } else { (LEAF, 3) };
            ball(&mut stage, x, ground as f64 - (3. + hash(v, 22.) * 5.) * k, (6. + hash(v, 23.) * 5.) * k, cell, tones);
        }
        let s = floor * 0.725 / 333.;
        let foot = floor * 0.752;
        tower(&mut stage, cx, foot, s);

        // Blocks on both sides, close by, lower towards the tower: they go from the middle outwards.
        let mut wall = 0;
        for side in [-1, 1] {
            let mut from = floor * if wide < floor { 0.17 } else { 0.2 };
            while from < wide * 0.5 + 10. {
                n += 1.;
                let across = u(24. + hash(n, 31.) * 20.);
                let x = round(cx) + if side < 0 { -round(from) - across } else { round(from) };
                let storey = u(7.).max(4);
                let storeys = 4 + (hash(n, 32.) * 5. + smooth(0.15, 0.6, from / floor) * 4.) as i32;
                // Low ones where the mountain is to be seen.
                let clear = side < 0 && (from + across as f64 / 2. - (cx - fx)).abs() < floor * 0.12;
                let storeys = if clear { storeys.min(5) } else { storeys };
                let y = rail - storeys * storey - u(3.);
                wall = (wall + 1 + (hash(n, 33.) * 5.) as u8) % 7;
                let wall = WALL + wall * 2;
                let dark = (across / 5).max(2);
                roof(&mut stage, x, y, across, k, n);
                stage.rect(x, y, across, water - y, wall);
                stage.rect(x + across - dark, y, dark, water - y, wall + 1);
                stage.rect(x, y, across, 1, TANK);
                let kind = (hash(n, 34.) * 4.) as i32;
                for row in 0..(water - y) / storey {
                    let wy = y + u(3.) + row * storey;
                    // Balconies run along whole storeys.
                    if kind == 1 {
                        stage.rect(x, wy + storey - 2, across - dark, 1, wall + 1);
                    }
                    let (pane, step) = match kind { 0 => (3., 5.), 1 => (4., 6.), 2 => (6., 7.), _ => (2., 4.) };
                    let (pane, step) = (u(pane), u(step).max(u(pane) + 1));
                    for wx in (x + 2..=x + across - dark - pane - 1).step_by(step as usize) {
                        let tall = (storey - 3).max(1);
                        stage.rect(wx, wy, pane, tall, PANE);
                        let light = LIGHTS[(hash(wx as f64, n + row as f64) * 6.) as usize];
                        windows.push(Window { x: wx, y: wy, w: pane, h: tall, who: hash(wx as f64 * 1.3, row as f64 + n), light, cell: PANE });
                    }
                }
                // Signs: tall ones down a corner, broad ones on the roof. No two in a row have one colour.
                let which = hash(n, 35.);
                let mut put = |x: i32, y: i32, w: i32, h: i32, part: f64| {
                    let one = (n + part) as i32 % 4;
                    let two = (one + 1 + (hash(n + part, 37.) * 3.) as i32) % 5;
                    sign(&mut stage, x, y, w, h, (hash(n * 3. + part, 38.) * 5.) as i32, (one as u8, two as u8));
                    signs.push(Sign { x: x + w / 2, y: y + h / 2, reach: w.max(h) * 3 / 4 + u(7.), colour: GLOWS[one as usize] });
                };
                let tall = u(34.).min(storeys * storey - 2);
                if which < 0.7 {
                    let sw = u(9.).max(5);
                    put(if side < 0 { x + across - sw + 1 } else { x - 1 }, y + u(4.), sw, tall, 0.);
                }
                if which > 0.45 && !clear {
                    let (sw, sh) = (u(24.).max(9), u(14.).max(7));
                    put(x + (across - sw) / 2, y - u(3.) - sh, sw, sh, 1.);
                    for leg in [1, sw / 2, sw - 2] {
                        stage.rect(x + (across - sw) / 2 + leg, y - u(3.), 1, u(3.), FRAME);
                    }
                }
                from += across as f64 + round(hash(n, 39.) * 3.) as f64;
            }
        }

        // The line of the train on its pillars, and the dark street under it.
        let bank = water - u(5.);
        stage.rect(0, rail + u(5.), w, bank - rail, STONE + 3);
        for x in (round(cx).rem_euclid(u(34.))..w).step_by(u(34.) as usize) {
            stage.rect(x - u(3.), rail + u(5.), u(6.), bank - rail, STONE + 1);
            stage.rect(x + u(1.), rail + u(5.), u(2.), bank - rail, STONE + 2);
            stage.rect(x - u(6.), rail + u(5.), u(12.), u(2.), STONE + 2);
        }
        stage.rect(0, rail, w, u(6.), STONE + 1);
        stage.rect(0, rail, w, 1, STONE);
        stage.rect(0, rail + u(6.) - 1, w, 1, STONE + 2);

        // The bank, trees in blossom on it, and the shrine among them.
        let gate = cx + (floor * 0.4).min(wide * 0.5 - 48. * k);
        for i in 0..(wide / k / 21.) as i32 + 2 {
            let v = i as f64;
            let x = (v * 21. + hash(v, 41.) * 9.) * k;
            let r = (5.5 + hash(v, 42.) * 6.) * k;
            if (x - gate - 3. * k).abs() < 50. * k {
                continue;
            }
            branch(&mut stage, (x, bank as f64), (x + k, bank as f64 - r * 1.2), (2.4 * k, 1.));
            for (dx, dy, size) in [(-0.7, 1.1, 0.7), (0.8, 1.2, 0.75), (0., 1.6, 0.95)] {
                ball(&mut stage, x + dx * r, bank as f64 - dy * r, r * size, BLOOM, 4);
            }
        }
        for (dx, r) in [(-38., 8.), (-24., 11.), (2., 13.), (22., 15.), (42., 13.), (54., 8.)] {
            ball(&mut stage, gate + dx * k, bank as f64 - 13. * k, r * k, LEAF + 1, 2);
        }
        shrine(&mut stage, round(gate), bank, k * 1.25);
        stage.rect(0, bank, w, water - bank, STONE + 2);
        stage.rect(0, bank, w, 1, STONE);
        for x in (0..w).step_by(u(9.) as usize) {
            stage.rect(x, bank + 1, 1, water - bank, STONE + 3);
        }

        // A great old tree on this side, at the left: only what of it hangs into the picture.
        let t = k * (wide / floor / 1.3).clamp(0.62, 1.);
        let left = |x: f64, y: f64| (x * t, floor * 0.42 + y * t);
        branch(&mut stage, left(-14., 260.), left(8., 60.), (17. * t, 11. * t));
        branch(&mut stage, left(8., 62.), left(34., -14.), (9. * t, 3. * t));
        branch(&mut stage, left(8., 66.), left(66., 8.), (6. * t, 1.));
        branch(&mut stage, left(4., 40.), left(-10., -60.), (8. * t, 3. * t));
        for (x, y, r) in [
            (-6., -78., 22.), (22., -58., 20.), (4., -40., 20.), (44., -40., 15.), (30., -22., 17.), (60., -16., 13.),
            (2., -8., 17.), (52., 6., 13.), (78., 4., 10.), (22., 14., 13.), (-4., 28., 13.), (70., 20., 8.), (92., 12., 5.),
        ] {
            let (x, y) = left(x, y);
            ball(&mut stage, x, y, r * t, BLOOM, 4);
        }

        windows.retain(|v| {
            let seen = |x: i32, y: i32| x >= 0 && x < w && y >= 0 && stage.back[(y * w + x) as usize] == v.cell;
            (v.x..v.x + v.w).all(|x| (v.y..v.y + v.h).all(|y| seen(x, y)))
        });
        signs.retain(|v| v.x >= 0 && v.x < w && v.y >= 0 && (NEON..BLOOM).contains(&stage.back[(v.y * w + v.x) as usize]));
        let mut halo = vec![];
        for y in 0..ground {
            for x in 0..w {
                let high = (foot - y as f64) / s;
                let d = ((x as f64 - cx).abs() / s - half(high.clamp(0., 333.)) * 0.7).max(0.).hypot((high - 270.).max(0.)) / 95.;
                let v = ((1. - d).max(0.).powi(2) * 5. + dither(x, y)).floor() as u8;
                if v > 0 && stage.back[(y * w + x) as usize] < WALL {
                    halo.push(((y * w + x) as u32, v));
                }
            }
        }
        let clouds = Bank::new(w, round(floor * 0.5), (74., 12.), 12.6, |v| 0.4 - 0.14 * (v - 0.4).abs());
        Tokyo { stage, clouds, windows, signs, halo, tower: (cx, foot, s), rail, water, tree: round(100. * t), k }
    }

    /// A train of seven cars, now one way, now the other, with a rest between them.
    fn train(&mut self) {
        let (now, k, w) = (self.stage.now, self.k, self.stage.canvas.width as f64);
        let (car, tall) = (round(46. * k), round(12. * k).max(5));
        let long = (car * 7) as f64;
        let speed = 46. * k;
        let turn = (w + long) / speed + 9.;
        let way = (now % turn) * speed;
        let right = (now / turn) as i64 % 2 == 0;
        let head = round(if right { way - long } else { w - way });
        let (rail, lut) = (self.rail, &self.stage.lut);
        let canvas = &mut self.stage.canvas;
        for x in head.max(0)..(head + car * 7).min(canvas.width) {
            let at = (x - head) % car;
            // Not under the old tree, and not over anything else that stands nearer.
            for j in 0..tall {
                let y = rail - tall + j;
                let i = (y * canvas.width + x) as usize;
                if at == 0 || (BLOOM..LEAF).contains(&self.stage.back[i]) && x < self.tree || self.stage.back[i] >= SHRINE {
                    continue;
                }
                let v = j as f64 / tall as f64;
                let door = (at * 4 / car) as f64 * car as f64 / 4. + car as f64 / 8.;
                let gap = (at as f64 - door).abs();
                let pane = (0.25..0.58).contains(&v) && gap > k && at > 1 && at < car - 1;
                let cell = if j == 0 || j + 1 == tall { 3 } else if pane { 2 } else if (0.62..0.8).contains(&v) { 1 } else { 0 };
                canvas.pixels[i] = lut[(TRAIN + cell) as usize];
            }
        }
    }

    /// The canal mirrors what is above it, drawn out and broken by small waves.
    fn mirror(&mut self) {
        let Stage { canvas, back, lut, now, lamps, .. } = &mut self.stage;
        let (w, water) = (canvas.width as usize, self.water as usize);
        let sine: [f64; 64] = std::array::from_fn(|i| (i as f64 / 64. * std::f64::consts::TAU).sin());
        let bend: Vec<f64> = (0..w).map(|x| noise(x as f64 / 17., 77.) * 90. + x as f64 * 0.6).collect();
        let deep = hex(lut[FRAME as usize].swap_bytes() >> 8);
        let shine = hex(lut[SKY - 6].swap_bytes() >> 8);
        let keep = mix(0.62, 0.8, *lamps);
        let (above, below) = canvas.pixels.split_at_mut(water * w);
        for (d, row) in below.chunks_exact_mut(w).enumerate() {
            let far = d as f64;
            // Each row sways by itself.
            let phase = hash(far, 78.) * 64. + *now * (4. + hash(far, 79.) * 5.);
            let reach = 0.6 + far * 0.035;
            let from = water as f64 - 1. - far * 2.5;
            let still = &back[(water + d) * w..][..w];
            for (x, pixel) in row.iter_mut().enumerate() {
                // The old tree stands on this side.
                if still[x] >= WALL {
                    continue;
                }
                let wave = sine[((phase + bend[x]) as usize) & 63];
                let sx = (x as f64 + wave * reach).clamp(0., w as f64 - 1.) as usize;
                let sy = (from + wave * (0.8 + far * 0.03)).clamp(0., water as f64 - 1.) as usize;
                let old = above[sy * w + sx].to_le_bytes();
                let over = if wave > 0.93 { shine } else { deep };
                *pixel = pack(std::array::from_fn(|i| over[i] + (old[i] as f64 - over[i]) * keep));
            }
        }
    }
}

/// How many are up and at home, from 0 to 1.
fn awake(h: f64) -> f64 {
    0.24 + 0.4 * smooth(5.6, 7., h) * (1. - smooth(7.6, 9., h)) + 0.56 * smooth(17., 19.8, h) - 0.56 * smooth(22., 24., h)
}

impl Scene for Tokyo {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        self.stage.canvas.sun_and_moon(&self.stage.back, self.stage.horizon, 0.8, h, self.stage.night);
        self.clouds.draw(&mut self.stage, 0.7);
        let up = awake(h);
        let (cx, foot, s) = self.tower;
        let Stage { canvas, now, lamps, .. } = &mut self.stage;
        let (now, lamps) = (*now, *lamps);
        if lamps > 0. {
            for (i, v) in &self.halo {
                canvas.add(*i as usize, [22. * *v as f64 * lamps, 9.5 * *v as f64 * lamps, 1.5 * *v as f64 * lamps]);
            }
            for window in self.windows.iter().filter(|v| v.who < up && lamps + v.who > 0.75) {
                let light = pack(hex(window.light).map(|c| c * mix(0.7, 0.95, window.who / up)));
                for y in window.y..window.y + window.h {
                    let i = (y * canvas.width + window.x) as usize;
                    canvas.pixels[i..i + window.w as usize].fill(light);
                }
            }
        }
        for (i, sign) in self.signs.iter().enumerate() {
            // They swell and fade slowly, each in its own time.
            let power = 0.36 + 0.1 * (now * 0.5 + i as f64 * 1.9).sin();
            canvas.glow(sign.x as f64, sign.y as f64, sign.reach, sign.colour, power * lamps);
        }
        for high in [333., 252., 128.] {
            canvas.glow(cx, foot - high * s, 3 + (high < 200.) as i32 * 2, [255., 70., 40.], (0.5 + 0.3 * (now * 1.2).sin()) * lamps);
        }
        self.train();
        self.mirror();

        // Petals come down on the wind, fewer by night.
        let Stage { canvas, lut, .. } = &mut self.stage;
        let (wide, tall) = (canvas.width as f64 + 20., canvas.height as f64 + 10.);
        for i in 0..round(wide * tall / 2600.) {
            let n = i as f64;
            let fall = hash(n, 61.) * tall + now * (7. + hash(n, 62.) * 6.);
            let x = (hash(n, 63.) * wide + now * (9. + hash(n, 64.) * 7.) + (now * 0.9 + n).sin() * 5.).rem_euclid(wide) - 10.;
            let y = fall % tall - 5.;
            let colour = lut[(BLOOM + (i % 3 == 0) as u8) as usize];
            canvas.put(x, y, colour);
            if (now * 2. + n * 1.7).sin() > -0.2 {
                canvas.put(x + 1., y, lut[BLOOM as usize + 1]);
            }
        }

        // Crows over the city while the day lasts, above Fuji and the roofs.
        let Stage { canvas, lut, now, night, .. } = &mut self.stage;
        if *night < 0.2 {
            let ink = lut[FRAME as usize];
            let wide = canvas.width as f64;
            for b in 0..5 {
                let n = b as f64;
                let x = (*now * 11. + n * 42.) % (wide + 40.) - 20.;
                let y = 52. + (n - 2.).abs() * 7. + (*now * 0.7 + n).sin() * 3.;
                let up = if (*now * 7. + n).sin() > 0. { -2. } else { 0. };
                for (i, j) in [(-3., up), (-2., 0.), (-1., 0.), (0., 0.), (1., 0.), (2., 0.), (3., up)] {
                    canvas.put(x + i, y + j, ink);
                }
            }
        }
    }
}
