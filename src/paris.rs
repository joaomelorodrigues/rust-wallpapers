//! Paris from the right bank of the Seine: the Eiffel Tower, the Pont d'Iena, and who is still up.

use crate::art::*;
use crate::stage::*;
use std::f64::consts::TAU;

const NIGHT: Key = Key {
    hour: 0., sky: [0x080c22, 0x0e1632, 0x182446, 0x28365c, 0x40486e], far: 0x343e64, near: 0x0a0e20,
    cloud: [0x18213f, 0x363f66], light: [0.27, 0.32, 0.5],
};
const NOON: Key = Key {
    hour: 9.5, sky: [0x4a8ccc, 0x6ca8dc, 0x98c6e8, 0xc4dff0, 0xf0f0e4], far: 0xb4c8d8, near: 0x44586c,
    cloud: [0xc0d2e4, 0xffffff], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key {
        hour: 7., sky: [0x5470a8, 0x8c8cbc, 0xcc9cb4, 0xf8b8a0, 0xffe0b0], far: 0xd0a4ac, near: 0x40405c,
        cloud: [0xb088a8, 0xffd0b4], light: [0.94, 0.78, 0.78],
    },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key {
        hour: 18.2, sky: [0x4c6498, 0x8c80a0, 0xd89c84, 0xf8b468, 0xffd888], far: 0xd09878, near: 0x3c3048,
        cloud: [0xa87880, 0xffd090], light: [1.04, 0.8, 0.6],
    },
    Key {
        hour: 19.8, sky: [0x20285c, 0x40407c, 0x785890, 0xbc7088, 0xf09c78], far: 0x7c5c84, near: 0x1c1c3c,
        cloud: [0x4c447c, 0xc87c88], light: [0.52, 0.46, 0.64],
    },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];

const PAINTS: [Paint; 48] = [
    // Roofs far away.
    Paint::Depth(0.86), Paint::Depth(0.66),
    // Houses, the farther row: two walls, their shade and lines, zinc in three, glass, iron and clay.
    Paint::Lit(0xf0e0c0, 0.24), Paint::Lit(0xe4d0ac, 0.24), Paint::Lit(0xc0a888, 0.24), Paint::Lit(0xa08c78, 0.24),
    Paint::Lit(0xa0b0c0, 0.24), Paint::Lit(0x748698, 0.24), Paint::Lit(0x546478, 0.24),
    Paint::Lit(0x506070, 0.24), Paint::Lit(0x404450, 0.24), Paint::Lit(0xb8704c, 0.24),
    // The same for the nearer row.
    Paint::Lit(0xf8e8c8, 0.04), Paint::Lit(0xecd4ac, 0.04), Paint::Lit(0xc8ac84, 0.04), Paint::Lit(0x9c8468, 0.04),
    Paint::Lit(0x98aabc, 0.04), Paint::Lit(0x667a90, 0.04), Paint::Lit(0x44546a, 0.04),
    Paint::Lit(0x3c4c60, 0.04), Paint::Lit(0x282c38, 0.04), Paint::Lit(0xc0683c, 0.04),
    // The tower, from light to dark, brown by day and gold by night.
    Paint::Lamp(0xc89c6c, 0xffe494), Paint::Lamp(0x98704c, 0xffbc4c), Paint::Lamp(0x6c4c3a, 0xd88428), Paint::Lamp(0x4c3630, 0x94501c),
    // Stone of the quay.
    Paint::Lit(0xe0d0b0, 0.08), Paint::Lit(0xb8a688, 0.08), Paint::Lit(0x8c7c6c, 0.08),
    // Stone of the bridge, from light to dark, and under its arches.
    Paint::Lit(0xf4e6c8, 0.), Paint::Lit(0xd8c6a4, 0.), Paint::Lit(0xb09c80, 0.), Paint::Lit(0x80705f, 0.), Paint::Lit(0x54505a, 0.), Paint::Lit(0x3c3c4c, 0.),
    // Trees.
    Paint::Lit(0x9cb85c, 0.1), Paint::Lit(0x6c9448, 0.1), Paint::Lit(0x46703e, 0.1), Paint::Lit(0x2c4c38, 0.08),
    // Lamps and what holds them.
    Paint::Lamp(0xe8e4d4, 0xffe8a8), Paint::Lit(0x2c3438, 0.),
    // The river, and a boat for the evening and one for sand.
    Paint::Lit(0x5c9094, 0.), Paint::Lit(0xf4f0e4, 0.), Paint::Lit(0x9ca4ac, 0.), Paint::Lit(0x24344c, 0.), Paint::Lamp(0x7ca0b4, 0xffd080),
    Paint::Lit(0x2c5048, 0.), Paint::Lit(0xb44c38, 0.),
];
const FAR: u8 = PAINT;
const HOUSE: [u8; 2] = [PAINT + 2, PAINT + 12];
const TOWER: u8 = PAINT + 22;
const QUAY: u8 = PAINT + 26;
const BRIDGE: u8 = PAINT + 29;
const TREE: u8 = PAINT + 35;
const LAMP: u8 = PAINT + 39;
const INK: u8 = PAINT + 40;
const WATER: u8 = PAINT + 41;
const HULL: u8 = PAINT + 42;
const CABIN: u8 = PAINT + 45;
const BARGE: u8 = PAINT + 46;

