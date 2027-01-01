//! The nail in the City of Tears, where it always rains. After Hollow Knight; drawn from scratch.

use crate::art::*;
use crate::stage::*;
use std::f64::consts::PI;

// The sky is the air of the cave here, from dark to where the light falls; the clouds are the water above.
const NIGHT: Key = Key {
    hour: 0., sky: [0x050a20, 0x0a1636, 0x12264e, 0x1c3a68, 0x2c5484], far: 0x1c3862, near: 0x03050f,
    cloud: [0x1c3c6c, 0x5c90c0], light: [1.; 3],
};
const NOON: Key = Key {
    hour: 9.5, sky: [0x1c4484, 0x3470b4, 0x5c9cd4, 0x90c8ec, 0xd0f0fc], far: 0x84bce0, near: 0x0a1838,
    cloud: [0x9cd8f4, 0xffffff], light: [1.; 3],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key { hour: 7.2, sky: [0x20285c, 0x40488c, 0x7470b0, 0xb89cc4, 0xf4ccc8], far: 0x8484b8, near: 0x0c0e2c, cloud: [0xe0a8bc, 0xfff0dc], light: [1.; 3] },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key { hour: 18.2, sky: [0x1a3060, 0x34588c, 0x6c88a0, 0xb8b0a0, 0xf8dca4], far: 0x7c94a8, near: 0x0a1028, cloud: [0xe8b878, 0xfff0c0], light: [1.; 3] },
    Key { hour: 19.8, sky: [0x101640, 0x202a60, 0x3c4484, 0x605ca0, 0x9080bc], far: 0x3e4c84, near: 0x06081c, cloud: [0x6c5ca0, 0xc8a8d8], light: [1.; 3] },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];

const PAINTS: [Paint; 41] = [
    // Three rows of towers, from far to near: lit, plain, in shade, and the lines on them.
    Paint::Depth(0.94), Paint::Depth(0.86), Paint::Depth(0.8), Paint::Depth(0.72),
    Paint::Depth(0.74), Paint::Depth(0.6), Paint::Depth(0.5), Paint::Depth(0.38),
    Paint::Depth(0.44), Paint::Depth(0.3), Paint::Depth(0.2), Paint::Depth(0.1),
    // Their windows, from the light in the middle to the frame, for each row.
    Paint::Lamp(0xb4d8ec, 0x8c8088), Paint::Lamp(0xa4cce4, 0x6c6c84),
    Paint::Lamp(0xe0e4f0, 0xf4cc94), Paint::Lamp(0xbccce4, 0xc4946c),
    Paint::Lamp(0xf8ecec, 0xffe0a4), Paint::Lamp(0xdcd4e4, 0xf0b070), Paint::Lamp(0xa8acd0, 0xa86c58),
    // Rock overhead.
    Paint::Depth(0.42), Paint::Depth(0.26), Paint::Depth(0.13), Paint::Depth(0.03),
    // Wet stones, from their shine to the gaps.
    Paint::Depth(0.86), Paint::Depth(0.58), Paint::Depth(0.42), Paint::Depth(0.29), Paint::Depth(0.18), Paint::Depth(0.04),
    // Iron: the light on it, behind, before, and nearest.
    Paint::Depth(0.78), Paint::Depth(0.3), Paint::Depth(0.03), Paint::Depth(-0.3),
    // The glass of the lamps.
    Paint::Lamp(0xf0f8fc, 0xfff8dc), Paint::Lamp(0xc0dcec, 0xffdc9c),
    // The nail: its pale side, that in its streaks, its dark side, that in its streaks, its edge, and its lines.
    Paint::Lamp(0xf4eef4, 0xc8d0f0), Paint::Lamp(0xd8cce0, 0xa0a8d4), Paint::Lamp(0x5c5c98, 0x3c4680), Paint::Lamp(0x7478b0, 0x50609c),
    Paint::Lamp(0xe0e4fc, 0xb0c8f4), Paint::Lamp(0x10122c, 0x060818),
];
const TOWER: u8 = PAINT;
const WINDOW: [u8; 3] = [PAINT + 12, PAINT + 14, PAINT + 16];
const ROCK: u8 = PAINT + 19;
const STONE: u8 = PAINT + 23;
const SHINE: u8 = PAINT + 29;
const IRON: u8 = PAINT + 30;
const GLASS: u8 = PAINT + 33;
const NAIL: u8 = PAINT + 35;
const LINE: u8 = PAINT + 40;
/// A small bug of the city, walking in the rain.
const BUG: [&[&str]; 2] = [&["..###..", ".#www#.", "#######", ".#####.", ".##.##.", ".#...#."], &["..###..", ".#www#.", "#######", ".#####.", "..###..", ".#...#."]];

