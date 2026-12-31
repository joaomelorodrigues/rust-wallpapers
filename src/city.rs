//! London by the hour: Big Ben tells the time, and the windows who is still up.

use crate::art::*;
use crate::stage::*;

const NIGHT: Key = Key {
    hour: 0., sky: [0x080a1e, 0x10122c, 0x1c1e44, 0x32305e, 0x584272], far: 0x3a3464, near: 0x0e0e24,
    cloud: [0x1c1c3e, 0x3c3664], light: [0.34, 0.34, 0.54],
};
const NOON: Key = Key {
    hour: 9.5, sky: [0x3a88c4, 0x5ca4d4, 0x90c8e2, 0xc8e4e6, 0xf6ecd0], far: 0xb0ccd4, near: 0x4c6880,
    cloud: [0xc4dcea, 0xffffff], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key {
        hour: 7., sky: [0x34407c, 0x6c5c94, 0xc07c94, 0xf8a884, 0xffdca0], far: 0xd89c98, near: 0x4c3c62,
        cloud: [0xa87094, 0xffc4a0], light: [0.96, 0.76, 0.74],
    },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key {
        hour: 18.2, sky: [0x3c3a68, 0x744a68, 0xb8584e, 0xe06c44, 0xf8964c], far: 0xb85a50, near: 0x501e36,
        cloud: [0x7c465c, 0xe88058], light: [0.94, 0.66, 0.56],
    },
    Key {
        hour: 19.8, sky: [0x1e1c40, 0x3a2a50, 0x743c54, 0xb04a48, 0xd4623e], far: 0x743448, near: 0x2c1430,
        cloud: [0x3c2848, 0x8c4850], light: [0.6, 0.44, 0.52],
    },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];
const PAINTS: [Paint; 30] = [
    Paint::Depth(0.74), Paint::Depth(0.48), Paint::Depth(0.24),
    // Walls, each with its shade.
    Paint::Lit(0xc86a5c, 0.06), Paint::Lit(0x94463e, 0.06), Paint::Lit(0x5c7c9c, 0.06), Paint::Lit(0x40587a, 0.06),
    Paint::Lit(0xe0b48c, 0.06), Paint::Lit(0xa87c60, 0.06), Paint::Lit(0x8c6c94, 0.06), Paint::Lit(0x624a6c, 0.06),
    // Glass by day, stone and its shade, floodlit by night, a roof, and the face of the clock.
    Paint::Lit(0xa8d0e0, 0.1), Paint::Lamp(0xe8d8bc, 0x94703f), Paint::Lamp(0xb49c80, 0x624932), Paint::Lit(0x3c7494, 0.02), Paint::Lamp(0xfcf8ec, 0xfff0b8),
    Paint::Lit(0x2a2430, 0.), Paint::Lit(0x4c4a58, 0.), Paint::Lit(0x9a98a4, 0.), Paint::Lamp(0xe8e4d8, 0xffe8a0),
    // Trees and grass.
    Paint::Lit(0x5c9450, 0.), Paint::Lit(0x3e7444, 0.), Paint::Lit(0x28543a, 0.),
    // Roofs of the houses.
    Paint::Lit(0x9c3c3c, 0.), Paint::Lit(0x4c5878, 0.),
    // Gilding, the dark of a gothic opening, one with a light behind it, and the wheel and its spokes.
    Paint::Lit(0xe4b03c, 0.), Paint::Lamp(0x7c6450, 0x3a2a30), Paint::Lamp(0x6c5848, 0xffd070), Paint::Lamp(0x56748c, 0xf0607c), Paint::Lamp(0x90b4c8, 0x6c3458),
];
const FAR: u8 = PAINT;
const WALL: u8 = PAINT + 3;
const GLASS: u8 = PAINT + 11;
const STONE: u8 = PAINT + 12;
const ROOF: u8 = PAINT + 14;
const FACE: u8 = PAINT + 15;
const INK: u8 = PAINT + 16;
const ROAD: u8 = PAINT + 17;
const LAMP: u8 = PAINT + 19;
const GREEN: u8 = PAINT + 20;
const TILES: u8 = PAINT + 23;
const GOLD: u8 = PAINT + 25;
const DARK: u8 = PAINT + 26;
const BELFRY: u8 = PAINT + 27;
const WHEEL: u8 = PAINT + 28;

