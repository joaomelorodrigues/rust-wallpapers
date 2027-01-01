//! The Buster Sword in the church of the Sector 5 slums. After Final Fantasy VII; drawn from scratch.

use crate::art::*;
use crate::stage::*;
use std::f64::consts::PI;

const NIGHT: Key = Key {
    hour: 0., sky: [0x0a1630, 0x122448, 0x1c3862, 0x2a507e, 0x386894], far: 0x243c5e, near: 0x060a16,
    cloud: [0; 2], light: [0.22, 0.31, 0.5],
};
const NOON: Key = Key {
    hour: 9.5, sky: [0x5aa0e0, 0x7cbcf0, 0xa4d4f8, 0xc8e8fc, 0xf0fafc], far: 0xc4b494, near: 0x1c1410,
    cloud: [0; 2], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key { hour: 7., sky: [0x7088c8, 0xb098c8, 0xf0a8a8, 0xffc898, 0xffe4b4], far: 0xc89080, near: 0x1a1018, light: [0.92, 0.74, 0.7], ..NIGHT },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key { hour: 18.2, sky: [0xe08850, 0xf8a048, 0xffb84c, 0xffcc60, 0xffe088], far: 0xd08040, near: 0x1c0c0a, light: [1.04, 0.72, 0.46], ..NIGHT },
    Key { hour: 19.8, sky: [0x443c74, 0x6c4c84, 0xa05c84, 0xb07088, 0xe89080], far: 0x68486c, near: 0x100a18, light: [0.54, 0.44, 0.56], ..NIGHT },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];

const PAINTS: [Paint; 53] = [
    // The wall at the far side, brick and stone, from light to dark.
    Paint::Lit(0xc8a878, 0.2), Paint::Lit(0xa08058, 0.17), Paint::Lit(0x7a5e44, 0.14), Paint::Lit(0x564236, 0.11), Paint::Lit(0x3a2e2c, 0.08),
    // What frames its windows.
    Paint::Lit(0xf4c88c, 0.08), Paint::Lit(0xc48850, 0.08), Paint::Lit(0x7c5034, 0.06),
    // Columns and what fell from them.
    Paint::Lit(0xd8c8a4, 0.02), Paint::Lit(0xa49478, 0.02), Paint::Lit(0x746656, 0.02), Paint::Lit(0x4a4040, 0.02), Paint::Lit(0x2a242a, 0.02),
    // Floor boards.
    Paint::Lit(0xe4c090, 0.), Paint::Lit(0xb48c60, 0.), Paint::Lit(0x866244, 0.), Paint::Lit(0x5a4034, 0.), Paint::Lit(0x34262a, 0.),
    // Pews.
    Paint::Lit(0xb06040, 0.02), Paint::Lit(0x783828, 0.02), Paint::Lit(0x46201e, 0.02),
    // Timbers of the roof.
    Paint::Lit(0x5c4438, 0.04), Paint::Lit(0x38282a, 0.03), Paint::Lit(0x1e161e, 0.),
    // Leaves, and the earth under them.
    Paint::Lit(0xc8dc78, 0.), Paint::Lit(0x88b04c, 0.), Paint::Lit(0x54803c, 0.), Paint::Lit(0x305434, 0.), Paint::Lit(0x1c3028, 0.), Paint::Lit(0x2a1c1c, 0.),
    // Lilies, white and yellow, and what is in them.
    Paint::Lamp(0xffffff, 0xb0cce8), Paint::Lamp(0xe8e4d4, 0x7c9cc8), Paint::Lamp(0xb0ac98, 0x506890),
    Paint::Lamp(0xfff08c, 0xc8d4b8), Paint::Lamp(0xf4cc4c, 0x909c8c), Paint::Lamp(0xb48428, 0x5a6868), Paint::Lamp(0xf0983c, 0xa8a080),
    // The sword: its cutting edge, the flat of it, what is cut in that, the guard, and the grip.
    Paint::Lamp(0xffffff, 0xdcf0ff), Paint::Lamp(0xd4e0e4, 0xa0c4e4), Paint::Lamp(0x98a8b0, 0x6c90b4),
    Paint::Lamp(0x64747e, 0x426082), Paint::Lamp(0x444f5a, 0x2c4060), Paint::Lamp(0x2e3640, 0x1e2c46), Paint::Lamp(0x141a22, 0x0e1628),
    Paint::Lamp(0xf8f0d8, 0xc4d8ec), Paint::Lamp(0xc0b8a0, 0x809cb8), Paint::Lamp(0x706858, 0x485c78),
    Paint::Lamp(0xb06c50, 0x7c6c88), Paint::Lamp(0x743830, 0x4c4460), Paint::Lamp(0x3c1c20, 0x282438),
    Paint::Lamp(0x2c6c48, 0x60ffa0),
    // Lead between the panes, and the dark.
    Paint::Lit(0x2c2428, 0.04), Paint::Lit(0x141016, 0.),
];
const WALL: u8 = PAINT;
const TRIM: u8 = PAINT + 5;
const STONE: u8 = PAINT + 8;
const BOARD: u8 = PAINT + 13;
const PEW: u8 = PAINT + 18;
const TIMBER: u8 = PAINT + 21;
const LEAF: u8 = PAINT + 24;
const EARTH: u8 = PAINT + 29;
const WHITE: u8 = PAINT + 30;
const YELLOW: u8 = PAINT + 33;
const THROAT: u8 = PAINT + 36;
const EDGE: u8 = PAINT + 37;
const STEEL: u8 = PAINT + 40;
const CUT: u8 = PAINT + 43;
const GUARD: u8 = PAINT + 44;
const GRIP: u8 = PAINT + 47;
const MATERIA: u8 = PAINT + 50;
const LEAD: u8 = PAINT + 51;
const DARK: u8 = PAINT + 52;

/// A white bird that crosses the hole in the roof: wings up, then down.
const DOVE: [&[&str]; 2] = [&["#...#", ".###.", "#####", "..#.."], &["#####", ".###.", "#.#.#", "..#.."]];