// The nail as on the cover of the game, turned upright: 0 is where the grip goes in, 1000 the point.
const BLADE: Shape = &[(-58., 28.), (65., -35.), (60., 60.), (36., 440.), (0., 1000.), (-57., 590.), (-92., 320.), (-118., 125.)];
const DARK_SIDE: Shape = &[(-54., 26.), (65., -35.), (60., 60.), (36., 440.), (0., 1000.), (-28., 590.), (-30., 490.), (-44., 170.)];
const EDGE: Shape = &[(65., -35.), (60., 60.), (36., 440.), (0., 1000.), (24., 440.), (46., 60.), (52., -28.)];
const GRIP: Shape = &[(-56., 30.), (-55., -190.), (-46., -208.), (-18., -208.), (-9., -190.), (-6., 0.)];
/// Where the grip goes in, and where its plates meet.
const SEAMS: [&[(f64, f64)]; 5] = [
    &[(-60., 30.), (-4., 0.)],
    &[(-104., 246.), (-85., 216.), (-65., 214.), (-42., 152.), (0., 125.), (12., 98.), (46., 64.), (62., 58.)],
    &[(-94., 322.), (-80., 270.), (-65., 214.)],
    &[(12., 98.), (22., 60.), (62., 16.)],
    &[(-57., 588.), (-42., 565.), (-28., 500.), (15., 455.), (36., 430.)],
];
/// How much of it is out of the stone.
const SUNK: f64 = 890.;
const TOP: f64 = -208.;

/// Lines of ironwork: how thick, and the points they go through.
type Lines = &'static [(f64, &'static [(f64, f64)])];

// One side of a street lamp, from its middle, 412 high; the other side is the same.
const LAMP: Lines = &[
    (4., &[(48., 446.), (42., 443.), (45., 437.), (53., 439.), (56., 447.), (51., 456.), (62., 464.), (70., 480.), (71., 497.),
        (68., 512.), (70., 526.), (80., 540.), (94., 549.)]),
    (3., &[(94., 551.), (103., 544.), (102., 533.), (93., 529.), (86., 534.), (90., 541.)]),
    (2.5, &[(52., 456.), (36., 463.), (18., 470.), (2., 473.)]),
    (3., &[(50., 459.), (38., 464.), (36., 476.), (46., 484.), (57., 478.), (55., 467.), (47., 468.)]),
    (3., &[(5., 502.), (7., 488.), (16., 476.), (28., 475.), (35., 484.), (30., 496.), (20., 496.), (17., 488.), (24., 486.)]),
    (3., &[(3., 505.), (12., 514.), (22., 523.), (20., 534.), (10., 537.), (4., 530.), (9., 524.)]),
    (2.5, &[(66., 498.), (56., 512.), (60., 523.), (69., 527.)]),
];
const LAMP_FOOT: f64 = 848.;
const GLOBE: (f64, f64, f64) = (94., 594., 20.);

// One side of a length of railing, from its middle; a length is 272 wide.
const RAIL: Lines = &[
    (4., &[(125., 288.), (125., 412.)]),
    (3., &[(123., 300.), (112., 305.), (107., 318.), (108., 412.)]),
    (3., &[(106., 320.), (80., 332.), (45., 336.), (17., 336.), (0., 325.)]),
    (2., &[(106., 330.), (70., 341.), (30., 345.), (10., 342.), (0., 336.)]),
    (2.5, &[(106., 335.), (90., 360.), (60., 375.), (30., 374.), (18., 360.), (25., 348.), (40., 349.), (43., 361.), (33., 368.), (26., 360.)]),
    (2., &[(106., 365.), (85., 382.), (50., 392.), (18., 392.)]),
    (2., &[(85., 383.), (106., 402.)]),
    (2., &[(55., 392.), (78., 412.)]),
    (3., &[(0., 352.), (12., 368.), (16., 390.), (16., 412.)]),
    (2., &[(0., 379.), (15., 381.)]),
];
const RAIL_FOOT: f64 = 412.;

/// Points close together on a soft line through some.
fn curve(points: &[(f64, f64)], close: f64, mut dot: impl FnMut(f64, f64)) {
    let at = |i: i32| points[i.clamp(0, points.len() as i32 - 1) as usize];
    for i in 0..points.len() as i32 - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        let n = ((c.0 - b.0).hypot(c.1 - b.1) / close).ceil().max(1.);
        for t in steps(0., n).map(|t| t / n) {
            let soft = |a: f64, b: f64, c: f64, d: f64| b + 0.5 * t * (c - a + t * (2. * a - 5. * b + 4. * c - d + t * (3. * (b - c) + d - a)));
            dot(soft(a.0, b.0, c.0, d.0), soft(a.1, b.1, c.1, d.1));
        }
    }
}

/// Ironwork, the same on both sides of `x`, with some light on top if there is a colour for that.
fn iron(stage: &mut Stage, lines: Lines, (x, y): (f64, f64), size: f64, cell: u8, shine: Option<u8>) {
    for (cell, up) in shine.map(|c| (c, 1)).into_iter().chain([(cell, 0)]) {
        for (thick, points) in lines {
            let brush = round(thick * size).max(1);
            for side in [-1., 1.] {
                curve(points, 0.5 / size, |i, j| stage.rect(round(x + side * i * size - brush as f64 * 0.5), round(y + j * size) - up, brush, brush, cell));
            }
        }
    }
}

/// The head of a spear on a post: this is what all in the city ends in.
fn spear(stage: &mut Stage, (x, foot): (i32, i32), tall: i32, cell: u8, shine: u8) {
    let half = tall as f64 * 0.17;
    for j in 0..tall {
        let k = j as f64 / tall as f64;
        let wide = round(half * if k < 0.8 { (k / 0.8).powf(1.2) } else { (1. - k) / 0.2 });
        stage.rect(x - wide, foot - tall + j, wide * 2 + 1, 1, cell);
        if wide > 0 {
            stage.set(x - wide, foot - tall + j, shine);
        }
    }
}