/// How high Big Ben's head is, from the tip down to where the shaft begins.
const HEAD: i32 = 92;

// What drives here, to the right. r: its own colour, d: its shade, g: glass, c: cream, k: black, y: a lamp.
const BUS: [&str; 12] = [
    " rrrrrrrrrrrrrrrrrrrrr  ",
    "rrrrrrrrrrrrrrrrrrrrrrr ",
    "rggrgggrgggrgggrgggrggr ",
    "rggrgggrgggrgggrgggrggr ",
    "rrrrrrrrrrrrrrrrrrrrrrr ",
    "ccccccccccccccccccccccc ",
    "kkkrgggrgggrgggrrgggr   ",
    "kkkrgggrgggrgggrrgggrrr ",
    "kkkrrrrrrrrrrrrrrrrrrrrr",
    "rrrrrrrrrrrrrrrrrrrrrrry",
    "dddkkkddddddddddddkkkddd",
    "   kkk            kkk   ",
];
const CAB: [&str; 6] = ["     yy     ", "  rrrrrrr   ", " rggrggrgr  ", " rrrrrrrrrrr", "rrrrrrrrrrry", " kk     kk  "];
const CAR: [&str; 5] = ["   gggggg   ", "  rrrrrrrr  ", "rrrrrrrrrrrr", "rrrrrrrrrrrr", "  kk    kk  "];

struct Window {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    /// Who lives there: how late they are up, and the colour of their light.
    who: f64,
    light: u32,
    /// The wall it is in, or its glass.
    cell: u8,
}

pub struct City {
    stage: Stage,
    clouds: Bank,
    windows: Vec<Window>,
    clock: (i32, i32),
    masts: Vec<(i32, i32)>,
    /// The middle of the London Eye, and how far its rim is from it.
    eye: (i32, i32, i32),
    road: i32,
}

const LIGHTS: [u32; 6] = [0xffd884, 0xffc060, 0xfff0c0, 0xffd884, 0x7cf0d8, 0xffa858];

impl City {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        let road = h - LIFT - 4;
        let mut stage = Stage::new(w, h, road, &KEYS, &PAINTS);
        let (mut windows, mut masts) = (vec![], vec![]);
        let mut n = 0.;
        // Big Ben stands at a third, the Palace of Westminster beside it.
        let tower = round(wide * 0.31);
        let high = round((floor * 0.6).min(wide * 0.95) + 34.).max((road - 7).min(122));
        let end = tower + 12 + round((wide * 0.3).clamp(64., 170.)) / 8 * 8;
        let big = floor.min(wide * 0.95).max(190.);
        let r = round((big * 0.14).min(wide * 0.12));
        let eye = (round(wide * 0.13), road - 32 - r, r);
        // Three rows of roofs behind, low, and what London is known by between them.
        for (row, high, narrow) in [(0u8, 0.25, 13.), (1, 0.21, 16.), (2, 0.18, 18.)] {
            match row {
                0 => wheel(&mut stage, eye, road),
                1 => skyline(&mut stage, &mut windows, &mut masts, road, big),
                _ => {}
            }
            let mut x = -(row as i32) * 7;
            while x < w {
                n += 1.;
                let across = round(narrow + hash(n, 100.) * 15.);
                let tall = round(big * high * (0.42 + hash(n, 101.) * 0.6));
                let (top, cell) = (road - tall, FAR + row);
                stage.rect(x, top, across, tall, cell);
                match (hash(n, 102.) * 6.) as i32 {
                    0 => stage.rect(x + 3, top - 4, across - 6, 4, cell),
                    1 => (0..across / 2).for_each(|i| stage.rect(x + i, top - i / 2, across - 2 * i, 1, cell)),
                    2 => (0..across / 3).for_each(|i| stage.rect(x + i * 2, top - i, across - i * 2, 1, cell)),
                    3 => {
                        stage.rect(x + across / 2 - 2, top - 5, 4, 5, cell);
                        stage.rect(x + across / 2, top - 17, 1, 13, cell);
                        masts.push((x + across / 2, top - 18));
                    }
                    _ => {}
                }
                let step = 4 + (hash(n, 103.) * 2.) as i32;
                for wy in (top + 4..road - 6).step_by(step as usize + 1) {
                    for wx in (x + 3..x + across - 3).step_by(step as usize) {
                        let who = hash(wx as f64 * 3.1, wy as f64 * 1.7 + n);
                        let light = LIGHTS[(hash(wx as f64, wy as f64 + 9.) * 6.) as usize];
                        windows.push(Window { x: wx, y: wy, w: 2, h: 2, who: who * (1.5 - row as f64 * 0.15), light, cell });
                    }
                }
                x += across + (hash(n, 104.) * 4.) as i32 - 1;
            }
        }