/// Glass: cream, yellow, pink, red, green and blue. The sky of the hour shines through it.
const GLASS: [Rgb; 6] = [[1.05, 1., 0.84], [1.08, 0.88, 0.4], [1.06, 0.6, 0.72], [0.9, 0.3, 0.46], [0.5, 0.86, 0.52], [0.44, 0.7, 0.98]];

// The sword is measured from its models in the games: the edge at 0, the back at 265, and from the
// pommel at 0 down to the point at 1762. What comes later covers what came before.
const SWORD: [(u8, Shape); 17] = [
    // The flat, dark towards the back.
    (STEEL + 1, &[(80., 470.), (265., 470.), (265., 1762.), (97., 1544.)]),
    (STEEL + 2, &[(196., 470.), (265., 470.), (265., 1762.), (236., 1724.), (222., 1200.)]),
    (STEEL, &[(80., 1010.), (190., 860.), (206., 960.), (90., 1130.)]),
    (STEEL, &[(86., 1190.), (212., 1010.), (214., 1040.), (90., 1236.)]),
    // The cutting edge, and the slant at the end.
    (EDGE + 1, &[(0., 470.), (82., 470.), (97., 1544.), (0., 1556.)]),
    (EDGE, &[(0., 470.), (44., 470.), (52., 1550.), (0., 1556.)]),
    (EDGE + 2, &[(70., 470.), (84., 470.), (99., 1544.), (86., 1546.)]),
    (EDGE + 1, &[(0., 1556.), (97., 1544.), (265., 1762.)]),
    // The guard, a heavy bar with a lip under it.
    (GUARD + 1, &[(-18., 408.), (283., 408.), (283., 476.), (-18., 476.)]),
    (GUARD, &[(-18., 408.), (283., 408.), (283., 420.), (-18., 420.)]),
    (GUARD + 2, &[(-24., 466.), (289., 466.), (289., 486.), (-24., 486.)]),
    // Its collar, the grip and the pommel.
    (GUARD + 1, &[(114., 372.), (152., 372.), (170., 408.), (96., 408.)]),
    (GRIP + 1, &[(111., 26.), (155., 26.), (155., 378.), (111., 378.)]),
    (GRIP, &[(111., 26.), (124., 26.), (124., 378.), (111., 378.)]),
    (GRIP + 2, &[(143., 26.), (155., 26.), (155., 378.), (143., 378.)]),
    (GUARD + 1, &[(106., 6.), (114., 0.), (152., 0.), (160., 6.), (160., 34.), (106., 34.)]),
    (GUARD, &[(106., 6.), (114., 0.), (134., 0.), (134., 34.), (106., 34.)]),
];
/// What is cut in the flat, under the holes.
const LINES: [Shape; 3] = [
    &[(90., 700.), (150., 700.), (190., 744.), (265., 744.)],
    &[(92., 800.), (180., 890.), (265., 890.)],
    &[(200., 486.), (200., 744.)],
];
const HOLES: [f64; 2] = [520., 604.];
/// How deep it stands, and how far it leans.
const SUNK: f64 = 1668.;
const LEAN: f64 = 0.105;