/// A round tower: a crown of spikes, a pointed roof with ribs, and tall windows with hoops of iron across.
struct Tower {
    x: f64,
    top: f64,
    foot: f64,
    half: f64,
    /// 0 is the farthest row.
    row: usize,
    lit: bool,
}

impl Tower {
    fn draw(&self, stage: &mut Stage, cx: f64) {
        let Tower { x, top, foot, half, row, lit } = *self;
        let cell = TOWER + row as u8 * 4;
        let seed = x.floor() + row as f64 * 50.;
        let mid = round(x);
        // The light comes from the middle of the cave.
        let towards = if x < cx { 1. } else { -1. };
        let shade = |u: f64, px: i32, y: i32| cell + (1.35 - u * towards * 1.5 + (dither(px, y) - 0.5) * 0.7).round().clamp(0., 2.) as u8;
        let roof = half * (2.5 + hash(seed, 3.) * 1.6);
        let eaves = top + roof;
        // The roof bends in, and its ribs meet at the top.
        for j in 0..round(roof) {
            let k = j as f64 / roof;
            let wide = half * 1.16 * (0.3 * k + 0.7 * k.powf(2.2));
            for px in round(x - wide)..=round(x + wide) {
                let u = (px as f64 - x) / wide.max(1.);
                let rib = wide > 4. && ((u.asin() * 2.2).rem_euclid(1.) - 0.5).abs() < 0.08 + 0.4 / wide;
                stage.set(px, round(top) + j, if rib { cell + 3 } else { shade(u, px, j) });
            }
        }
        let ball = (half * 0.13).max(1.);
        spear(stage, (mid, round(top + ball)), round(half * 1.5).max(4), cell + 1, cell);
        for (at, wide) in [(0.1, 1.), (0.2, 1.6)] {
            stage.rect(mid - round(ball * wide), round(top + roof * at), round(ball * wide) * 2 + 1, round(ball).max(1), cell);
            stage.rect(mid - round(ball * wide), round(top + roof * at + ball), round(ball * wide) * 2 + 1, 1, cell + 3);
        }
        // Walls, with a band here and there.
        let storey = half * (4.6 + hash(seed, 4.));
        for y in round(eaves)..=round(foot) {
            let down = y as f64 - eaves;
            let band = down.rem_euclid(storey);
            let wide = half * if band < half * 0.24 { 1.14 } else { 0.96 + 0.06 * (1. - band / storey) };
            for px in round(x - wide)..=round(x + wide) {
                let u = (px as f64 - x) / wide;
                let line = band < 1. || (band - half * 0.24).abs() < 0.6;
                stage.set(px, y, if line { cell + 3 } else if band < half * 0.24 { shade(u, px, y).max(cell + 1) - 1 } else { shade(u, px, y) });
            }
        }
        // Spikes round the eaves.
        for n in -3..=3 {
            let u = n as f64 / 3.;
            let tall = round(half * (0.85 - 0.25 * u.abs())).max(3);
            spear(stage, (round(x + u * half * 1.1), round(eaves) + 1), tall, cell + 2, cell + 1);
        }
        // Three windows to a storey, the ones at the sides turned away.
        for floor in 0..round((foot - eaves) / storey) + 1 {
            let start = eaves + floor as f64 * storey + half * 0.5;
            let dark = !lit || row < 2 && hash(seed + floor as f64, 7.) < 0.16;
            for (u, wide) in [(-0.62, 0.17), (0., 0.29), (0.62, 0.17)] {
                window(stage, (x + u * half, start), (wide * half, storey - half * 0.85), row, dark, foot);
            }
        }
    }
}

/// Pointed at its top; hoops of iron go across it, one above the other.
fn window(stage: &mut Stage, (x, top): (f64, f64), (half, tall): (f64, f64), row: usize, dark: bool, foot: f64) {
    let (cell, glass) = (TOWER + row as u8 * 4, WINDOW[row]);
    let wide_at = |j: f64| if j < half * 2.4 { half * (1. - (1. - j / half / 2.4).powi(2)).sqrt() } else { half };
    for j in 0..round(tall) {
        let y = round(top) + j;
        if y as f64 > foot {
            return;
        }
        let wide = wide_at(j as f64 + 0.6);
        for px in round(x - wide - 0.6)..=round(x + wide + 0.6) {
            let u = (px as f64 - x) / half;
            let hoop = (j as f64 - half * 2.2 - u * u * half * 0.9).rem_euclid(half * 2.1 + 1.);
            let frame = (px as f64 - x).abs() > wide - 0.4;
            stage.set(px, y, if frame || half > 2. && hoop < (half * 0.22).max(1.) {
                cell + 3
            } else if dark {
                cell + 2
            } else if row == 2 {
                glass + ((u * u * 1.4 + (1. - j as f64 / tall) * 0.9 + dither(px, y) * 0.7) as u8).min(2)
            } else {
                glass + (u.abs() * 1.3 + dither(px, y) * 0.6 > 1.) as u8
            });
        }
    }
}