        // The street in front: houses in four colours, some with a roof of tiles.
        let mut x = -5;
        while x < w {
            n += 1.;
            let mut across = 22 + (hash(n, 110.) * 5.) as i32 * 4;
            if x < tower {
                across = across.min(tower - x);
            } else if x < end {
                x = end;
            }
            // Low where the screen is, so what stands behind is seen.
            let storeys = 2 + (hash(n, 111.) * if floor < 180. { 2. } else { 4. }) as i32;
            let (tall, wall) = (storeys * 9 + 5, WALL + (hash(n, 112.) * 4.) as u8 * 2);
            let top = road - tall;
            stage.rect(x, top, across, tall, wall);
            stage.rect(x + across - 3, top, 3, tall, wall + 1);
            if hash(n, 113.) > 0.45 {
                let tiles = TILES + (hash(n, 114.) * 2.) as u8;
                for i in 0..=across / 3 {
                    stage.rect(x - 1 + i, top - i, across + 2 - 2 * i, 1, tiles);
                }
            } else {
                stage.rect(x - 1, top - 2, across + 2, 2, wall + 1);
                stage.rect(x + 4, top - 7, 5, 5, wall + 1);
            }
            for s in 0..storeys {
                for wx in (x + 4..x + across - 5).step_by(7) {
                    let (wy, who) = (top + 4 + s * 9, hash(wx as f64 * 1.3, s as f64 + n));
                    let shop = s == storeys - 1;
                    let light = if shop { 0xffc878 } else { LIGHTS[(hash(wx as f64, n + s as f64) * 6.) as usize] };
                    windows.push(Window { x: wx, y: wy, w: if shop { 5 } else { 3 }, h: 5, who: if shop { who * 0.7 } else { who }, light, cell: GLASS });
                }
            }
            x += across;
        }
        palace(&mut stage, &mut windows, tower + 12, end, road, high);
        for window in windows.iter().filter(|w| w.cell == GLASS) {
            stage.rect(window.x, window.y, window.w, window.h, GLASS);
        }

        let clock = big_ben(&mut stage, tower, road - high, road);
        // Only the masts that nothing was built in front of.
        masts.retain(|(x, y)| (0..w).contains(x) && (FAR..WALL).contains(&stage.back[((y + 1) * w + x) as usize]));