/// The colour number at a point of the sword; 0 is none.
fn sword(x: f64, y: f64, pixel: f64) -> u8 {
    for hole in HOLES {
        let d = (x - 136.).hypot(y - hole);
        if d < 32. {
            return if d < 20. { MATERIA } else { CUT };
        }
    }
    // Five rivets.
    if (y - 442.).abs() < 14. && (0..5).any(|i| (x - 14. - i as f64 * 59.).abs() < 14.) {
        return GUARD + 2;
    }
    if y > 486. && LINES.iter().any(|line| near(line, x, y) < pixel * 0.55) {
        return STEEL + 2;
    }
    // Leather goes round the grip.
    if (40. ..370.).contains(&y) && (x - 133.).abs() < 22. && (y + x * 0.7) % 44. < 13. {
        return GRIP + 2;
    }
    SWORD.iter().rev().find(|(_, shape)| inside(shape, x, y)).map_or(0, |part| part.0)
}
fn near(line: Shape, x: f64, y: f64) -> f64 {
    let to = |p: &[(f64, f64)]| {
        let ((ax, ay), (bx, by)) = (p[0], p[1]);
        let k = clamp(((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / ((bx - ax).powi(2) + (by - ay).powi(2)));
        (x - mix(ax, bx, k)).hypot(y - mix(ay, by, k))
    };
    line.windows(2).map(to).fold(f64::MAX, f64::min)
}

/// Lilies from far to near: 1 to 3 is the petal from light to shade, o its throat, g green.
type Sprite = &'static [&'static str];
const LILIES: [[Sprite; 2]; 4] = [
    [&["1.1", "122", ".g."], &["11.", "132", ".g."]],
    [&["1.1.1", "11o12", ".122.", "..g.."], &[".11..", "11o11", "21122", "..3g."]],
    [&["1..1..1", "11.1.12", ".11o122", "..1122.", "...23..", "...g..."], &["..11...", "11.1.11", ".11o11.", ".21o122", "21.1.22", "...2g..", "....g.."]],
    [
        &["1...1...1", "11..1..12", "111.1.112", ".111o1122", "..11o122.", "...1122..", "....23...", "....g....", "....g...."],
        &["...11....", "1..11..11", "111.1.112", ".111o112.", "..1ooo1..", ".112o1122", "112.1..22", "2..12..g.", "...2..gg.", ".....g..."],
    ],
];

struct Lily {
    x: f64,
    foot: f64,
    tall: f64,
    sprite: Sprite,
    petal: u8,
}

pub struct Church {
    stage: Stage,
    glass: Vec<(usize, u8)>,
    /// Light through the windows on the floor: which pixel, what glass, how bright, and in the morning or not.
    pools: Vec<(usize, u8, f64, bool)>,
    /// The light from the roof: which pixel, how bright, and in which shaft.
    shafts: Vec<(usize, f64, usize)>,
    lilies: Vec<Lily>,
    sword: Vec<(i32, i32, u8)>,
    foot: (i32, i32),
    tall: f64,
    floor: f64,
}

/// A step of `of` shades, 0 the first and lightest.
fn shade(v: f64, of: u8, x: i32, y: i32) -> u8 {
    (v * of as f64 + dither(x, y) - 0.5).floor().clamp(0., of as f64 - 1.) as u8
}
/// How far to either side a round arch is open, `down` rows under its spring; none above it.
fn arch(half: f64, down: f64) -> Option<f64> {
    if down >= 0. { Some(half) } else if -down < half { Some((half * half - down * down).sqrt()) } else { None }
}

struct Window {
    x: f64,
    top: f64,
    sill: f64,
    half: f64,
}

impl Window {
    /// The glass at a place, counted from the middle and the top; `None` is lead.
    fn pane(&self, x: f64, y: f64, line: f64) -> Option<u8> {
        let (u, half) = (x.abs(), self.half);
        let spring = half;
        let ring = x.hypot(y - spring * 0.95);
        // A round light at the top with a flower in it, and tall panes under it.
        if y < spring * 1.75 {
            if (ring - half * 0.56).abs() < line * 0.6 {
                return None;
            }
            if ring < half * 0.56 {
                return Some(if u < half * 0.16 { 3 } else if y < spring { 2 } else { 0 });
            }
            return Some(if y < spring * 0.8 { 5 } else { 4 });
        }
        if u < line * 0.5 || (u - half * 0.68).abs() < line * 0.5 {
            return None;
        }
        let step = half * 0.8;
        let (row, part) = (((y - spring * 1.75) / step).floor(), (y - spring * 1.75) % step);
        if part < line {
            return None;
        }
        if u > half * 0.68 {
            return Some(if row as i32 % 2 == 0 { 4 } else { 1 });
        }
        Some([0, 1, 0, 2][(hash(row, x.signum() + self.x.abs().floor()) * 4.) as usize & 3])
    }

    fn draw(&self, stage: &mut Stage, glass: &mut Vec<(usize, u8)>, k: f64) {
        let frame = (4.5 * k).max(2.);
        let w = stage.canvas.width;
        let wide = self.half + frame;
        for y in round(self.top - frame)..=round(self.sill + frame) {
            for x in round(self.x - wide)..=round(self.x + wide) {
                let (dx, dy) = (x as f64 - self.x, y as f64 - self.top);
                let down = dy - self.half;
                if arch(wide, down).is_none_or(|half| dx.abs() > half) {
                    continue;
                }
                if arch(self.half, down).is_some_and(|half| dx.abs() <= half) && y as f64 <= self.sill {
                    match self.pane(dx, dy, 1.) {
                        Some(c) if x >= 0 && x < w && y >= 0 => glass.push(((y * w + x) as usize, c)),
                        _ => stage.set(x, y, LEAD),
                    }
                    continue;
                }
                // Light from the glass on what is under it, the stones of the arch, and shade outside.
                let out = if down < 0. { dx.hypot(down) } else { dx.abs() } - self.half;
                let joint = if down < 0. { (down.atan2(dx) * 7. / PI + 20.).fract() < 0.14 } else { false };
                let sill = y as f64 > self.sill;
                let cell = if sill { (y as f64 - self.sill > frame * 0.55) as u8 * 2 } else if joint { 2 } else if out < frame * 0.5 { 0 } else { 1 };
                stage.set(x, y, TRIM + cell);
            }
        }
    }
}

/// A thing between two points, `wide` across, light on its upper side.
fn plank(stage: &mut Stage, (x0, y0): (f64, f64), (x1, y1): (f64, f64), wide: f64, cells: [u8; 3]) {
    let long = (x1 - x0).hypot(y1 - y0).max(1.);
    let (dx, dy) = ((x1 - x0) / long, (y1 - y0) / long);
    let r = wide / 2. + 1.;
    for y in round(y0.min(y1) - r)..=round(y0.max(y1) + r) {
        for x in round(x0.min(x1) - r)..=round(x0.max(x1) + r) {
            let (px, py) = (x as f64 - x0, y as f64 - y0);
            let (along, across) = (px * dx + py * dy, (py * dx - px * dy) * if dx < 0. { -1. } else { 1. });
            // Broken, not sawn.
            let end = long - hash((across + 20.).floor(), long) * wide * 0.7;
            if along >= 0. && along <= end && across.abs() <= wide / 2. {
                let v = (across / wide + 0.5) * 3.;
                stage.set(x, y, cells[(v as usize).min(2)]);
            }
        }
    }
}

/// A piece of stone that lies where it fell.
fn rock(stage: &mut Stage, x: f64, y: f64, r: f64, seed: f64, cell: u8) {
    for j in -round(r * 0.7)..=round(r * 0.5) {
        for i in -round(r * 1.3)..=round(r * 1.3) {
            let (px, py) = (i as f64 / r, j as f64 / r);
            // Its corners are cut at two slants of its own.
            let cut = px * (hash(seed, 1.) - 0.5) + py;
            if cut < -0.5 || px + py * 0.7 < -0.9 || px * (0.8 + hash(seed, 2.) * 0.4) - py * 0.8 > 1. {
                continue;
            }
            let v = if cut < -0.22 { 0.12 } else if px < 0.2 { 0.42 } else { 0.72 };
            stage.set(round(x) + i, round(y) + j, cell + shade(v + (noise(i as f64 / 3., j as f64 / 2. + seed) - 0.5) * 0.2, 4, i, j));
        }
    }
}

/// The altar, close by in the dark, and the stand for candles on it, `size` from the place it is measured in.
fn candles(stage: &mut Stage, x: f64, foot: f64, size: f64) {
    // Half as wide as it is at each height, from the cup at its top down.
    const STAND: [(f64, f64); 16] = [
        (0., 50.), (18., 46.), (70., 28.), (76., 56.), (90., 54.), (94., 18.), (140., 24.), (170., 34.), (190., 18.),
        (250., 32.), (290., 38.), (310., 22.), (370., 32.), (410., 58.), (440., 104.), (460., 100.),
    ];
    for y in round(foot + 4. * size)..stage.canvas.height {
        let lip = y as f64 - foot < 60. * size;
        let half = if lip { 190. } else { 150. } * size;
        for px in round(x - half)..=round(x + half) {
            let panel = !lip && y as f64 - foot > 90. * size && ((px as f64 - x) / size + 150.) % 100. > 16.;
            stage.set(px, y, if y == round(foot + 4. * size) { TIMBER } else if lip { TIMBER + 1 } else if panel { DARK } else { TIMBER + 2 });
        }
    }
    for y in 0..=round(460. * size) {
        let v = y as f64 / size;
        for i in -round(170. * size)..=round(170. * size) {
            let u = i as f64 / size;
            let at = STAND.windows(2).find(|p| v <= p[1].0).map_or(0., |p| mix(p[0].1, p[1].1, (v - p[0].0) / (p[1].0 - p[0].0)));
            let cup = |v: f64| if (70. ..160.).contains(&v) { 50. - (v - 70.) * 0.26 } else { 0. };
            let tray = (154. ..168.).contains(&v) && u.abs() < 160.;
            let arm = v > 164. && ((u.abs() - 62.).hypot(v - 170.) - 58.).abs() < 9.;
            let side = u.abs() - 106.;
            if u.abs() < at || tray || arm || side.abs() < cup(v) {
                // Only its right side has any light.
                let lit = (u > 0. && (0. ..9.).contains(&(at - u))) || (side > 0. && (0. ..9.).contains(&(cup(v) - side))) || (v < 3. || (tray && v < 158.));
                stage.set(round(x) + i, round(foot - 460. * size) + y, if lit { TIMBER } else { DARK });
            }
        }
    }
}

impl Church {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        let (cx, k) = ((w / 2) as f64, floor / 294.);
        // The nave between the first two columns, narrower on a narrow screen; the aisles go on to both ends.
        let nave = (floor * 0.43).min(wide * 0.415);
        let bay = floor * 0.37;
        let mut stage = Stage::new(w, h, round(floor * 0.3), &KEYS, &PAINTS);
        let mut glass = vec![];

        let tall = floor * 0.53;
        let foot = (round(cx - tall * LEAN * 0.45), round(floor * 0.845));
        let stand = foot.1 as f64;
        let base = floor * 0.67;
        let sun = |x: f64, y: f64| (1. - ((x - cx + floor * 0.03) / floor / 0.42).hypot((y - floor * 0.5) / floor / 0.62)).max(0.);

        // The wall, in courses of brick.
        let course = (6. * k).max(3.);
        // Bricks fell out of it on either side of the rose window, whole ones.
        let top = |x: f64| {
            let off = ((x - cx) / course).floor() * course / nave;
            let gone = |at: f64, half: f64| (1. - ((off - at) / half).abs()).max(0.);
            let down = 0.04 + gone(-0.38, 0.32) * 0.14 + gone(0.4, 0.24) * 0.08 + hash((off * 50.).floor(), 4.) * 0.03;
            if off.abs() > 1. { 0. } else { (down * floor / course).round() * course }
        };
        for x in 0..w {
            for y in round(top(x as f64)).max(0)..round(base) {
                let (px, py) = (x as f64, y as f64);
                let row = (py / course).floor();
                let long = course * 2.6;
                let along = (px - cx) / long + (row % 2.) * 0.5 + 400.;
                let joint = py - row * course < 1. || along.fract() * long < 1.;
                let v = 0.8 - sun(px, py) * 0.85 + (hash(along.floor(), row) - 0.5) * 0.16 + (fractal(px / 40., py / 30.) - 0.5) * 0.3 + if joint { 0.13 } else { 0. };
                stage.set(x, y, WALL + shade(v, 5, x, y));
            }
        }
        // Two ledges along it.
        let bays = ((wide * 0.5 - nave) / bay).ceil().max(0.) as i32 + 1;
        let ledge = |stage: &mut Stage, y: f64| {
            for x in 0..w {
                let lit = 0.45 - sun(x as f64, y) * 0.6;
                for (j, v) in [(0, 0.), (1, 0.1), (2, 0.35), (3, 0.6)] {
                    stage.set(x, round(y) + j, WALL + shade(lit + v, 5, x, round(y)));
                }
            }
        };
        ledge(&mut stage, floor * 0.345);
        ledge(&mut stage, floor * 0.6);
        let mut windows = vec![];
        for side in [-1., 1.] {
            windows.push(Window { x: cx + side * nave * 0.6, top: floor * 0.15, sill: floor * 0.56, half: (floor * 0.046).min(nave * 0.2) });
            for i in 0..bays {
                for part in [0.3, 0.7] {
                    windows.push(Window { x: cx + side * (nave + (i as f64 + part) * bay), top: floor * 0.26, sill: floor * 0.56, half: floor * 0.036 });
                }
            }
        }
        for window in &windows {
            window.draw(&mut stage, &mut glass, k);
        }

        // The rose window: twelve petals about a round one.
        let (rx, ry, r) = (cx, floor * 0.19, (floor * 0.077).min(nave * 0.25));
        let rim = r + (5. * k).max(2.);
        for y in round(ry - rim)..=round(ry + rim) {
            for x in round(rx - rim)..=round(rx + rim) {
                let (dx, dy) = (x as f64 - rx, y as f64 - ry);
                let d = dx.hypot(dy);
                if d > rim {
                    continue;
                }
                let turn = (dy.atan2(dx) / PI + 1.) * 6.;
                let (petal, off) = (turn.floor(), (turn.fract() - 0.5).abs() * 2.);
                let cell = if d > r {
                    TRIM + if d < r + (rim - r) * 0.45 { 0 } else if dy < 0. { 1 } else { 2 }
                } else if (d - r * 0.24).abs() < 0.6 || (d - r * 0.66).abs() < 0.5 || (d > r * 0.24 && (1. - off) * PI / 12. * d < 0.62) || off > 1.5 - (d / r - 0.66) * 1.9 {
                    LEAD
                } else {
                    let c = if d < r * 0.24 { 0 } else if d < r * 0.66 { [0, 2][petal as usize % 2] } else { [5, 4, 5, 1][petal as usize % 4] };
                    if x >= 0 && x < w && y >= 0 {
                        glass.push(((y * w + x) as usize, c));
                    }
                    LEAD
                };
                stage.set(x, y, cell);
            }
        }

        // The floor: boards that run towards us, bright under the hole in the roof.
        let vanish = floor * 0.3;
        for y in round(base)..h {
            let py = y as f64;
            let near = (py - vanish) / (floor - vanish);
            for x in 0..w {
                let px = x as f64;
                let at = (px - cx) / near / (13. * k) + 200.;
                let (board, part) = (at.floor(), at.fract());
                let end = ((1. / near) * 5. + hash(board, 90.) * 7.).fract() < 0.025;
                let light = 1. - ((px - cx) / floor / 0.62).hypot((py - stand) / floor / 0.26);
                let grain = noise(at * 5., py / 9. / k + board * 7.) - 0.5;
                let v = 0.78 - light.max(-0.1) * 0.75 + (hash(board, 91.) - 0.5) * 0.22 + grain * 0.22;
                let gap = part * near * 13. * k < 1. || end;
                stage.set(x, y, if gap { BOARD + 3 + (v > 0.55) as u8 } else { BOARD + shade(v, 5, x, y) });
            }
        }

        // The roof: timbers in the dark, and the hole in it that lets the sky in.
        let spring = floor * 0.2;
        for x in 0..w {
            let px = x as f64;
            let off = ((px - cx) / nave).abs();
            if off > 1. {
                continue;
            }
            let curve = spring - floor * 0.17 * (1. - off * off).sqrt();
            let from = |x: f64| ((x - cx) / nave + 0.12).abs();
            let ring = floor * 0.03;
            for y in 0..round(curve + ring) {
                let up = curve + ring - y as f64;
                // Each board, and each stone of the arch, is broken off somewhere else.
                let (stone, board) = (px / 9. / k, (px + y as f64 * 0.6) / 9. / k);
                let (part, at) = if up < ring { (stone.floor(), (stone.floor() + 0.5) * 9. * k) } else { (board.floor() + 70., px) };
                if from(at) < 0.34 + hash(part, 8.) * 0.2 {
                    continue;
                }
                let gap = |part: f64| (part.fract() * 9. * k < 1.6) as u8;
                stage.set(x, y, if up < 1.5 { STONE + 4 } else if up < ring { STONE + 2 + gap(stone) } else { TIMBER + 1 + gap(board) });
            }
        }
        let beams: [((f64, f64), (f64, f64)); 5] = [
            ((-0.62, 0.02), (-0.2, 0.075)), ((0.62, 0.01), (0.12, 0.05)), ((-0.36, -0.01), (-0.26, 0.12)), ((0.3, -0.01), (0.2, 0.105)), ((-0.05, -0.01), (-0.09, 0.045)),
        ];
        for (from, to) in beams {
            plank(&mut stage, (cx + from.0 * nave, from.1 * floor), (cx + to.0 * nave, to.1 * floor), (5. * k).max(2.), [TIMBER, TIMBER + 1, TIMBER + 2]);
        }

        // The aisles: round arches from column to column.
        let thick = floor * 0.04;
        for side in [-1., 1.] {
            for i in 0..bays {
                let from = nave + i as f64 * bay;
                let (mid, half) = (cx + side * (from + bay * 0.5), bay * 0.5 - thick * 0.8);
                for y in 0..round(spring + 2.) {
                    for i in -round(bay * 0.5)..=round(bay * 0.5) {
                        let x = round(mid) + i;
                        let (d, up) = (i as f64, spring - y as f64);
                        let out = d.hypot(up) - half;
                        if out < 0. {
                            continue;
                        }
                        let ring = floor * 0.028;
                        let joint = (up.atan2(d) * 13. / PI).fract() < 0.12;
                        let block = hash((x as f64 / 14. / k).floor(), (y as f64 / 7. / k).floor()) - 0.5;
                        let v = if out < 1.5 { 0.98 } else if out < ring { 0.5 + joint as u8 as f64 * 0.2 - d * side / bay * 0.4 } else { 0.86 + block * 0.12 };
                        stage.set(x, y, STONE + shade(v, 5, x, y));
                    }
                }
            }
        }

        // Pews, some where they were and some thrown over, and what came down with the roof.
        let pew = |stage: &mut Stage, x: f64, y: f64, long: f64, high: f64| {
            for i in 0..round(long) {
                for j in 0..round(high) {
                    let (at, v) = (i as f64, j as f64 / high);
                    let end = at < high * 0.3 || at > long - high * 0.3;
                    // Its ends stand higher than its back, and are round at the top.
                    if if end { j < 2 && (i == 0 || i == round(long) - 1) } else { v < 0.08 || (0.8..0.9).contains(&v) } {
                        continue;
                    }
                    let slat = (at / high * 3.).fract() < 0.12;
                    let cell = if j == 0 || (!end && (v < 0.2 || (0.5..0.62).contains(&v))) { 0 } else if !end && (slat || v > 0.62) { 2 } else { 1 };
                    stage.set(round(x) + i, round(y - high) + j, PEW + cell);
                }
            }
        };
        for side in [-1., 1.] {
            for i in 0..bays {
                let n = i as f64 * 2. + side;
                let x = cx + side * (nave + (i as f64 + 0.5) * bay);
                let long = bay * 0.5;
                pew(&mut stage, x - long * 0.5 + (hash(n, 41.) - 0.5) * 9. * k, base + floor * 0.05, long, floor * 0.055);
                if hash(n, 42.) > 0.35 {
                    pew(&mut stage, x - long * 0.4 + side * 8. * k, base + floor * 0.115, long * 1.15, floor * 0.07);
                }
            }
            for i in 0..14 {
                let n = i as f64 + side * 40.;
                let x = cx + side * nave * (0.35 + hash(n, 43.) * 0.7);
                rock(&mut stage, x, base + floor * (hash(n, 44.) * 0.045), floor * (0.01 + hash(n, 45.) * 0.02), n, STONE + (hash(n, 46.) * 2.) as u8);
            }
        }

        // Columns: a long shaft on a base of eight sides.
        for side in [-1., 1.] {
            for i in 0..=bays {
                let x = cx + side * (nave + i as f64 * bay);
                let foot = floor * 0.79;
                for y in 0..=round(foot) {
                    let up = (foot - y as f64) / floor;
                    let cap = (y as f64 - spring) / floor;
                    let part = match (up, cap) {
                        (..0.02, _) => 1.75,
                        (..0.085, _) => 1.55,
                        (..0.1, _) => 1.35,
                        (_, 0. ..0.012) => 1.5,
                        (_, 0.012..0.034) => 1.5 - (cap - 0.012) * 18.,
                        (_, 0.034..0.042) => 1.2,
                        _ => 1.,
                    };
                    let half = thick * part;
                    let lip = [0.02, 0.085, 0.1].iter().any(|l| (up - l).abs() < 0.5 / floor) || (0. ..0.006).contains(&cap);
                    let over = if lip { -0.25 } else if cap < 0. { 0.16 } else { 0. };
                    let edge = up < 0.1 || (0. ..0.042).contains(&cap);
                    for i in -round(half)..=round(half) {
                        let (px, u) = (round(x) + i, i as f64 / half);
                        // Lit from the nave.
                        let sides = if edge { (u * 1.4).round() * 0.6 } else { u };
                        let round = if u * side < -0.86 { 0.1 } else { 0. };
                        let v = 0.52 + sides * side * 0.42 + round + over + (fractal(px as f64 / 5., y as f64 / 16.) - 0.5) * 0.4;
                        stage.set(px, y, STONE + shade(v, 5, px, y));
                    }
                }
                // Its shadow on the boards.
                for j in 1..round(floor * 0.02) {
                    for i in -round(thick * 1.8)..=round(thick * 2.4) {
                        stage.set(round(x) + (i as f64 * side) as i32 + j, round(foot) + j, BOARD + 4);
                    }
                }
            }
        }

        // The bed: earth where the boards broke away, each at an end of its own, and all green.
        let bed = |x: f64, y: f64| {
            let near = (y - vanish) / (floor - vanish);
            let board = ((x - cx) / near / (13. * k) + 200.).floor();
            let down = (y / floor - 0.755 - hash(board, 92.) * 0.035) / 0.3;
            let half = 0.6 * (1. - (1. - down).max(0.).powi(2)).max(0.).sqrt() * floor;
            down > 0. && (x - cx).abs() < half
        };
        for y in round(floor * 0.74)..h {
            for x in 0..w {
                let (px, py) = (x as f64, y as f64);
                if !bed(px, py) {
                    continue;
                }
                if !bed(px, py - 2.5 * k) || !bed(px - 1.5, py) || !bed(px + 1.5, py) {
                    stage.set(x, y, EARTH);
                    continue;
                }
                let size = 0.6 + (py / floor - 0.75) * 3.;
                let tuft = noise(px / 2.6 / size, py / 3.4 / size) * 0.7 + noise(px / 10., py / 5.) * 0.5 - 0.6;
                let light = 1. - ((px - cx) / floor / 0.5).hypot((py - stand - floor * 0.03) / floor / 0.2).min(1.3);
                stage.set(x, y, LEAF + 1 + shade(0.8 - light * 0.36 - tuft * 0.7, 4, x, y));
            }
        }
        // Light comes from the upper left, and the sword keeps some of it from what is behind it.
        let shadow = |x: f64, y: f64| (1. - ((x - foot.0 as f64 - 20. * k) / 30. / k).hypot((y - stand + 1. * k) / 7. / k)).clamp(0., 0.5) * 2.;
        // Their leaves, long ones, in tufts that cover those behind them.
        let mut tufts: Vec<(f64, f64)> = (0..620)
            .map(|i| i as f64)
            .map(|n| (cx + (hash(n, 30.) - 0.5) * floor * 1.2, mix(floor * 0.77, h as f64 + 12. * k, hash(n, 31.))))
            .filter(|(x, y)| bed(*x, *y))
            .collect();
        tufts.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (x, y) in tufts {
            let light = 1. - ((x - cx) / floor / 0.45).hypot((y - stand - floor * 0.02) / floor / 0.17).min(1.5);
            let long = floor * (0.014 + (y / floor - 0.76) * 0.13);
            for i in 0..5 {
                let n = x * 3. + i as f64;
                let bend = (i as f64 - 2.) * 0.5 + (hash(n, 32.) - 0.5) * 0.5;
                let long = long * (0.7 + hash(n, 33.) * 0.6);
                for j in 0..round(long) {
                    let up = j as f64 / long;
                    let v = 0.74 - light * 0.42 - up * 0.36 + hash(n, 34.) * 0.2 + shadow(x, y) * 0.5;
                    let (px, py) = (round(x + bend * up * long * 0.8), round(y - up * long * (1. - bend.abs() * up * 0.35)));
                    stage.set(px, py, LEAF + shade(v, 5, px, py));
                }
            }
        }
        // Petals that fell, on the boards all round.
        for i in 0..round(150. * k) {
            let n = i as f64;
            let (x, y) = (round(cx + (hash(n, 35.) - 0.5) * floor * 1.9), round(floor * (0.72 + hash(n, 36.) * 0.36)));
            if x >= 0 && x < w && y < h && (BOARD..PEW).contains(&stage.back[(y * w + x) as usize]) {
                stage.rect(x, y, 1 + (i & 1), 1, if i % 3 == 0 { WHITE + 1 } else { YELLOW + 1 });
            }
        }
        for (x, y, to, down) in [(-0.4, 0.86, -0.27, 0.835), (0.42, 0.9, 0.3, 0.86), (0.37, 0.82, 0.24, 0.815), (-0.5, 0.95, -0.38, 0.985)] {
            plank(&mut stage, (cx + x * floor, y * floor + 2.), (cx + to * floor, down * floor + 2.), 7. * k, [DARK; 3]);
            plank(&mut stage, (cx + x * floor, y * floor), (cx + to * floor, down * floor), 6. * k, [BOARD, BOARD + 1, BOARD + 3]);
        }
        for (x, y, to, down) in [(0.84, 0.93, 0.68, 0.905), (0.66, 0.985, 0.8, 0.955)] {
            plank(&mut stage, (cx + x * floor, y * floor + 2.), (cx + to * floor, down * floor + 2.), 7. * k, [DARK; 3]);
            plank(&mut stage, (cx + x * floor, y * floor), (cx + to * floor, down * floor), 6. * k, [BOARD + 1, BOARD + 2, BOARD + 4]);
        }
        for (x, y, r) in [(-0.31, 0.8, 0.03), (0.29, 0.79, 0.024), (0.2, 0.93, 0.026), (-0.22, 0.965, 0.03)] {
            rock(&mut stage, cx + x * floor, y * floor, r * floor, x * 90., STONE);
        }

        // Not where the screen would cut it in two.
        if wide * 0.5 > floor * 0.83 {
            candles(&mut stage, cx - floor * 0.73, floor * 0.95, floor * 0.3 / 460.);
        }

        // The sword, turned about the place where it goes into the earth.
        let size = SUNK / tall;
        let mut cells = vec![];
        let (sin, cos) = LEAN.sin_cos();
        let reach = round(tall * 0.1) + 2;
        for y in -round(tall * 1.02)..=0 {
            let over = round(-y as f64 * LEAN);
            for x in over - reach..=over + reach {
                let cell = most(x as f64 - 0.5, y as f64 - 0.5, 1., |x, y| sword((x * cos + y * sin) * size + 133., (y * cos - x * sin) * size + SUNK, size));
                // Leaves stand before the end of it.
                if cell != 0 && (y as f64) < -hash(x as f64, 95.) * 5. * k {
                    cells.push((foot.0 + x, foot.1 + y, cell));
                }
            }
        }

        let mut lilies = vec![];
        for i in 0..1700 {
            let n = i as f64;
            let y = floor * 0.77 + hash(n, 20.).powf(1.2) * (h as f64 + 9. * k - floor * 0.77);
            let x = cx + (hash(n, 21.) - 0.5) * floor * 1.2;
            let near = ((y / floor - 0.765) / 0.3).min(1.);
            // Fewer where they are bigger, and room for the foot of the sword.
            if !bed(x, y) || hash(n, 22.) < 0.1 + near * 0.68 || ((x - foot.0 as f64) / 19. / k).hypot((y - stand - 5. * k) / 9. / k) < 1. && hash(n, 27.) > 0.12 {
                continue;
            }
            let big = ((near * 2.9 + hash(n, 23.) * 0.9) * k.max(0.5)).clamp(0., 3.);
            let yellow = noise(x / 22. / k, y / 12. / k) + hash(n, 24.) * 0.6 > 0.78;
            let sprite = LILIES[big as usize][(hash(n, 26.) * 2.) as usize];
            lilies.push(Lily { x, foot: y, tall: (3. + near * 9. + hash(n, 25.) * 3.) * k, sprite, petal: if yellow { YELLOW } else { WHITE } });
        }
        lilies.sort_by(|a, b| a.foot.total_cmp(&b.foot));

        // Light through each window falls towards us, to one side in the morning and to the other late.
        let mut pools = vec![];
        for window in &windows {
            for (side, morning) in [(-1., true), (1., false)] {
                let long = floor * 0.17;
                for j in 0..round(long) {
                    let v = j as f64 / long;
                    let near = 1. + v * 0.7;
                    for i in -round(window.half * near)..=round(window.half * near) {
                        let (x, y) = (round(window.x + side * (v * 0.24 + 0.06) * floor) + i, round(base + floor * 0.015) + j);
                        let (dx, dy) = (i as f64 / near, (1. - v) * (window.sill - window.top));
                        let dark = arch(window.half, dy - window.half).is_none_or(|half| dx.abs() > half);
                        if dark || x < 0 || x >= w || !(BOARD..PEW).contains(&stage.back[(y * w + x) as usize]) {
                            continue;
                        }
                        if let Some(c) = window.pane(dx, dy, 1.) {
                            pools.push(((y * w + x) as usize, c, (0.9 - v * 0.5) * if dither(x, y) > 0.3 { 1. } else { 0.55 }, morning));
                        }
                    }
                }
            }
        }

        // Broad shafts from the hole in the roof down to the bed.
        let mut shafts = vec![];
        for y in 0..h {
            for x in 0..w {
                let (px, py) = ((x as f64 - cx) / floor, y as f64 / floor);
                let open = 0.75 + py * 0.5;
                let across = (px - (py - 0.62) * 0.2) / open;
                let end = 1. - smooth(0.78, 1., py);
                for (i, (at, half, power)) in [(-0.03, 0.17, 0.62), (0.05, 0.05, 0.4), (-0.12, 0.035, 0.45), (0.17, 0.025, 0.4)].iter().enumerate() {
                    let v = 1. - ((across - at) / half).abs();
                    if v <= 0. {
                        continue;
                    }
                    let v = v.powf(0.55) * power * end;
                    let v = (v * 6. + dither(x, y)).floor() / 6.;
                    if v > 0. {
                        shafts.push(((y * w + x) as usize, v, i));
                    }
                }
            }
        }
        Church { stage, glass, pools, shafts, lilies, sword: cells, foot, tall, floor }
    }
}