// In metres: where we stand above the water and beside the axis of the bridge, how far the tower and the
// other bank are, and how high the ground there is.
const EYE: f64 = 14.;
const ASIDE: f64 = 90.;
const TO_TOWER: f64 = 375.;
const TO_BANK: f64 = 175.;
const GROUND: f64 = 8.;
/// The Pont d'Iena: 155 m long and 35 wide, with five arches of 28 m.
const WIDE: f64 = 35.;
const ARCH: f64 = 28.;
const PIER: f64 = 3.;

/// Half the width of the tower at some heights, and the half that is open between its legs.
const CURVE: [(f64, f64, f64); 9] = [
    (0., 62.5, 37.), (57., 34., 18.5), (80., 26.5, 13.5), (115., 18.5, 8.), (140., 14., 5.), (165., 11., 2.4), (195., 8.4, 0.), (235., 6.3, 0.), (276., 4.8, 0.),
];

const LIGHTS: [u32; 4] = [0xffd884, 0xffc060, 0xfff0c0, 0xffa858];

struct Window {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    /// How late they are up, and the colour of their light.
    who: f64,
    light: u32,
    cell: u8,
    glass: Vec<usize>,
}

pub struct Paris {
    stage: Stage,
    clouds: Bank,
    windows: Vec<Window>,
    lamps: Vec<(i32, i32)>,
    /// Pixels between the irons of the tower.
    gaps: Vec<usize>,
    /// Water: its row, its column, the row it mirrors, and how far it is from there.
    water: Vec<(i32, i32, i32, i32)>,
    top: (i32, i32),
    view: View,
}

/// From metres to pixels.
#[derive(Clone, Copy)]
struct View {
    u: f64,
    focus: f64,
    /// Where the bridge would end, far away.
    vanish: f64,
    eye: f64,
}

impl View {
    fn scale(&self, far: f64) -> f64 {
        self.focus / far
    }
    /// The row of what is `high` above the water, `far` from us.
    fn row(&self, high: f64, far: f64) -> f64 {
        self.eye + (EYE - high) * self.scale(far)
    }
    /// How far the side of the bridge is in this column.
    fn bridge(&self, x: f64) -> f64 {
        self.focus * (ASIDE - WIDE / 2.) / (x - self.vanish).max(0.01)
    }
}

/// Whether the bridge is of stone here, `along` it from the other bank and `high` above the water.
fn stone(along: f64, high: f64) -> bool {
    let at = (along - 1.5).rem_euclid(ARCH + PIER);
    let d = (at - ARCH / 2.).abs();
    let r = 31.3f64;
    d > ARCH / 2. || high > 4.3 + (r * r - d * d).sqrt() - (r - 3.3)
}

fn curve(high: f64) -> (f64, f64) {
    let i = CURVE.iter().rposition(|c| c.0 <= high).unwrap_or(0).min(CURVE.len() - 2);
    let (a, b) = (CURVE[i], CURVE[i + 1]);
    let k = ((high - a.0) / (b.0 - a.0)).min(1.);
    (mix(a.1, b.1, k), mix(a.2, b.2, k))
}