        // The road, its lamps, and a park this side of it.
        stage.rect(0, road, w, h - road, ROAD);
        stage.rect(0, road, w, 1, ROAD + 1);
        for x in (0..w).step_by(9) {
            stage.rect(x, road + 6, 4, 1, ROAD + 1);
        }
        for x in (18..w).step_by(44) {
            stage.rect(x, road - 15, 1, 15, INK);
            stage.rect(x - 1, road - 18, 3, 3, LAMP);
        }
        for x in 0..w {
            for y in road + 12 - (hash(x as f64, 120.) * 2.) as i32..h {
                let v = (y - road - 12) as f64 / 9. + noise(x as f64 / 5., y as f64 / 3.) * 1.4;
                stage.set(x, y, GREEN + (v + dither(x, y) * 0.8 - 0.5).floor().clamp(0., 2.) as u8);
            }
        }
        for i in 0..w / 15 {
            let v = i as f64;
            let (x, r) = (round(v * 15. + hash(v, 121.) * 9.), 4 + (hash(v, 122.) * 4.) as i32);
            for y in -r..=r {
                for px in -r..=r {
                    if (px as f64).hypot(y as f64) < r as f64 * (0.8 + hash((x + px) as f64, y as f64) * 0.3) {
                        let shade = (y - px + r) as f64 / r as f64 + dither(px, y) * 0.8;
                        stage.set(x + px, h - 9 + y, GREEN + shade.floor().clamp(0., 2.) as u8);
                    }
                }
            }
        }
        // Only the windows that nothing was built in front of.
        windows.retain(|v| {
            let seen = |x: i32, y: i32| x >= 0 && x < w && stage.back[(y * w + x) as usize] == v.cell;
            (v.x..v.x + v.w).all(|x| (v.y..v.y + v.h).all(|y| seen(x, y)))
        });
        City { clouds: Bank::new(w, road, (66., 17.), 31.2, |v| 0.42 - 0.3 * smooth(0.2, 0.7, v)), stage, windows, clock, masts, eye, road }
    }
}

/// The London Eye without its capsules: they turn.
fn wheel(stage: &mut Stage, (cx, cy, r): (i32, i32, i32), road: i32) {
    let size = r as f64;
    for y in -r..=r {
        for x in -r..=r {
            let d = (x as f64).hypot(y as f64);
            let part = (y as f64).atan2(x as f64) / std::f64::consts::TAU * 16.;
            if (size - 0.9..size + 0.4).contains(&d) || (size - 3.6..size - 2.8).contains(&d) {
                stage.set(cx + x, cy + y, WHEEL);
            } else if d < size && (part - part.round()).abs() * d < 1.2 {
                stage.set(cx + x, cy + y, WHEEL + 1);
            }
        }
    }
    // It stands on two legs that meet at the hub.
    for y in cy..road {
        let out = round((y - cy) as f64 * 0.3);
        stage.rect(cx - out, y, 2, 1, WHEEL);
        stage.rect(cx + out, y, 2, 1, WHEEL);
    }
    stage.rect(cx - 1, cy - 1, 4, 3, WHEEL);
}