/// A flat stone, round at its corners, wet on its top.
fn stone(stage: &mut Stage, (x, y): (f64, f64), (half, high): (f64, f64), seed: f64, dim: f64) {
    // Small ones far off have no dark gaps, or the ground gets restless.
    let gap = if high < 3.4 { 4 } else { 5 };
    for py in round(y - high)..=round(y + high) {
        for px in round(x - half)..=round(x + half) {
            let (u, v) = ((px as f64 - x) / half, (py as f64 - y) / high);
            let edge = u.abs().powf(2.6) + v.abs().powf(2.2) + (noise(px as f64 / 5. + seed, py as f64 / 3.) - 0.5) * 0.14;
            if edge > 1. {
                continue;
            }
            let rim = 1.6 / high.min(half);
            let cell = if edge > 1. - rim && v > -0.2 || edge > 1. - rim * 0.6 {
                gap
            } else if v < -0.3 && edge > 0.92 - rim * 1.7 && noise(px as f64 / 4., seed) > 0.3 + dim * 0.3 {
                0
            } else {
                (2.4 + v * 1.3 + dim + hash(seed, 6.) * 0.9 - 0.4 + (dither(px, py) - 0.5) * 0.4).round().clamp(1., 4.) as u8
            };
            stage.set(px, py, STONE + cell);
        }
    }
}

pub struct Nail {
    stage: Stage,
    /// Where the water above is seen: a pixel, and where that is on the water.
    water: Vec<(usize, f64, f64)>,
    nail: Vec<(i32, i32, u8)>,
    /// How much each pixel of the ground mirrors, of 256, row by row from `ground` on.
    wet: Vec<u16>,
    globes: Vec<(f64, f64)>,
    streams: Vec<(i32, i32, i32)>,
    foot: (i32, i32),
    tall: f64,
    ground: i32,
    k: f64,
}

impl Nail {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        let cx = (w / 2) as f64;
        // 1 at 494 by 320; smaller where there is less room to the sides.
        let k = (floor / 294.).min(wide / 300.);
        let ground = round(floor * 0.775);
        // The sky ends at once: there are no stars down here.
        let mut stage = Stage::new(w, h, 1, &KEYS, &PAINTS);

        // The air, light under the opening and in the mist over the ground.
        for y in 0..h {
            for x in 0..w {
                let (px, py) = ((x as f64 - cx) / floor, y as f64 / floor);
                let fall = 1. - (px / (0.3 + py * 0.32)).abs();
                let ray = noise(px / (py + 0.5) * 9. + 40., 3.) - 0.4;
                let v = 0.2 + 0.62 * clamp(1. - (px / 0.8).hypot(py / 0.62)) + (0.2 + ray * 0.3) * fall.max(0.) + 0.3 * smooth(0.3, 0.78, py) * (1. - px.abs() * 0.4);
                stage.set(x, y, 1 + (v * 15. + 0.25 + dither(x, y) * 0.5).floor().clamp(0., 15.) as u8 * 3);
            }
        }

        // Towers, higher and nearer to the sides; the middle stays free for the light.
        let far = |n: f64| Tower {
            x: cx + n * 31. * k + (hash(n, 11.) - 0.5) * 14. * k, top: floor * (0.27 + hash(n, 12.) * 0.2 + 0.1 * (-n.abs()).exp()), foot: ground as f64,
            half: (6. + hash(n, 13.) * 4.) * k, row: 0, lit: hash(n, 14.) > 0.2,
        };
        steps(-40., 40.).map(far).for_each(|t| t.draw(&mut stage, cx));
        for (row, first, apart, half, high) in [(1, 138., 50., 11., 0.25), (2, 172., 124., 21., 0.13)] {
            for n in steps(0., 14.) {
                for side in [-1., 1.] {
                    let at = n * 2. + side + row as f64 * 40.;
                    let x = cx + side * (first + n * apart + hash(at, 15.) * 8.) * k;
                    let top = floor * (high + hash(at, 16.) * 0.16);
                    Tower { x, top, foot: ground as f64, half: (half + hash(at, 17.) * half * 0.35) * k, row, lit: true }.draw(&mut stage, cx);
                }
            }
        }
        // Mist lies about their feet: there, each tower is as pale as those behind it.
        for y in round(floor * 0.5)..ground {
            for x in 0..w {
                let up = smooth(floor * 0.5, ground as f64 + 6., y as f64);
                let v = up * 1.9 + fractal(x as f64 / 46. / k, y as f64 / 9. / k) * 1.1 - 0.7 + dither(x, y) * 0.3;
                let i = (y * w + x) as usize;
                if (TOWER..TOWER + 12).contains(&stage.back[i]) {
                    stage.back[i] = stage.back[i].saturating_sub(v.max(0.) as u8 * 4).max(TOWER);
                }
            }
        }