/// The tower on its ground at `foot`, `k` pixels to a metre. Gives the pixels that are open between its irons.
fn tower(stage: &mut Stage, cx: i32, foot: i32, k: f64) -> Vec<(i32, i32)> {
    let mut gaps = vec![];
    let (light, mid, dark, deep) = (TOWER, TOWER + 1, TOWER + 2, TOWER + 3);
    let mut turn = 0.;
    for j in 0..round(276. * k) {
        let (y, high) = (foot - 1 - j, (j as f64 + 0.5) / k);
        let (out, open) = curve(high);
        let one = open * k < 0.8;
        // Crosses are as high as the leg is wide.
        let across = if one { out * 2. } else { out - open } * k;
        let before = turn;
        turn = (turn + 1. / across.max(3.)) % 1.;
        let mut leg = |from: i32, to: i32, flip: bool| {
            for x in from..=to {
                let v = (x - from) as f64 / (to - from).max(1) as f64;
                let near = |t: f64| (v - t).abs() * across < 0.75;
                let cell = if x == from {
                    if flip { mid } else { light }
                } else if x == to {
                    if flip { dark } else { mid }
                } else if turn < before {
                    mid
                } else if near(turn) || near(1. - turn) {
                    dark
                } else if across > 12. && near(0.5) {
                    deep
                } else if to - from < 4 {
                    deep
                } else {
                    gaps.push((x, y));
                    continue;
                };
                stage.set(x, y, cell);
            }
        };
        let (out, open) = (round(out * k), round(open * k));
        if one {
            leg(cx - out, cx + out, false);
        } else {
            leg(cx - out, cx - open, false);
            leg(cx + open, cx + out, true);
        }
    }

    // The great arch under the first floor.
    let (inner, outer) = (37. * k, 37. * k + (4.6 * k).max(1.6));
    for j in 0..round(46. * k) {
        for i in -round(outer)..=round(outer) {
            let d = (i as f64).hypot(j as f64 - 2. * k);
            let open = curve(j as f64 / k).1 * k;
            if d >= inner && d < outer && (i as f64).abs() < open {
                let edge = d < inner + 1. || d >= outer - 1.;
                stage.set(cx + i, foot - 1 - j, if edge { mid } else if (i + j) & 1 == 0 { dark } else { deep });
            }
        }
    }
    // A floor: girders under it, a gallery, and a rail, in rows from its foot up.
    let mut level = |low: f64, high: f64, half: f64, under: f64| {
        let (bottom, top) = (round(low * k), round(high * k).max(round(low * k) + 2));
        let girder = round(under * k);
        for j in girder..bottom {
            let half = round(curve(j as f64 / k).0 * k);
            for i in -half..=half {
                let cross = (i + j).rem_euclid(4) == 0 || (i - j).rem_euclid(4) == 0;
                stage.set(cx + i, foot - 1 - j, if j == girder { mid } else if cross { dark } else { deep });
            }
        }
        let half = round(half * k);
        for j in bottom..top {
            for i in -half..=half {
                let cell = if j == top - 1 || j == bottom { light } else if i.rem_euclid(3) == 0 { mid } else { deep };
                stage.set(cx + i, foot - 1 - j, cell);
            }
        }
    };
    level(55., 63., 35.8, 48.);
    level(114., 121., 20.5, 108.);
    level(195., 198., 9.6, 195.);
    level(272., 281., 8.6, 268.);
    // The cabin, its dome, and the mast.
    for (low, high, a, b) in [(281., 287., 5.2, 4.8), (287., 295., 3.2, 1.6), (295., 306., 0.9, 0.9), (306., 330., 0.3, 0.3)] {
        for j in round(low * k)..round(high * k) {
            let half = round(mix(a, b, (j as f64 / k - low) / (high - low)) * k - 0.2).max(0);
            for i in -half..=half {
                stage.set(cx + i, foot - 1 - j, if i == half { dark } else if i == -half { light } else { mid });
            }
        }
    }
    // Feet of stone.
    for side in [-1, 1] {
        for j in 0..round(4. * k).max(1) {
            for i in round(36. * k)..=round(64. * k) {
                stage.set(cx + side * i, foot - 1 - j, QUAY + (side > 0) as u8);
            }
        }
    }
    gaps
}