/// The outlines of the City and of the Shard, as they stand from the west. `big` is what heights are a part of.
fn skyline(stage: &mut Stage, windows: &mut Vec<Window>, masts: &mut Vec<(i32, i32)>, road: i32, big: f64) {
    let wide = stage.canvas.width as f64;
    // Each: where, how high, half its width, and how much of that is left and right of its middle at `v`, from 0 at the top to 1.
    type Side = fn(f64) -> (f64, f64);
    let gherkin: Side = |v| {
        let half = if v < 0.62 { (1. - (1. - v / 0.62).powi(2)).sqrt() } else { 1. - 0.18 * ((v - 0.62) / 0.38).powi(2) };
        (half, half)
    };
    let leadenhall: Side = |v| (1., mix(0.1, 1., v));
    let walkie: Side = |v| {
        let half = mix(1., 0.62, smooth(0., 0.7, v)) - 0.5 * (1. - v / 0.06).max(0.).powi(2);
        (half, half)
    };
    let shard: Side = |v| (0.06 + 0.94 * v, 0.02 + 0.98 * v);
    for (i, (place, high, half, side)) in
        [(0.668, 0.3, 0.034, gherkin), (0.74, 0.36, 0.034, leadenhall), (0.825, 0.32, 0.046, walkie), (0.925, 0.48, 0.055, shard)].into_iter().enumerate()
    {
        let (cx, tall, half) = (round(wide * place), round(big * high), (big * half).min(wide * 0.034));
        for y in 0..tall {
            let (left, right) = side(y as f64 / tall as f64);
            let (left, right) = (round(left * half), round(right * half));
            for x in -left..=right {
                // The spiral of the Gherkin, the bright side of the Shard, and the fins of the Walkie-Talkie.
                let pale = match i {
                    0 => (x + y).rem_euclid(7) == 0 || (x - y).rem_euclid(7) == 0,
                    1 => x == -left + 2,
                    2 => x.rem_euclid(5) == 0,
                    _ => x < -left / 3,
                };
                stage.set(cx + x, road - tall + y, FAR + !pale as u8);
            }
        }
        // The glass at the top of the Shard does not close.
        if i == 3 {
            stage.rect(cx + 1, road - tall - 4, 1, 5, FAR + 1);
            stage.rect(cx - 1, road - tall - 2, 1, 4, FAR);
            masts.push((cx, road - tall - 4));
        }
        for wy in (road - tall + 5..road - 6).step_by(5) {
            for wx in (cx - round(half) / 5 * 5 + 2..cx + round(half)).step_by(5) {
                let light = LIGHTS[(hash(wx as f64, wy as f64 + 9.) * 6.) as usize];
                windows.push(Window { x: wx, y: wy, w: 2, h: 1, who: hash(wx as f64 * 3.1, wy as f64 * 1.7) * 1.2, light, cell: FAR + 1 });
            }
        }
    }

    // St Paul's: cross, lantern, dome, the drum with its columns, and a tower at the west.
    let (cx, unit) = (round(wide * 0.532), (big * 0.0125).max(2.4));
    let foot = road - round(big * 0.17);
    let row = |v: f64| foot - round(v * unit);
    stage.rect(cx, row(10.4), 1, 4, FAR + 2);
    stage.rect(cx - 1, row(10.4) + 1, 3, 1, FAR + 2);
    stage.rect(cx - 1, row(9.4), 3, row(7.4) - row(9.4), FAR + 2);
    for y in row(7.6)..road {
        let v = (foot - y) as f64 / unit;
        let half = match v {
            v if v > 4. => 3.3 * (1. - ((v - 4.) / 3.7).powi(2)).max(0.).sqrt(),
            v if v > 3.4 => 3.6,
            v if v > 1. => 3.9,
            _ => 4.6,
        };
        let half = round(half * unit);
        for x in -half..=half {
            stage.set(cx + x, y, FAR + 2 - ((1.4..3.).contains(&v) && x.rem_euclid(3) == 1) as u8);
        }
    }
}