        // Rock overhead, with teeth of stone, round the opening.
        let mut water = vec![];
        let hole = (0.46 * floor).min(wide * 0.4);
        for x in 0..w {
            let px = (x as f64 - cx).abs();
            let out = px / hole;
            let vault = floor * (0.035 + 0.11 * smooth(0.75, 2.4, out)) + fractal(x as f64 / 34. / k, 2.) * 16. * k;
            let tooth = |size: f64, seed: f64| {
                let at = x as f64 / size / k + seed;
                let there = hash(at.floor(), seed);
                (1. - (at.fract() - 0.5).abs() * 2.).powf(1.7) * there * there
            };
            let teeth = (tooth(11., 5.) * 30. + tooth(23., 8.) * 46.) * k * smooth(0.55, 1.2, out);
            let end = round(vault + teeth).max(2);
            for y in 0..end {
                let v = y as f64 / end as f64;
                let grain = fractal(x as f64 / 7. / k, y as f64 / 15. / k);
                let cell = if y + 2 > end { 0. } else { 3.6 - v * 1.2 - grain * 1.8 + dither(x, y) * 0.8 + (out - 1.) * 0.3 };
                stage.set(x, y, ROCK + cell.floor().clamp(0., 3.) as u8);
            }
            // The lake, seen from under it.
            for y in 0..h.min(round(floor * 0.085)) {
                let (u, v) = ((x as f64 - cx) / hole, y as f64 / floor / 0.085);
                let edge = u.powi(2) + v.powi(2) + (noise(x as f64 / 9. / k, y as f64 / 6. / k) - 0.5) * 0.4;
                if edge < 0.8 {
                    water.push(((y * w + x) as usize, u * 9. / (1.5 - v), 14. / (1.5 - v)));
                } else if edge < 0.96 {
                    stage.set(x, y, ROCK + (edge > 0.88) as u8);
                }
            }
        }

        // Tall posts with arches of iron between them, up to the roof.
        let size = 0.256 * k;
        for side in [-1., 1.] {
            for n in steps(0., 6.) {
                let (x, next) = (cx + side * (136. + n * 104.) * k, cx + side * (240. + n * 104.) * k);
                let rise = floor * (0.3 - (n % 2.) * 0.06);
                stage.rect(round(x), 0, 1, ground, IRON);
                stage.rect(round(x) + 1, 0, 1, ground, TOWER + 6);
                let mid = (x + next) * 0.5;
                curve(&[(x, rise + 30. * k), (x + (mid - x) * 0.4, rise + 9. * k), (mid, rise),
                    (next - (next - mid) * 0.4, rise + 9. * k), (next, rise + 30. * k)], 0.5, |x, y| {
                    stage.rect(round(x), round(y), 1, 2, IRON);
                });
                spear(&mut stage, (round(mid), round(rise)), round(14. * k).max(4), IRON, TOWER + 6);
                spear(&mut stage, (round(x), round(rise + 30. * k)), round(12. * k).max(4), IRON, TOWER + 6);
            }
        }

        // The railing, open in the middle.
        for side in [-1., 1.] {
            for n in steps(0., (wide / 130. / k).ceil()) {
                let x = cx + side * (82. + n * 69.6) * k;
                let y = ground as f64 + 2. - RAIL_FOOT * size;
                iron(&mut stage, RAIL, (x, y), size, IRON, Some(SHINE));
                spear(&mut stage, (round(x), round(y + 328. * size)), round(56. * size).max(4), IRON, SHINE);
                for post in [-125., 125.] {
                    spear(&mut stage, (round(x + post * size), round(y + 292. * size)), round(56. * size).max(4), IRON, SHINE);
                }
            }
        }

        // The ground, stones in rows that get bigger; then water that lies on it.
        stage.rect(0, ground, w, h - ground, STONE + 5);
        stage.rect(0, ground + 1, w, (h - ground) / 5, STONE + 4);
        let mut y = ground as f64 + 1.;
        for row in steps(0., 60.) {
            let near = (y - ground as f64) / (h - ground) as f64;
            let (high, half) = ((1.9 + near * 6.6) * k.max(0.6), (9. + near * 25.) * k.max(0.6));
            if y - high > h as f64 {
                break;
            }
            let mut x = -half * hash(row, 21.) * 2.;
            while x < wide + half {
                let own = half * (0.62 + hash(x, row) * 0.7);
                let dim = near * 1.1 - 0.4 + ((x - cx).abs() / wide.max(floor)) * 1.4;
                stone(&mut stage, (x + own, y + hash(x, row + 9.) * high * 0.5), (own + 0.6, high * 1.12), x + row * 31., dim);
                x += own * 2.;
            }
            y += high * 1.66;
        }
        let mut wet = vec![0; (w * (h - ground)) as usize];
        for y in ground + 1..h {
            for x in 0..w {
                let near = (y - ground) as f64 / (h - ground) as f64;
                let pool = fractal(x as f64 / (26. + near * 46.) / k + 7., y as f64 / (4. + near * 8.) / k) + 0.1 * (1. - ((x as f64 - cx) / 150. / k).abs()).max(-0.6);
                let i = (y * w + x) as usize;
                let cell = stage.back[i];
                wet[((y - ground) * w + x) as usize] = if pool > 0.585 {
                    stage.back[i] = STONE + 4;
                    168
                } else if pool > 0.565 {
                    stage.back[i] = STONE + 1;
                    40
                } else {
                    [58, 56, 54, 50, 46, 26][(cell - STONE).min(5) as usize]
                };
            }
        }