/// A house of Haussmann's time, `bays` windows wide, with storeys of `s` rows, and its width.
fn house(stage: &mut Stage, windows: &mut Vec<Window>, (x, base): (i32, i32), bays: i32, s: i32, row: usize, n: f64) -> i32 {
    let c = HOUSE[row];
    let (wall, shade, line, zinc, glass, iron, clay) = (c + (hash(n, 201.) * 2.) as u8, c + 2, c + 3, c + 4, c + 7, c + 8, c + 9);
    let (bay, ww, wh) = (round(s as f64 * 0.72).max(4), round(s as f64 * 0.28).max(1), round(s as f64 * 0.6));
    let across = bays * bay + 2;
    let floors = 5 + (hash(n, 202.) > 0.7) as i32;
    let top = base - floors * s - s / 3;
    stage.rect(x, top, across, base - top, wall);
    stage.rect(x + across - 1, top, 1, base - top, shade);
    let mut window = |stage: &mut Stage, x: i32, y: i32, i: f64| {
        stage.rect(x, y, ww, wh, glass);
        let light = LIGHTS[(hash(i, n + 3.) * 4.) as usize];
        windows.push(Window { x, y, w: ww, h: wh, who: hash(i * 1.7, n), light, cell: glass, glass: vec![] });
    };
    for f in 0..floors {
        let y = base - (f + 1) * s;
        for b in 0..bays {
            let wx = x + 1 + b * bay + (bay - ww) / 2;
            window(stage, wx, y + s - wh - 1, (f * 31 + b) as f64);
            if s > 7 {
                stage.rect(wx - 1, y + s - wh - 2, ww + 2, 1, shade);
                stage.rect(wx - 1, y + s - 2, ww + 2, 1, iron);
            }
        }
        // The balconies that run along the whole house.
        if f == 2 || f == floors - 1 {
            stage.rect(x, y + s - 1, across, 1, shade);
            for i in 0..across {
                stage.set(x + i, y + s - 2, iron);
                if s > 7 && i % 2 == 0 {
                    stage.set(x + i, y + s - 3, iron);
                }
            }
        } else if f == 1 || s > 7 {
            stage.rect(x, y + s - 1, across, 1, shade);
        }
    }
    stage.rect(x - 1, top, across + 2, 1, c);
    stage.rect(x, top + 1, across, 1, line);

    // The mansard: steep zinc with dormers, a flat part over it, and chimneys on the walls between the houses.
    let steep = round(s as f64 * 1.15);
    let flat = (s / 3).max(1);
    for (at, stack) in [(x, (s / 3).max(2)), (x + across - (s / 3).max(2), (s / 3).max(2))] {
        let high = steep + flat + s / 4;
        stage.rect(at, top - high, stack, high, shade);
        stage.rect(at + stack - 1, top - high, 1, high, line);
        for i in (0..stack).step_by(2) {
            stage.rect(at + i, top - high - (s / 5).max(1), 1, (s / 5).max(1), clay);
        }
    }
    for j in 0..steep {
        let inset = 1 + j / 4;
        stage.rect(x + inset, top - 1 - j, across - 2 * inset, 1, zinc + 1);
        for i in (inset + 2..across - inset).step_by(3) {
            stage.set(x + i, top - 1 - j, zinc + 2);
        }
        stage.set(x + inset, top - 1 - j, zinc);
    }
    for j in 0..flat {
        let inset = 1 + steep / 4 + (j + 1) * 2;
        stage.rect(x + inset, top - 1 - steep - j, across - 2 * inset, 1, zinc);
    }
    for b in 0..bays {
        let wx = x + 1 + b * bay + (bay - ww) / 2;
        stage.rect(wx - 1, top - 2 - wh, ww + 2, wh + 2, c);
        window(stage, wx, top - 1 - wh, (900 + b) as f64);
        stage.rect(wx - 1, top - 3 - wh, ww + 2, 1, zinc);
    }
    across
}