impl Scene for Church {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        let Stage { canvas, lut, now, night, lamps, .. } = &mut self.stage;
        let (now, night, lamps) = (*now, *night, *lamps);
        let (floor, k, cx) = (self.floor, self.floor / 294., (canvas.width / 2) as f64);

        // The sky of the hour, as each glass lets it through.
        let sky = lut[SKY * 3 / 4].to_le_bytes();
        let glass = GLASS.map(|c| -> Rgb { std::array::from_fn(|j| (c[j] * sky[j] as f64 * (1. + night * 0.5)).min(255.)) });
        let panes = glass.map(pack);
        for (i, c) in &self.glass {
            canvas.pixels[*i] = panes[*c as usize];
        }
        let morning = smooth(5.8, 7., h) * (1. - smooth(8., 10., h));
        let late = smooth(15.5, 17.6, h) * (1. - smooth(18.8, 20., h));
        for (i, c, v, early) in &self.pools {
            let power = v * 0.75 * if *early { morning } else { late };
            if power > 0. {
                canvas.add(*i, glass[*c as usize].map(|c| c * power));
            }
        }

        let day = smooth(5.8, 7.2, h) * (1. - smooth(18.6, 20.2, h));
        let low = clamp(smooth(15.5, 18., h) + 1. - smooth(7., 9.5, h));
        let sun = mix3([128., 118., 92.], [140., 88., 44.], low);
        let ray: Rgb = std::array::from_fn(|j| sun[j] * day + [26., 48., 76.][j] * night + [20., 12., 24.][j] * (1. - day) * (1. - night));
        // Clouds pass somewhere above.
        let power: [f64; 4] = std::array::from_fn(|i| 0.86 + 0.14 * (now * (0.17 + i as f64 * 0.06) + i as f64 * 1.9).sin());
        for (i, v, n) in &self.shafts {
            let v = v * power[*n];
            canvas.add(*i, ray.map(|c| c * v));
        }