        // The lamps, and the glow each has in its glass.
        let mut globes = vec![];
        let lamp = size * 1.22;
        for (n, at) in [(0, 90.), (1, 90.), (2, 234.), (3, 234.), (4, 358.), (5, 358.)] {
            let side = if n % 2 == 0 { -1. } else { 1. };
            let x = cx + side * at * k;
            let y = ground as f64 + 15. * k - LAMP_FOOT * lamp;
            if x < -30. * k || x > wide + 30. * k {
                continue;
            }
            let cell = IRON + 1;
            iron(&mut stage, LAMP, (x, y), lamp, cell, None);
            let pole = round(6. * lamp).max(1);
            stage.rect(round(x) - pole / 2, round(y + 460. * lamp), pole, round(388. * lamp), cell);
            spear(&mut stage, (round(x), round(y + 470. * lamp)), round(34. * lamp).max(3), cell, cell);
            for j in 0..round(56. * lamp) {
                let v = j as f64 / lamp;
                let half = round(if v < 10. { 10. } else { 5. + (v - 10.) * 0.22 } * lamp);
                stage.rect(round(x) - half, round(y + 792. * lamp) + j, half * 2 + 1, 1, cell);
                stage.set(round(x) - half, round(y + 792. * lamp) + j, STONE + 2);
            }
            for side in [-1., 1.] {
                let (gx, gy, r) = (x + side * GLOBE.0 * lamp, y + GLOBE.1 * lamp, GLOBE.2 * lamp);
                for j in round(gy - r)..=round(gy + r) {
                    for i in round(gx - r)..=round(gx + r) {
                        let d = (i as f64 - gx).hypot(j as f64 - gy) / r;
                        if d < 1.08 {
                            stage.set(i, j, GLASS + (d > 0.72) as u8);
                        }
                    }
                }
                for (half, from, to) in [(9., 549., 558.), (13., 558., 570.), (17., 570., 580.)] {
                    let half = round(half * lamp).max(1);
                    stage.rect(round(gx) - half, round(y + from * lamp), half * 2 + 1, round((to - from) * lamp).max(1), cell);
                    stage.set(round(gx) - half, round(y + from * lamp), SHINE);
                }
                globes.push((gx, gy));
            }
        }

        // The stones that hold the nail.
        let foot = (w / 2, round(floor * 0.87));
        let (fx, fy) = (foot.0 as f64, foot.1 as f64);
        for (i, (x, y, half, high)) in [
            (-31., 5., 17., 8.), (32., 4., 17., 8.5), (-46., 13., 15., 6.), (47., 13., 15., 6.), (1., 1., 27., 12.5),
            (-24., 14., 19., 8.), (25., 15., 19., 7.5), (1., 18., 17., 6.5),
        ].into_iter().enumerate() {
            stone(&mut stage, (fx + x * k, fy + (y + 1.) * k), (half * k, high * k), i as f64 * 17., -0.9);
        }
        // It went in with force: a dark slit, and cracks away from it.
        stage.rect(foot.0 - round(4. * k), foot.1 - 1, round(8. * k) + 1, 2, STONE + 5);
        for crack in [[(-2., 0.), (-7., 4.), (-6., 7.), (-12., 11.)], [(3., 0.), (9., -3.), (13., -2.), (19., -7.)]] {
            for part in crack.windows(2) {
                curve(part, 0.4, |x, y| stage.set(round(fx + x * k), round(fy + y * k), STONE + 5));
            }
        }
        for y in round(fy - 13. * k)..round(fy + 25. * k).min(h) {
            for x in round(fx - 62. * k).max(0)..round(fx + 62. * k).min(w) {
                if ((x as f64 - fx) / 60. / k).hypot((y as f64 - fy - 7. * k) / 17. / k) < 1. {
                    let cell = stage.back[(y * w + x) as usize];
                    wet[((y - ground) * w + x) as usize] = if cell == STONE + 4 { 90 } else { 24 };
                }
            }
        }

        // The nail itself.
        let tall = floor * 0.575;
        let size = (SUNK - TOP) / tall;
        let mut picture = vec![0u8; (w * h) as usize];
        for y in foot.1 - round(tall) - 1..foot.1 {
            for x in foot.0 - round(140. / size)..=foot.0 + round(90. / size) {
                let cell = most(x as f64 - fx - 0.5, y as f64 - fy - 0.5, 1., |x, y| {
                    // Upright: its middle, not its point, is over the place it stands on.
                    let (x, y) = (x * size, y * size + SUNK);
                    let x = (x - (SUNK - y) * 0.02) / 0.93;
                    let streak = noise(x / 9., y / 130.) > 0.56;
                    if inside(EDGE, x, y) {
                        NAIL + 4
                    } else if inside(DARK_SIDE, x, y) {
                        NAIL + 2 + streak as u8
                    } else if inside(BLADE, x, y) {
                        NAIL + streak as u8
                    } else if inside(GRIP, x, y) {
                        if (-48. ..-28.).contains(&x) { NAIL + 3 } else { NAIL + 2 }
                    } else {
                        0
                    }
                });
                if cell != 0 && y >= 0 {
                    picture[(y * w + x) as usize] = cell;
                }
            }
        }
        let plain = picture.clone();
        for seam in SEAMS {
            for pair in seam.windows(2) {
                for t in steps(0., 60.).map(|t| t / 60.) {
                    let (x, y) = (mix(pair[0].0, pair[1].0, t), mix(pair[0].1, pair[1].1, t));
                    let (x, y) = (round(fx + (x * 0.93 + (SUNK - y) * 0.02) / size), round(fy + (y - SUNK) / size));
                    let i = (y * w + x) as usize;
                    // No more than a shade on the pale side.
                    match plain[i] {
                        0 => {}
                        cell => picture[i] = if cell < NAIL + 2 { NAIL + 3 } else { LINE },
                    }
                }
            }
        }
        // A dark line round it, as all has in the game.
        let mut nail = vec![];
        for y in 1..foot.1 {
            for x in 1..w - 1 {
                let at = |x: i32, y: i32| picture[(y * w + x) as usize];
                let cell = match at(x, y) {
                    0 if at(x - 1, y).max(at(x + 1, y)).max(at(x, y + 1)).max(at(x, y - 1)) > 0 => LINE,
                    cell => cell,
                };
                if cell != 0 {
                    nail.push((x, y, cell));
                }
            }
        }