/// A plane tree: a crown of clumps, lit from the left.
fn plane(stage: &mut Stage, x: i32, foot: i32, tall: f64, n: f64) {
    let r = tall * 0.36;
    stage.rect(x, foot - round(tall * 0.5), (tall / 14.).ceil() as i32, round(tall * 0.5), TREE + 3);
    for y in -round(r * 1.05)..=round(r) {
        for i in -round(r)..=round(r) {
            let (px, py) = (i as f64 / r, y as f64 / r);
            let leaf = noise(i as f64 / 2.6 + n * 7., y as f64 / 2.2 + n * 3.);
            if px.hypot(py) < 0.72 + leaf * 0.42 {
                let v = 1.5 + px * 0.7 + py * 1.3 - (leaf - 0.5) * 2.4 + dither(x + i, y) * 0.7 - 0.35;
                stage.set(x + i, foot - round(tall * 0.62) + y, TREE + v.floor().clamp(0., 3.) as u8);
            }
        }
    }
}

impl Paris {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        let u = floor / 294.;
        let cx = w / 2;
        let focus = 240. * u;
        let view = View { u, focus, vanish: cx as f64 - focus * ASIDE / TO_TOWER, eye: floor * 0.735 };
        let horizon = round(view.eye);
        let mut stage = Stage::new(w, h, horizon, &KEYS, &PAINTS);
        let mut windows = vec![];
        let foot = round(view.row(GROUND, TO_TOWER));
        let street = round(view.row(GROUND, TO_BANK));
        let shore = round(view.row(0., TO_BANK));

        // Roofs far away, in two rows.
        for (row, high, size) in [(0u8, 30., 21.), (1, 20., 16.)] {
            let mut x = -(row as i32) * 9;
            let mut n = 300. + row as f64 * 100.;
            while x < w {
                n += 1.;
                let across = round((size + hash(n, 210.) * 20.) * u.max(0.6));
                // Low where the Champ de Mars is.
                let side = (x + across / 2 - cx).abs() as f64 / u;
                let tall = round((high + hash(n, 211.) * 9.) * u * mix(0.5, 1., smooth(50., 110., side)));
                for j in 0..tall {
                    let inset = (j - tall * 2 / 3).max(0) / 2;
                    stage.rect(x + inset, foot - j, across - inset * 2, 1, FAR + row);
                }
                stage.rect(x + 2, foot - tall - 2, 2, 4, FAR + row);
                x += across;
            }
        }

        // Houses on both sides, the nearer ones outside.
        let near = (152. * u).min(wide * 0.36);
        for (row, start, size) in [(0usize, (84. * u).min(wide * 0.31), 7.6), (1, near, 12.5)] {
            let s = round(size * u).max(4);
            for side in [-1, 1] {
                let mut at = round(start);
                let mut n = 400. + row as f64 * 50. + side as f64 * 20.;
                while at < cx + 2 && !(row == 0 && at as f64 > near + 10.) {
                    n += 1.;
                    let bays = 3 + (hash(n, 220.) * 3.) as i32;
                    let across = bays * round(s as f64 * 0.72).max(4) + 2;
                    let x = if side < 0 { cx - at - across } else { cx + at };
                    at += house(&mut stage, &mut windows, (x, street), bays, s, row, n);
                }
            }
        }

        let gaps = tower(&mut stage, cx, foot, focus / TO_TOWER);

        // The ground, the trees of the quay, and its wall down to the water.
        stage.rect(0, foot, w, shore - foot, QUAY + 1);
        let step = 13. * u;
        for i in 0..(wide / step) as i32 + 2 {
            let n = i as f64;
            let x = n * step + (hash(n, 230.) - 0.5) * 5. * u;
            let side = (x - cx as f64).abs() / u;
            let tall = 11. + 14. * smooth(40., 130., side) + hash(n, 231.) * 5.;
            plane(&mut stage, round(x), street, (tall * u).max(6.), n);
        }
        stage.rect(0, street, w, shore - street, QUAY + 1);
        stage.rect(0, street, w, 1, QUAY);
        for y in street + 2..shore {
            for x in 0..w {
                if (y - street) % 3 == 0 || (x + (y - street) / 3 * 4) % 9 == 0 && hash(x as f64, y as f64) > 0.5 {
                    stage.set(x, y, QUAY + 2);
                }
            }
        }
        stage.rect(0, shore - 1, w, 1, QUAY + 2);
        stage.rect(0, shore, w, h - shore, WATER);
        let mut lamps = vec![];
        let post = round(9. * u).max(4);
        for x in (round(9. * u)..w).step_by(round(30. * u).max(12) as usize) {
            stage.rect(x, street - post, 1, post, INK);
            stage.set(x, street - post - 1, LAMP);
            lamps.push((x, street - post - 1));
        }