        let stand = self.foot.1 as f64;
        let mut stands = false;
        for lily in &self.lilies {
            if !stands && lily.foot > stand + 2. {
                stands = true;
                for (x, y, cell) in &self.sword {
                    canvas.put(*x as f64, *y as f64, lut[*cell as usize]);
                    // The edge takes the light, whatever its colour.
                    if (EDGE..EDGE + 3).contains(cell) && *x >= 0 && *x < canvas.width && *y >= 0 {
                        canvas.add((y * canvas.width + x) as usize, [14. * low * day, 40. * low * day, 62. * low * day]);
                    }
                }
            }
            nod(canvas, lut, lily, now, k);
        }

        // The materia in its two holes.
        let (sin, cos) = LEAN.sin_cos();
        for (i, hole) in HOLES.iter().enumerate() {
            let (x, y) = (3. / SUNK * self.tall, (hole - SUNK) / SUNK * self.tall);
            let pulse = 0.75 + 0.25 * (now * 0.9 + i as f64).sin();
            canvas.glow(self.foot.0 as f64 + x * cos - y * sin, stand + x * sin + y * cos, round(8. * k).max(3), [40., 230., 120.], (0.1 + 0.5 * lamps) * pulse);
        }

        // Dust in the light, petals in the air, and at night the Lifestream, a little of it, going up.
        for i in 0..46 {
            let n = i as f64;
            let life = (now * (0.012 + hash(n, 51.) * 0.014) + hash(n, 50.)) % 1.;
            let y = floor * (0.08 + life * 0.74);
            let x = cx + (y / floor - 0.62) * 0.2 * floor + (hash(n, 52.) - 0.5) * floor * 0.4 + (now * 0.4 + n * 2.).sin() * 6. * k;
            let v = (life * PI).sin() * (0.5 + 0.5 * (now * 0.7 + n).sin());
            let (px, py) = (round(x), round(y));
            if px >= 0 && px < canvas.width {
                canvas.add((py * canvas.width + px) as usize, ray.map(|c| c * v));
            }
        }
        for i in 0..12 {
            let n = i as f64;
            let life = (now * (0.022 + hash(n, 61.) * 0.02) + hash(n, 60.)) % 1.;
            let x = cx + (hash(n, 62.) - 0.5 + life * 0.25) * floor * 1.1 + (now * 0.8 + n * 2.).sin() * 8. * k;
            let y = floor * (life * 1.16 - 0.03);
            let petal = if i % 3 == 0 { YELLOW } else { WHITE };
            canvas.put(x, y, lut[petal as usize]);
            if (now * 1.6 + n).sin() > 0. {
                canvas.put(x + 1., y, lut[petal as usize + 1]);
            } else {
                canvas.put(x, y + 1., lut[petal as usize + 1]);
            }
        }
        if lamps > 0.05 {
            for i in 0..20 {
                let n = i as f64;
                let life = (now * (0.03 + hash(n, 71.) * 0.03) + hash(n, 70.)) % 1.;
                let x = cx + (hash(n, 72.) - 0.5) * floor * 0.9 + (now * 0.5 + n * 1.7).sin() * 7. * k;
                let y = floor * (0.95 - hash(n, 73.) * 0.12 - life * 0.55);
                canvas.glow(x, y, 4, [90., 240., 160.], (life * PI).sin() * lamps * 0.9);
            }
        }