/// The Palace of Westminster from `left` to `right`: bays with a pinnacle on each, a pavilion at the end, the central spire behind.
fn palace(stage: &mut Stage, windows: &mut Vec<Window>, left: i32, right: i32, road: i32, high: i32) {
    let top = road - 31;
    let (cx, peak) = (left + (right - left) * 2 / 5, road - (high * 55 / 100).min(112));
    for y in peak..top {
        let v = (y - peak) as f64 / (top - peak) as f64;
        let half = if v < 0.55 { round(v * 5.) } else { 5 };
        stage.rect(cx - half, y, half * 2 + 1, 1, STONE + 1);
        if v > 0.6 {
            stage.set(cx - 2, y, DARK);
            stage.set(cx + 2, y, DARK);
        }
    }
    for x in [cx - 6, cx + 6] {
        stage.rect(x, peak + (top - peak) / 2, 1, top - peak, STONE + 1);
    }
    for y in 0..6 {
        stage.rect(left, top - y, right - left - y / 2, 1, ROOF);
    }
    let pavilion = right - if right - left < 100 { 16 } else { 24 };
    stage.rect(left, top, right - left, road - top, STONE);
    stage.rect(pavilion, top - 11, right - pavilion, 11, STONE);
    for (x, last) in (left..=right).step_by(8).map(|x| (x, x == right)) {
        let tip = if x >= pavilion { top - 18 } else { top - 7 };
        stage.rect(x - 1, tip + 4, 2, road - tip - 4, STONE + last as u8);
        stage.rect(x, tip + 4, 1, road - tip - 4, STONE + 1);
        stage.rect(x, tip, 1, 4, STONE + 1);
        stage.set(x, tip - 1, GOLD);
        if last {
            continue;
        }
        let floors: &[i32] = if x >= pavilion { &[-8, 4, 13, 22] } else { &[4, 13, 22] };
        for y in floors {
            stage.rect(x + 1, top + y - 2, 6, 1, STONE + 1);
            stage.set(x + 3, top + y - 1, DARK);
            for wx in [x + 2, x + 4] {
                let who = hash(wx as f64 * 1.3, *y as f64 + 70.);
                windows.push(Window { x: wx, y: top + y, w: 1 + (wx == x + 4) as i32, h: 6, who, light: LIGHTS[(who * 97.) as usize % 3], cell: GLASS });
            }
        }
    }
    stage.rect(right - 1, top - 11, 1, road - top + 11, STONE + 1);
}

/// The Elizabeth Tower, its tip at `top`, and where the middle of its clock is.
fn big_ben(stage: &mut Stage, cx: i32, top: i32, road: i32) -> (i32, i32) {
    // The shaft: panels between two buttresses, in storeys.
    let shaft = top + HEAD;
    stage.rect(cx - 12, shaft, 25, road - shaft, STONE);
    for y in shaft..road {
        let band = (y - shaft) % 25;
        for x in -8..=8i32 {
            // A panel ends in a point.
            if band > 3 && x.rem_euclid(3) != 1 && (band > 4 || x.rem_euclid(3) == 0) {
                stage.set(cx + x, y, if x.rem_euclid(3) == 0 { DARK } else { STONE + 1 });
            }
        }
        stage.set(cx - 10, y, STONE + 1);
        stage.rect(cx + 9, y, 4, 1, STONE + 1);
        if band == 0 {
            stage.rect(cx - 13, y, 27, 2, STONE + 1);
        }
    }
    stage.rect(cx - 4, road - 12, 9, 12, INK);

    // The stage of the clock, on a row of arches, and the belfry above it.
    stage.rect(cx - 14, top + 62, 29, 24, STONE);
    stage.rect(cx + 12, top + 62, 3, 24, STONE + 1);
    stage.rect(cx - 13, top + 86, 27, 6, STONE);
    stage.rect(cx - 14, top + 85, 29, 1, STONE + 1);
    stage.rect(cx - 12, top + 55, 25, 6, STONE);
    for x in (-10..=10).step_by(4) {
        stage.rect(cx + x - 1, top + 88, 2, 3, DARK);
        stage.rect(cx + x - 1, top + 56, 3, 5, BELFRY);
    }
    stage.rect(cx - 14, top + 61, 29, 1, GOLD);
    stage.rect(cx - 13, top + 54, 27, 1, GOLD);
    for x in [-14, 14] {
        stage.rect(cx + x, top + 55, 1, 7, STONE + 1);
        stage.rect(cx + x, top + 52, 1, 3, GOLD);
    }

    // Two roofs, with a lantern of open arches between them.
    for y in 0..13 {
        let half = 6 + round(6. * (y as f64 / 12.).powf(1.4));
        stage.rect(cx - half, top + 41 + y, half * 2 + 1, 1, ROOF);
        if y % 4 == 2 {
            (-half + 2..half - 1).filter(|x| (x + y).rem_euclid(4) == 0).for_each(|x| stage.set(cx + x, top + 41 + y, GOLD));
        }
    }
    stage.rect(cx - 6, top + 33, 13, 8, STONE);
    for x in [-4, -1, 2] {
        stage.rect(cx + x, top + 34, 2, 6, BELFRY);
    }
    stage.rect(cx + 6, top + 33, 1, 8, STONE + 1);
    stage.rect(cx - 7, top + 31, 15, 2, ROOF);
    stage.rect(cx - 7, top + 33, 15, 1, GOLD);
    for x in [-7, 7] {
        stage.rect(cx + x, top + 27, 1, 4, GOLD);
    }
    for y in 0..23 {
        let half = round(6. * (y as f64 / 22.).powf(1.2));
        stage.rect(cx - half, top + 8 + y, half * 2 + 1, 1, ROOF);
    }
    for (x, y) in [(0, 19), (-2, 24), (2, 24)] {
        stage.set(cx + x, top + y, GOLD);
    }
    stage.rect(cx, top, 1, 8, GOLD);
    stage.rect(cx - 1, top + 3, 3, 1, GOLD);

    // The face, in its gilded square.
    let cy = top + 73;
    stage.rect(cx - 11, cy - 10, 22, 21, GOLD);
    for y in -10i32..=10 {
        for x in -11i32..=11 {
            let d = (x as f64).hypot(y as f64);
            if d < 9.4 {
                let mark = (7.0..8.2).contains(&d) && (x == 0 || y == 0);
                stage.set(cx + x, cy + y, if d > 8.2 || mark { INK } else { FACE });
            } else if x.abs() < 11 && y.abs() < 10 {
                stage.set(cx + x, cy + y, if (x + y) % 2 == 0 { GOLD } else { DARK });
            }
        }
    }
    (cx, cy)
}