        // The bridge. Each pixel looks along its ray: at its side, or through an arch at what is under it.
        for x in round(view.vanish + 1.).max(0)..w {
            let far = view.bridge(x as f64 + 0.5);
            let along = TO_BANK - far;
            if along < 0. {
                continue;
            }
            let scale = view.scale(far);
            let at = (along - 1.5).rem_euclid(ARCH + PIER);
            let pier = at > ARCH;
            for y in 0..h {
                let high = EYE - (y as f64 + 0.5 - view.eye) / scale;
                if !(0. ..=10.4).contains(&high) {
                    continue;
                }
                let cell = if high > 9.2 {
                    BRIDGE + (high < 9.2 + 1.1 / scale) as u8
                } else if high > 8.5 {
                    BRIDGE + 3
                } else if stone(along, high) {
                    // The ring of the arch, an eagle in its wreath over each pier, cutwaters that stand out, and courses.
                    if !pier && !stone(along, high - 0.9) {
                        BRIDGE
                    } else if scale > 1.7 && ((at - ARCH - PIER / 2.) * 1.2).hypot(high - 7.) < 1.3 {
                        BRIDGE + if (at - ARCH - PIER / 2.).hypot(high - 7.3) < 0.7 { 0 } else { 3 }
                    } else if pier && high < 5.2 {
                        BRIDGE + if at < ARCH + PIER * 0.6 { 1 } else { 3 }
                    } else if scale > 1.7 && (high % 1.4) * scale < 1. {
                        BRIDGE + 2
                    } else {
                        BRIDGE + 1
                    }
                } else {
                    // What the ray meets on its way under the bridge.
                    let hit = (1..=60).map(|i| 1. + i as f64 / 60. * WIDE / (ASIDE - WIDE / 2.)).find_map(|t| {
                        let (along, high) = (TO_BANK - far * t, EYE - (EYE - high) * t);
                        if high < 0. { Some(WATER) } else { stone(along, high).then_some(if high > 5. { BRIDGE + 5 } else { BRIDGE + 4 }) }
                    });
                    match hit {
                        Some(cell) => cell,
                        None => continue,
                    }
                };
                stage.set(x, y, cell);
            }
        }
        // Lamps over the piers.
        for i in 0..5 {
            let far = TO_BANK - (i as f64 * (ARCH + PIER));
            let x = round(view.vanish + focus * (ASIDE - WIDE / 2.) / far);
            let (deck, top) = (round(view.row(10.4, far)), round(view.row(17., far)));
            stage.rect(x, top, 1, deck - top, INK);
            stage.rect(x - 1, top - 2, if far < 100. { 3 } else { 2 }, 2, LAMP);
            lamps.push((x, top - 1));
        }

        // Of the windows, only the glass that nothing was built in front of.
        for v in &mut windows {
            for y in v.y.max(0)..v.y + v.h {
                for x in v.x.max(0)..(v.x + v.w).min(w) {
                    let i = (y * w + x) as usize;
                    if stage.back[i] == v.cell {
                        v.glass.push(i);
                    }
                }
            }
        }
        windows.retain(|v| !v.glass.is_empty());
        let gaps = gaps.into_iter().filter(|(x, y)| *x >= 0 && *x < w && *y >= 0).map(|(x, y)| (y * w + x) as usize).filter(|i| is_sky(&stage.back, *i)).collect();