        // Rings on posts, close by and dark.
        for (x, high, r) in [(-0.5, 0.1, 9.), (-0.6, 0.2, 11.), (0.56, 0.16, 11.), (0.66, 0.08, 9.), (1.05, 0.2, 11.), (-1.1, 0.13, 10.)] {
            let (x, y) = (cx + x * 384. * k, h as f64 - LIFT as f64 * 0.7 - high * floor);
            for j in round(y - r * k)..h {
                for i in round(x - r * k)..=round(x + r * k) {
                    let d = (i as f64 - x).hypot(j as f64 - y) / r / k;
                    if d < 1. && d > 0.5 || j as f64 > y + r * k * 0.8 && (i as f64 - x).abs() < r * k * 0.36 {
                        stage.set(i, j, if d < 1. && d > 0.82 && j as f64 <= y { STONE + 3 } else { IRON + 2 });
                    }
                }
            }
        }

        for (wet, cell) in wet.iter_mut().zip(&stage.back[(ground * w) as usize..]) {
            if *cell >= SHINE {
                *wet = 0;
            }
        }

        // Thin threads of water fall from the roof, as everywhere in the city.
        let mut streams = vec![];
        for n in steps(0., (wide / 46. / k).ceil()) {
            let x = round((n + 0.2 + hash(n, 31.) * 0.6) * 46. * k);
            // Not over the nail.
            if x < w && (x as f64 - cx).abs() > 26. * k {
                streams.push((x, round(floor * 0.05), ground + round(hash(n, 32.) * (floor * 0.18))));
            }
        }
        Nail { stage, water, nail, wet, globes, streams, foot, tall, ground, k }
    }
}

impl Scene for Nail {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        let Stage { canvas, back, lut, now, lamps, .. } = &mut self.stage;
        let (now, lamps) = (*now, *lamps);
        let (w, rows, k) = (canvas.width, canvas.height, self.k);
        // Rain is as bright as the air it falls through.
        let air = lut[SKY].to_le_bytes();
        let rain: Rgb = std::array::from_fn(|j| 14. + air[j] as f64 * 0.2);

        for (i, x, y) in &self.water {
            let wave = noise(x + now * 0.35, y - now * 0.2) + noise(x * 1.7 - now * 0.3, y * 1.6 + 20.) * 0.8;
            canvas.pixels[*i] = lut[CLOUD as usize + ((1. - (wave - 0.9).abs() * 3.) * 5.).clamp(0., 4.) as usize];
        }

        for (n, (x, top, end)) in self.streams.iter().enumerate() {
            for y in *top..*end {
                let v = noise(y as f64 / 26. - now * 5., n as f64);
                let v = 0.35 + (v * 3.).floor() * 0.3;
                canvas.add((y * w + x) as usize, rain.map(|c| c * v));
            }
        }
        // Rain far off, behind all that is iron.
        for i in 0..w * rows / 700 {
            let n = i as f64;
            let fall = now * (0.62 + hash(n, 41.) * 0.2) + hash(n, 42.);
            let x = (hash(n, fall.floor() + 43.) * w as f64) as i32;
            let y = (fall.fract() * (self.ground + 8) as f64) as i32 - 6;
            for j in y.max(0)..(y + 5).min(self.ground) {
                let at = (j * w + x) as usize;
                if back[at] < TOWER + 12 {
                    canvas.add(at, rain.map(|c| c * 0.6));
                }
            }
        }

        let warm = 0.16 + 0.6 * lamps;
        for (n, (x, y)) in self.globes.iter().enumerate() {
            let breath = 0.94 + 0.06 * (now * 0.8 + n as f64 * 1.7).sin();
            canvas.glow(*x, *y, round(44. * k), mix3([110., 130., 140.], [190., 128., 66.], lamps), warm * breath * 0.62);
            canvas.glow(*x, *y, round(17. * k), mix3([110., 130., 140.], [200., 160., 100.], lamps), warm * breath * 0.7);
        }
        // The wet ground mirrors what stands behind it, and shakes a little.
        let blend = |under: u32, over: u32, much: u32| {
            let part = |shift: u32| ((under >> shift & 255) * (256 - much) + (over >> shift & 255) * much) >> 8 << shift;
            part(0) | part(8) | part(16) | 255 << 24
        };
        for y in self.ground + 1..rows {
            let down = y - self.ground;
            let from = (self.ground - round(down as f64 * 2.1)).max(0);
            let shake = round((y as f64 * 1.3 + now * 1.6).sin() * (0.6 + down as f64 * 0.02) + (y as f64 * 0.47 - now * 1.1).sin() * 0.7);
            for x in 0..w {
                let much = self.wet[((y - self.ground) * w + x) as usize] as u32;
                let i = (y * w + x) as usize;
                let seen = canvas.pixels[(from * w + (x + shake).clamp(0, w - 1)) as usize];
                canvas.pixels[i] = blend(canvas.pixels[i], seen, much);
            }
        }