        // A dove comes in through the broken roof, crosses the light, and is gone.
        let t = now % 21.;
        if t < 6.5 {
            let s = (k * 2.).max(1.6);
            let x = cx - floor * 0.42 + t * floor * 0.13;
            let y = floor * (0.61 + 0.015 * (t * 1.6).sin());
            let colour = pack(mix3([255., 252., 244.], [210., 220., 236.], night));
            for (j, row) in DOVE[(t * 8.) as usize & 1].iter().enumerate() {
                for (i, c) in row.bytes().enumerate() {
                    if c != b'#' {
                        continue;
                    }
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

/// A lily on its stem, that nods in the air that comes through the church.
fn nod(canvas: &mut Canvas, lut: &[u32], lily: &Lily, now: f64, k: f64) {
    let Lily { x, foot, tall, sprite, petal } = *lily;
    let air = ((noise(x / 50. - now * 0.25, foot / 30.) - 0.4) * 2.6 + (now * 0.9 + x).sin() * 0.35) * k;
    for j in 0..round(tall) {
        let up = j as f64 / tall;
        canvas.put(x + air * up * up, foot - j as f64, lut[(LEAF + 2 - (up > 0.6) as u8) as usize]);
    }
    let (left, top) = (round(x + air) - sprite[0].len() as i32 / 2, round(foot - tall) - sprite.len() as i32);
    // Each keeps clear of the ones behind it.
    if sprite.len() > 4 {
        for (j, row) in sprite.iter().enumerate() {
            for (i, _) in row.bytes().enumerate().filter(|(_, c)| (b'1'..=b'3').contains(c)) {
                canvas.put((left + i as i32) as f64, (top + j as i32 + 1) as f64, lut[LEAF as usize + 3]);
                canvas.put((left + i as i32 + 1) as f64, (top + j as i32) as f64, lut[LEAF as usize + 3]);
            }
        }
    }
    for (j, row) in sprite.iter().enumerate() {
        for (i, c) in row.bytes().enumerate() {
            let cell = match c {
                b'1'..=b'3' => petal + c - b'1',
                b'o' => THROAT,
                b'g' => LEAF + 1,
                _ => continue,
            };
            canvas.put((left + i as i32) as f64, (top + j as i32) as f64, lut[cell as usize]);
        }
    }
}