        // A row of water takes more of the picture the farther it is from the shore, until all of it is in.
        let deep = (h - shore) as f64;
        let more = (((shore - 5) as f64 / deep - 1.) / deep).clamp(0., 0.026 / u);
        let long = |d: f64| round(d * (1. + d * more));
        let mut water = vec![];
        let mut start = vec![0; w as usize];
        for y in 1..h {
            for x in 0..w {
                if stage.back[(y * w + x) as usize] != WATER {
                    continue;
                }
                if stage.back[((y - 1) * w + x) as usize] != WATER {
                    start[x as usize] = y;
                }
                // The bridge stands in the water nearer to us, and is seen in it as it is.
                let far = view.bridge(x as f64 + 0.5);
                let (line, tall) = (round(view.row(0., far)), round(10.4 * view.scale(far)));
                let over = if far <= TO_BANK && y < line {
                    // Under an arch there is only its shadow.
                    start[x as usize] - 1 - (y - start[x as usize]).min(1)
                } else if far <= TO_BANK && y - line <= tall {
                    2 * line - 1 - y
                } else {
                    shore - 1 - long((y - shore) as f64)
                };
                water.push((y, x, over.max(0), y - shore));
            }
        }
        let top = (cx, foot - round(292. * focus / TO_TOWER));
        let clouds = Bank::new(w, horizon, (74., 15.), 12.7, |v| 0.36 - 0.1 * smooth(0.3, 0.9, v));
        Paris { stage, clouds, windows, lamps, gaps, water, top, view }
    }
}

/// How many are up and at home, from 0 to 1.
fn awake(h: f64) -> f64 {
    0.08 + 0.45 * smooth(5.6, 7., h) * (1. - smooth(7.6, 9., h)) + 0.63 * smooth(17., 19.8, h) - 0.63 * smooth(21.8, 24., h)
}

fn colour_of(pixel: u32) -> Rgb {
    let c = pixel.to_le_bytes();
    [c[0] as f64, c[1] as f64, c[2] as f64]
}

/// What a boat is made of, `x` metres from its bow and `y` above the water.
fn cruise(x: f64, y: f64) -> u8 {
    match (x, y) {
        (x, y) if y < 1.5 && x > 3. - y * 1.6 && x < 37. => if y < 0.5 { HULL + 2 } else { HULL },
        (x, y) if y < 3.9 && x > 6. + (y - 1.5) && x < 34. => if (x + 60.) % 3. < 0.5 { HULL + 1 } else { CABIN },
        (x, y) if y < 4.5 && x > 8. && x < 34.5 => HULL,
        (x, y) if y < 5.6 && x > 11. && x < 15. => if y < 5.1 { CABIN } else { HULL + 1 },
        _ => 0,
    }
}
fn barge(x: f64, y: f64) -> u8 {
    match (x, y) {
        (x, y) if y < 1.7 && x > 1.6 - y && x < 38. => if y < 0.5 { BARGE + 1 } else { BARGE },
        (x, y) if y < 2.4 && x > 5. && x < 27. => HULL + 1,
        (x, y) if y < 4.6 && x > 30. && x < 35.5 => if y > 2.6 && y < 3.9 { CABIN } else { HULL },
        (x, y) if y < 5.1 && x > 29.4 && x < 36. => BARGE + 1,
        _ => 0,
    }
}

impl Scene for Paris {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        self.stage.canvas.sun_and_moon(&self.stage.back, self.stage.horizon, 0.8, h, self.stage.night);
        self.clouds.draw(&mut self.stage, 0.9);
        let Stage { canvas, back, lut, now, night, lamps, horizon, .. } = &mut self.stage;
        let (now, night, lamps, view) = (*now, *night, *lamps, self.view);
        let (w, wide, u) = (canvas.width, canvas.width as f64, view.u);
        if night < 0.1 {
            canvas.birds(back, *horizon - round(40. * u), now, lut[INK as usize]);
        }

        // The beam goes round: long when it points past us, short when it points here or away.
        let (sin, cos) = (now * TAU / 32.).sin_cos();
        let (tx, ty) = self.top;
        if night > 0.05 {
            for (side, near) in [(cos, sin), (-cos, -sin)] {
                let long = round(side.abs() * 250. * u);
                for i in 2..long {
                    let part = i as f64 / long as f64;
                    let half = 1. + i as f64 * 0.045;
                    let x = tx + if side > 0. { i } else { -i };
                    let axis = ty as f64 - i as f64 * 0.06 * near;
                    if x < 0 || x >= w {
                        break;
                    }
                    for y in round(axis - half).max(0)..=round(axis + half) {
                        let v = (1. - part) * (1. - 0.6 * ((y as f64 - axis) / half).abs());
                        let v = (v * 5. + dither(x, y)).floor() / 5. * night;
                        let at = (y * w + x) as usize;
                        if v > 0. && is_sky(back, at) {
                            canvas.add(at, [82. * v, 84. * v, 74. * v]);
                        }
                    }
                }
            }
            canvas.glow(tx as f64, ty as f64, round(9. * u).max(4), [255., 244., 200.], night * (0.65 + 0.2 * sin.abs()));
        }