        // Each lamp draws out into a long streak.
        let gold = mix3([26., 34., 40.], [170., 116., 52.], lamps);
        for (n, (x, y)) in self.globes.iter().enumerate() {
            for down in round(6. * k)..(rows - self.ground) * 3 / 4 {
                let y = self.ground as f64 + (self.ground as f64 - y) * 0.2 + down as f64;
                let wave = noise(y * 0.7 - now * 0.9, n as f64 * 7.);
                let half = round((1.2 + wave * 4.) * k);
                let x = round(x + (noise(y * 0.5 + now * 0.7, n as f64) - 0.5) * 4. * k);
                let power = (wave * 4.).floor() / 3. * (1. - down as f64 / (rows - self.ground) as f64 / 0.75) * 0.8;
                for i in (x - half).max(0)..=(x + half).min(w - 1) {
                    let at = y as i32 * w + i;
                    if at < w * rows && self.wet[(at - self.ground * w) as usize] > 30 {
                        canvas.add(at as usize, gold.map(|c| c * power));
                    }
                }
            }
        }
        for (x, y, cell) in &self.nail {
            canvas.pixels[(y * w + x) as usize] = lut[*cell as usize];
            // In the water before it, half as high.
            let down = self.foot.1 - y;
            let under = self.foot.1 + down / 2;
            if down % 2 == 0 && under < rows && under > self.foot.1 + round(24. * k) {
                let shake = round((under as f64 * 0.9 + now * 1.6).sin() * 0.9);
                let i = (under * w + x + shake) as usize;
                canvas.pixels[i] = blend(canvas.pixels[i], lut[*cell as usize], self.wet[i - (self.ground * w) as usize] as u32 * 3 / 4);
            }
        }

        // Rain close by. Where a drop ends, it splashes.
        for i in 0..w * rows / 1100 {
            let n = i as f64;
            let time = now * 0.8 + hash(n, 51.);
            let (turn, t) = (time.floor(), time.fract());
            let x = (hash(n, turn + 52.) * w as f64) as i32;
            // Some land on the stones that hold the nail.
            let end = self.ground + 2 + (hash(n, turn + 53.) * (rows - self.ground - 3) as f64) as i32;
            let near = (end - self.ground) as f64 / (rows - self.ground) as f64;
            let y = (t / 0.6 * end as f64) as i32;
            if t < 0.6 {
                let long = round(7. + near * 10.);
                for j in (y - long).max(0)..y {
                    canvas.add((j * w + x) as usize, rain.map(|c| c * (0.45 + near * 0.7)));
                }
                continue;
            }
            let age = (t - 0.6) / 0.4;
            let size = (1. + age * (2. + near * 4.)) * k.max(0.7);
            let power = (1. - age) * 2.2;
            for a in 0..18 {
                let a = a as f64 / 18. * 2. * PI;
                let (i, j) = (round(x as f64 + a.cos() * size), round(end as f64 + a.sin() * size * 0.34));
                if i >= 0 && i < w && j >= 0 && j < rows {
                    canvas.add((j * w + i) as usize, rain.map(|c| c * power * 0.4));
                }
            }
            if age < 0.6 {
                let up = (age / 0.6 * PI).sin() * (2. + near * 3.);
                for side in [-1., 0., 1.] {
                    canvas.put(x as f64 + side * size * 0.7, end as f64 - up * (1.2 - side.abs() * 0.4), lut[SHINE as usize]);
                }
            }
        }

        // Drops run down the nail.
        for i in 0..5 {
            let n = i as f64;
            let time = now * (0.13 + hash(n, 61.) * 0.08) + hash(n, 62.);
            let (turn, t) = (time.floor(), time.fract());
            let down = t * t * 0.4 + t * 0.6;
            let y = self.foot.1 - round(self.tall * 0.8 * (1. - down)) - 2;
            let half = self.tall * 0.075 * (1. - down * 0.86);
            let x = self.foot.0 as f64 + (hash(n, turn + 63.) * 1.4 - 0.8) * half;
            for j in 0..2 {
                canvas.put(x, (y - j) as f64, lut[NAIL as usize + 4]);
            }
        }

        // A small bug walks the wet stones, cloak dark, mask pale.
        let t = now % 24.;
        if t < 16. {
            let s = (k * 2.8).max(2.2);
            let x = w as f64 * 0.1 + t / 16. * w as f64 * 0.28;
            let y = self.ground as f64 + 28. * k;
            let cloak = pack([18., 22., 36.]);
            let mask = pack([236., 232., 220.]);
            for (j, row) in BUG[(t * 6.) as usize & 1].iter().enumerate() {
                for (i, c) in row.bytes().enumerate() {
                    if c == b'.' {
                        continue;
                    }
                    let colour = if c == b'w' { mask } else { cloak };
                    for a in 0..round(s) {
                        for b in 0..round(s) {
                            canvas.put(x + i as f64 * s + a as f64, y + j as f64 * s + b as f64, colour);
                        }
                    }
                }
            }
        }
    }
}