/// How many are up and at home, from 0 to 1.
fn awake(h: f64) -> f64 {
    0.12 + 0.5 * smooth(5.6, 7., h) * (1. - smooth(7.6, 9., h)) + 0.68 * smooth(17., 19.8, h) - 0.62 * smooth(22., 24., h) + 0.06 * (1. - smooth(0., 2., h))
}

impl Scene for City {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        self.stage.canvas.sun_and_moon(&self.stage.back, self.stage.horizon, 0.72, h, self.stage.night);
        self.stage.meteor();
        self.clouds.draw(&mut self.stage, 0.8);
        let Stage { canvas, back, lut, now, night, lamps, horizon, .. } = &mut self.stage;
        let (now, night, lamps, wide) = (*now, *night, *lamps, canvas.width as f64);
        if night < 0.1 {
            canvas.birds(back, *horizon - 120, now, lut[INK as usize]);
        }

        let up = awake(h);
        for window in &self.windows {
            // By day a light does not show; each goes on and off at a time of its own.
            if window.who < up && lamps + window.who > 0.75 {
                let light = pack(mix3([200., 200., 190.], hex(window.light), lamps.max(0.5)));
                for y in 0..window.h {
                    for x in 0..window.w {
                        canvas.put((window.x + x) as f64, (window.y + y) as f64, light);
                    }
                }
            }
        }
        for (i, (x, y)) in self.masts.iter().enumerate() {
            let on = (now * 0.7 + i as f64 * 0.37) % 1. < 0.4;
            if on {
                canvas.glow(*x as f64, *y as f64, 4, [255., 40., 40.], 0.9 * lamps);
            }
        }

        // The hands of the clock, and its light.
        let (cx, cy) = self.clock;
        for (turn, long) in [(h / 12., 4.2), (h.fract(), 6.6)] {
            let (dx, dy) = ((turn * std::f64::consts::TAU).sin(), -(turn * std::f64::consts::TAU).cos());
            for d in 0..=round(long * 2.) {
                canvas.put(cx as f64 + dx * d as f64 / 2., cy as f64 + dy * d as f64 / 2., lut[INK as usize]);
            }
        }
        canvas.glow(cx as f64, cy as f64, 26, [255., 210., 120.], 0.22 * lamps);
        canvas.glow(cx as f64, (cy - 36) as f64, 14, [255., 200., 100.], 0.3 * lamps);