        // The tower is lit from within.
        if lamps > 0. {
            for i in &self.gaps {
                canvas.add(*i, [84. * lamps, 48. * lamps, 10. * lamps]);
            }
            for (high, r, power) in [(20., 58., 0.16), (60., 50., 0.2), (117., 32., 0.2)] {
                let y = view.row(GROUND + high, TO_TOWER);
                canvas.glow(tx as f64, y, round(r * u), [255., 160., 50.], power * lamps);
            }
        }

        let up = awake(h);
        for window in &self.windows {
            // Each goes on and off at a time of its own.
            if window.who < up && lamps + window.who > 0.75 {
                let light = pack(mix3([200., 200., 190.], hex(window.light), lamps.max(0.5)));
                for i in &window.glass {
                    canvas.pixels[*i] = light;
                }
            }
        }
        for (x, y) in &self.lamps {
            canvas.glow(*x as f64, *y as f64, round(11. * u).max(5), [255., 180., 84.], 0.36 * lamps);
        }

        // The river mirrors all that, and moves.
        let tint = colour_of(lut[WATER as usize]);
        let (mut row, mut sway, mut k) = (-1, 0, 1.);
        for (y, x, over, d) in &self.water {
            if *y != row {
                row = *y;
                let v = (row - *horizon) as f64 / u;
                sway = round(((v * 0.8 - now * 1.3).sin() * 0.7 + (v * 0.31 + now * 0.7).sin()) * (0.4 + v * 0.022) * u.max(0.6));
            }
            let seen = canvas.pixels[(over * w + (x + sway).clamp(0, w - 1)) as usize];
            // Ripples are never one pixel wide.
            if x & 1 == 0 {
                let glint = noise((*x as f64 + (now * 1.6 + *y as f64 * 5.)) / (5. + *d as f64 * 0.14), *y as f64 * 1.7 + now * 0.25);
                k = if glint > 0.76 { 1.16 } else if glint < 0.24 { 0.76 } else { 0.94 };
            }
            let c = mix3(colour_of(seen), tint, 0.36);
            canvas.pixels[(y * w + x) as usize] = pack(c.map(|c| c * k));
        }

        // Two boats: one for those who came to look, and a barge the other way. Both go under the bridge.
        for (far, speed, begin, right, boat, tall) in [
            (128.5, 2.2, 0.17, true, barge as fn(f64, f64) -> u8, 5.2), (97.5, 3.6, 0.27, false, cruise as fn(f64, f64) -> u8, 5.7),
        ] {
            let scale = view.scale(far);
            let long = 38. * scale;
            let track = wide + long * 2. + 60. * u;
            let way = (begin * track + now * speed * u) % track - long;
            let left = round(if right { way } else { wide - way - long });
            let line = round(view.row(0., far));
            for i in 0..=round(long) {
                let x = left + i;
                if x < 0 || x >= w {
                    continue;
                }
                // Under the bridge from where its side is nearer than the boat.
                let hidden = view.bridge(x as f64) < far;
                let metre = (if right { long - i as f64 } else { i as f64 }) / scale;
                for j in 0..round(tall * scale) {
                    let cell = boat(metre, (j as f64 + 0.5) / scale);
                    if cell == 0 {
                        continue;
                    }
                    let at = ((line - 1 - j) * w + x) as usize;
                    if !(hidden && (BRIDGE..TREE).contains(&back[at])) {
                        canvas.pixels[at] = lut[cell as usize];
                    }
                    let wave = round((j as f64 * 0.9 - now * 1.3).sin() * 0.8);
                    let (px, py) = (x + wave, line + j);
                    if px >= 0 && px < w && py < canvas.height && back[(py * w + px) as usize] == WATER {
                        let at = (py * w + px) as usize;
                        canvas.pixels[at] = pack(mix3(colour_of(canvas.pixels[at]), colour_of(lut[cell as usize]), 0.5));
                    }
                }
            }
        }
    }
}