        // The capsules of the Eye go round, slowly, behind the houses.
        let (ex, ey, r) = self.eye;
        for i in 0..16 {
            let turn = (i as f64 + now / 14.) / 16. * std::f64::consts::TAU;
            let (x, y) = (ex + round(turn.cos() * (r as f64 + 1.6)), ey + round(turn.sin() * (r as f64 + 1.6)));
            for (x, y) in [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)] {
                let at = (y * canvas.width + x) as usize;
                if x >= 0 && x < canvas.width && y >= 0 && (is_sky(back, at) || back[at] >= WHEEL) {
                    canvas.pixels[at] = lut[WHEEL as usize];
                }
            }
        }

        // Buses, black cabs and cars, on the left as they drive here: fewer by night. A lane has one speed, so none meets another.
        let traffic = if (1. ..6.).contains(&h) { 3 } else { 10 };
        for i in (0..traffic).step_by(2).chain((1..traffic).step_by(2)) {
            let n = i as f64;
            let right = i % 2 == 0;
            let (speed, gap) = (if right { 15. } else { 18. }, (wide + 60.) / 5.);
            let way = (((i / 2) as f64 + hash(n, 131.) * 0.4) * gap + now * speed) % (wide + 60.) - 30.;
            let (x, y) = (round(if right { way } else { wide - way }), self.road + if right { 6 } else { 11 });
            let (rows, body): (&[&str], u32) = match i {
                0 | 5 | 6 => (&BUS, 0xd42c28),
                1 | 4 | 9 => (&CAB, 0x26242c),
                _ => (&CAR, [0xe8e0d0, 0x3c6c9c, 0xe8b040, 0x4c8c6c][i % 4]),
            };
            let long = rows[0].len() as i32;
            let dim = |c: u32| hex(c).map(|c| c * mix(1., 0.55, lamps));
            let inside = pack(mix3(hex(0x7898a8), [255., 214., 140.], lamps));
            for (row, dy) in rows.iter().zip(y - rows.len() as i32..) {
                for (c, dx) in row.bytes().zip(0..) {
                    let colour = match c {
                        b'r' => pack(dim(body)),
                        b'd' => pack(dim(body).map(|c| c * 0.7)),
                        b'c' => pack(dim(0xf0e0c0)),
                        b'g' if long > 12 => inside,
                        b'g' => lut[GLASS as usize],
                        b'k' => lut[INK as usize],
                        b'y' => pack([255., 200., 90.]),
                        _ => continue,
                    };
                    canvas.put((if right { x + dx } else { x + long - 1 - dx }) as f64, dy as f64, colour);
                }
            }
            let (front, rear) = if right { (x + long + 5, x) } else { (x - 6, x + long - 1) };
            canvas.glow(front as f64, (y - 3) as f64, 8, [255., 230., 160.], 0.5 * lamps);
            canvas.glow(rear as f64, (y - 3) as f64, 3, [255., 40., 30.], 0.8 * lamps);
        }
        for x in (18..canvas.width).step_by(44) {
            canvas.glow(x as f64, (self.road - 16) as f64, 15, [255., 190., 90.], 0.42 * lamps);
        }

        // An aeroplane, far up.
        let x = (now * 6.) % (wide + 300.) - 40.;
        let y = canvas.height as f64 * 0.16 - x * 0.03;
        canvas.put_in_sky(back, x, y, lut[CLOUD as usize + 4]);
        if (now * 1.4) % 1. < 0.3 {
            canvas.put_in_sky(back, x + 1., y, pack([255., 70., 60.]));
        }
    }
}
