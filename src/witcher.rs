//! Geralt's silver sword on a hill of Velen, the wolf medallion on its guard. After The Witcher 3: Wild Hunt; drawn from scratch.

use crate::art::*;
use crate::stage::*;
use std::f64::consts::PI;

const NIGHT: Key = Key {
    hour: 0., sky: [0x070a18, 0x0b1226, 0x121e38, 0x1c2e4a, 0x2a4660], far: 0x223a54, near: 0x060c18,
    cloud: [0x0c1222, 0x24344e], light: [0.2, 0.27, 0.42],
};
const NOON: Key = Key {
    hour: 10., sky: [0x5c7c94, 0x7c9cac, 0xa0b8bc, 0xccd4c4, 0xf4ecc8], far: 0xb4c8c4, near: 0x2c3c38,
    cloud: [0x5c7084, 0xdce0d8], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key {
        hour: 7.2, sky: [0x384868, 0x645c80, 0xa47890, 0xe8a08c, 0xffd8a0], far: 0xc8a0a0, near: 0x2c2c40,
        cloud: [0x4c4868, 0xf0a898], light: [0.92, 0.76, 0.78],
    },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key {
        hour: 18.2, sky: [0x34405c, 0x685870, 0xb07468, 0xf09c58, 0xffd880], far: 0xc89478, near: 0x2c2434,
        cloud: [0x483e54, 0xf8a868], light: [1.02, 0.8, 0.62],
    },
    Key {
        hour: 19.8, sky: [0x181a38, 0x302850, 0x5c3c68, 0x9c5470, 0xe08478], far: 0x74506c, near: 0x14142c,
        cloud: [0x241e40, 0x9c5878], light: [0.5, 0.42, 0.58],
    },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];

const PAINTS: [Paint; 47] = [
    // Mist, and three ridges before it.
    Paint::Depth(1.), Paint::Depth(0.84), Paint::Depth(0.7), Paint::Depth(0.56),
    // The tower far off, in light and in shade.
    Paint::Depth(0.6), Paint::Depth(0.42),
    // The village in the mist: thatch, walls, and a window with someone home.
    Paint::Lit(0xb09c68, 0.3), Paint::Lit(0x74683c, 0.3), Paint::Lit(0x4c4634, 0.3), Paint::Lit(0xb0a488, 0.35), Paint::Lit(0x58503c, 0.3), Paint::Lamp(0x3c4038, 0xffc060),
    // Grass, from its shine to its roots.
    Paint::Lit(0xd0c480, 0.), Paint::Lit(0xa8a05c, 0.), Paint::Lit(0x7c8048, 0.), Paint::Lit(0x5a643c, 0.), Paint::Lit(0x3c4a34, 0.), Paint::Lit(0x28342c, 0.),
    // Tansy.
    Paint::Lit(0xf0cc50, 0.), Paint::Lit(0xc09434, 0.), Paint::Lit(0x786428, 0.),
    // Trees; and the wood of the fence.
    Paint::Lit(0x6c6050, 0.), Paint::Lit(0x443c38, 0.), Paint::Lit(0x262428, 0.),
    Paint::Lit(0xa89478, 0.), Paint::Lit(0x746450, 0.), Paint::Lit(0x40383a, 0.),
    // Silver, from its shine to its hollows. By night it keeps some of the light of its marks.
    Paint::Lamp(0xffffff, 0xd4ecff), Paint::Lamp(0xdce4ec, 0x84a8cc), Paint::Lamp(0xacb8c6, 0x6c94bc), Paint::Lamp(0x76869a, 0x2e4c74),
    Paint::Lamp(0x465468, 0x1c3458), Paint::Lamp(0x222c3c, 0x0e1c38),
    // The guard, the rings and the wolves' heads: the same, darker.
    Paint::Lamp(0xecf2f6, 0xa8ccec), Paint::Lamp(0x9caab8, 0x80a4c8), Paint::Lamp(0x66748a, 0x2c4468), Paint::Lamp(0x3c485a, 0x1c3052), Paint::Lamp(0x1e2632, 0x0c162c),
    // Leather.
    Paint::Lamp(0x7c5c48, 0x40486c), Paint::Lamp(0x4c3830, 0x262c4c), Paint::Lamp(0x281e20, 0x12142a),
    // The marks, gold by day, that glow by night: faint and bright.
    Paint::Lamp(0xb08838, 0x4c94d0), Paint::Lamp(0xf0cc70, 0xe0f8ff),
    // The wolf's eyes, faint and bright; the crows.
    Paint::Lamp(0x902420, 0x902438), Paint::Lamp(0xe8402c, 0xff5c48), Paint::Depth(-0.1),
    // Smoke.
    Paint::Depth(0.55),
];
const MIST: u8 = PAINT;
const TOWER: u8 = PAINT + 4;
const THATCH: u8 = PAINT + 6;
const WALL: u8 = PAINT + 9;
const WINDOW: u8 = PAINT + 11;
const GRASS: u8 = PAINT + 12;
const BLOOM: u8 = PAINT + 18;
const TREE: u8 = PAINT + 21;
const WOOD: u8 = PAINT + 24;
const SILVER: u8 = PAINT + 27;
const IRON: u8 = PAINT + 33;
const GRIP: u8 = PAINT + 38;
const MARK: u8 = PAINT + 41;
const EYE: u8 = PAINT + 43;
const CROW: u8 = PAINT + 45;
const SMOKE: u8 = PAINT + 46;
/// A griffin, far off, over the hill.
const GRIFFIN: [&[&str]; 2] = [&["#.........#.", ".##.....##..", "..#######...", "...##.##....", "....#.#.....", ".....#......"], &["............", "##.......##.", ".#########..", "...##.##....", "....#.#.....", ".....#......"]];

// The sword is measured from an official wallpaper with both of Geralt's swords, turned upright, in its pixels:
// 0 is the top of the wolves' heads, and the middle. It is seen from near the guard there, so that the guard and
// the blade are drawn at 0.8 of what they measure, as in the pictures seen from afar.
const GUARD: f64 = 636.;
/// Where the groove in the blade ends.
const GROOVE: f64 = GUARD + 700.;
/// Where the blade goes into the ground; the longer part of it is below.
const SUNK: f64 = 1540.;
/// Half a wolf's head and its neck, that cross the other's; and what is in shade on it.
const HEAD: Shape = &[
    (0., 24.), (10., 10.), (26., 2.), (38., 3.), (43., -13.), (54., 8.), (66., 18.), (76., 27.), (77., 40.),
    (69., 53.), (62., 45.), (48., 47.), (37., 54.), (34., 70.), (30., 86.), (0., 86.),
];
const JAW: Shape = &[(77., 38.), (69., 53.), (62., 45.), (48., 47.), (37., 54.), (34., 70.), (22., 86.), (14., 86.), (20., 58.), (34., 40.), (56., 36.)];
/// An arm of the guard: down, a step, and on to its end.
const ARM: Shape = &[(50., 638.), (143., 730.), (143., 753.), (238., 852.), (230., 863.), (116., 767.), (112., 735.), (50., 692.)];
/// The medallion's right half, 0 at the top of its ears: spikes of fur, brow, and the open mouth.
const FUR: [Shape; 5] = [
    &[(10., 40.), (45., 8.), (40., 40.)], &[(20., 40.), (80., 34.), (30., 52.)], &[(16., 44.), (93., 58.), (22., 74.)],
    &[(12., 58.), (92., 112.), (18., 92.)], &[(8., 70.), (58., 139.), (12., 106.)],
];
const BROW: Shape = &[(0., 16.), (22., 18.), (48., 12.), (63., 0.), (60., 22.), (46., 34.), (22., 40.), (0., 50.)];
const MOUTH: Shape = &[(0., 50.), (9., 50.), (15., 64.), (17., 120.), (12., 150.), (0., 152.)];
/// How big the medallion is beside the sword: a little more than it should be, or it has no face.
const WOLF: f64 = 0.92;

/// Marks of three by three on the blade; they mean nothing.
const MARKS: [[u8; 3]; 6] = [[0b101, 0b010, 0b110], [0b011, 0b101, 0b001], [0b010, 0b101, 0b010], [0b110, 0b011, 0b100], [0b001, 0b111, 0b100], [0b101, 0b101, 0b010]];

/// The colour number at a point of the sword, its middle at 0; 0 is none.
fn sword(x: f64, y: f64) -> u8 {
    let (side, left) = (x.abs(), x < 0.);
    if y < 86. {
        return match () {
            _ if !inside(HEAD, side, y) => 0,
            _ if (52. ..60.).contains(&side) && (18. ..27.).contains(&y) => IRON + 4,
            // The mouth; and the line where the two necks cross.
            _ if side > 58. && (35. ..43.).contains(&y) => IRON + 4,
            _ if y > 34. && (x - (y - 58.) * 0.5).abs() < 5. => IRON + 4,
            _ if inside(JAW, side, y) => IRON + 3,
            _ if y < 14. || side > 60. => IRON,
            _ => IRON + 1 + !left as u8,
        };
    }
    // The rings: under the heads, thin, the thick one in the middle, and thin again.
    for (top, end, half) in [(86., 104., 34.), (146., 156., 34.), (324., 368., 56.), (566., 582., 42.)] {
        let u = (y - (top + end) * 0.5) / (end - top) * 2.;
        if u.abs() <= 1. && side < half * (1. - u * u * 0.12) {
            let v = 0.32 + x / half * 0.3 + u * 0.36;
            return IRON + (v * 5.).clamp(0., 4.) as u8;
        }
    }
    // The collar bends round the blade, and its lower rim is an arch.
    if side < 54. && (GUARD..GUARD + 64. - 18. * (1. - (side / 54.).powi(2)).sqrt()).contains(&y) {
        return if y < GUARD + 9. { IRON } else if x < -30. { IRON + 1 } else if x < 0. { IRON } else if x < 26. { IRON + 1 } else { IRON + 2 };
    }
    if side >= 50. && inside(ARM, side, y) {
        // Light on the upper edge of the arm, and shade under it.
        return match () {
            _ if !inside(ARM, side, y - 11.) => IRON + !left as u8,
            _ if !inside(ARM, side, y + 8.) => IRON + 4,
            _ => IRON + 2,
        };
    }
    if (86. ..GUARD).contains(&y) {
        // The grip swells to the ring in the middle.
        let half = if y < 324. { 29. + 3. * smooth(110., 260., y) + 11. * smooth(260., 324., y) } else { 42. - 4. * smooth(368., 460., y) };
        return match () {
            _ if side > half => 0,
            _ if (y - x * 0.45).rem_euclid(25.) < 9. || x > half * 0.55 => GRIP + 2,
            _ => GRIP + (x > -half * 0.45) as u8,
        };
    }
    let half = 46. - 3. * smooth(GUARD, SUNK, y);
    if y < GUARD || side > half {
        return 0;
    }
    if y < GUARD + 70. {
        return SILVER + 5;
    }
    // A face on each side of the groove, and below it only a ridge.
    let groove = if y < GROOVE { 15. } else { 15. * (1. - (y - GROOVE) / 30.) };
    match x {
        _ if x < -half + 9. => SILVER,
        _ if side < groove => SILVER + if x > 8. { 3 } else { 5 },
        _ if x < 0. => SILVER + 1,
        _ if x > half - 9. => SILVER + 2,
        _ => SILVER + 3,
    }
}

/// The same for the medallion.
fn wolf(x: f64, y: f64) -> u8 {
    let (side, right) = (x.abs(), (x > 0.) as u8);
    if (17. ..34.).contains(&side) && (36. ..52.).contains(&y) {
        return EYE + 1;
    }
    if inside(MOUTH, side, y) {
        return if y > 72. && side < 10. && y < 138. { IRON + 4 } else { SILVER + 1 + right };
    }
    if inside(BROW, side, y) {
        return SILVER + right;
    }
    let spike = FUR.iter().rev().find(|spike| inside(spike, side, y));
    // Each spike has a face that looks up and one that looks down.
    spike.map_or(0, |spike| if inside(spike, side, y + 9.) { IRON + right } else { IRON + 2 })
}

fn shade(v: f64, steps: u8, x: i32, y: i32) -> u8 {
    (v * steps as f64 + (dither(x, y) - 0.5) * 0.7).floor().clamp(0., steps as f64 - 1.) as u8
}

/// A hut in the mist: its thatch comes down low, and its gable is on the right.
fn hut(stage: &mut Stage, (x, foot): (i32, i32), half: f64, seed: f64) {
    let (high, wall) = (round(half * 1.05), round(half * 0.62));
    for j in -high..=wall {
        let k = (j + high) as f64 / high as f64;
        for i in round(-half * 1.2)..=round(half * 1.2) {
            let u = i as f64 / half;
            let y = foot - wall + j;
            // The ridge of the roof goes from the left to the gable.
            let (from, to) = (-0.75 - 0.4 * k, 0.3 + 0.8 * k);
            let gable = u > 0.3 - 0.55 * k;
            let cell = match j {
                _ if j <= 1 && u > from && u < to => THATCH + if gable { 2 } else { (hash(i as f64, seed + (j / 2) as f64) < 0.4 || k > 0.9) as u8 },
                _ if j > 1 && u.abs() < 0.92 => WALL + (gable || hash((i / 2) as f64, seed) < 0.3) as u8,
                _ => continue,
            };
            stage.set(x + i, y, cell);
        }
    }
    if hash(seed, 9.) < 0.8 {
        let wide = round(half * 0.2).max(1);
        stage.rect(x + round(half * 0.35), foot - round(wall as f64 * 0.75), wide, wide.max(round(half * 0.26)), WINDOW);
    }
}

/// A line of wood from one point to another.
fn beam(stage: &mut Stage, (x, y): (f64, f64), (tx, ty): (f64, f64), thick: f64) {
    let n = (tx - x).abs().max((ty - y).abs()).ceil();
    let wide = round(thick).max(1);
    for i in steps(0., n) {
        let (px, py) = (round(mix(x, tx, i / n)), round(mix(y, ty, i / n)));
        for j in 0..wide {
            let cell = WOOD + if wide > 1 { (j * 3 / wide) as u8 } else { 1 };
            if (tx - x).abs() > (ty - y).abs() { stage.set(px, py + j, cell) } else { stage.set(px + j, py, cell) }
        }
    }
}

/// A limb and all that grows on it, bent by a wind that always comes from the left.
fn limb(stage: &mut Stage, (mut x, mut y): (f64, f64), mut turn: f64, long: f64, thick: f64, seed: f64) {
    let n = long.ceil();
    for i in steps(0., n) {
        turn += (0.25 - turn) * 0.9 / n + (hash((i / 4.).floor(), seed) - 0.5) * 0.22;
        x += turn.cos();
        y += turn.sin();
        let wide = (thick * (1. - i / n * 0.45)).max(1.);
        for j in 0..round(wide) {
            let k = j as f64 / wide;
            stage.set(round(x - wide * 0.5) + j, round(y), TREE + if wide < 2. || k > 0.6 { 2 } else { (k > 0.25) as u8 });
            stage.set(round(x), round(y - wide * 0.5) + j, TREE + if wide < 2. || k > 0.5 { 2 } else { 1 });
        }
        // Twigs leave it all the way, more to the end.
        if long > 8. && i > n * 0.3 && i as i32 % (long / 5.).ceil().max(2.) as i32 == 0 {
            let up = if hash(i, seed + 1.) < 0.68 { -0.75 } else { 0.5 };
            limb(stage, (x, y), turn + up * (0.7 + hash(i, seed + 2.) * 0.6), long * (0.34 + hash(i, seed + 3.) * 0.24), wide * 0.55, seed * 1.7 + i + 5.);
        }
    }
}

/// Mist over the low land, as one wide picture that goes round.
struct Mist {
    first: i32,
    row: usize,
    cells: Vec<u8>,
}

impl Mist {
    fn new(w: i32, first: i32, rows: i32) -> Self {
        let row = w + w / 2;
        let wide = row as f64;
        let mut cells = vec![];
        for y in 0..rows {
            let there = (y as f64 / rows as f64 * PI).sin().sqrt();
            for x in 0..row {
                let at = |x: f64| fractal(x / 60., y as f64 / 9. + 40.);
                // Its end flows into its beginning.
                let v = mix(at(x as f64), at(x as f64 - wide), smooth(wide * 0.8, wide, x as f64));
                cells.push(((v * there - 0.3) * 9. + dither(x, y)).floor().clamp(0., 3.) as u8);
            }
        }
        Mist { first, row: row as usize, cells }
    }

    fn draw(&self, canvas: &mut Canvas, back: &[u8], now: f64, colour: u32) {
        let w = canvas.width as usize;
        let shift = self.row - 1 - (now * 3.) as usize % self.row;
        let to = colour.to_le_bytes();
        for (y, line) in self.cells.chunks_exact(self.row).enumerate() {
            for (x, v) in line[shift..].iter().chain(line).take(w).enumerate() {
                let i = (y + self.first as usize) * w + x;
                if *v > 0 && back[i] < GRASS && back[i] != WINDOW {
                    let old = canvas.pixels[i].to_le_bytes();
                    canvas.pixels[i] = pack(std::array::from_fn(|j| mix(old[j] as f64, to[j] as f64, *v as f64 * 0.25)));
                }
            }
        }
    }
}

/// A blade of grass, or a sprig of tansy.
struct Blade {
    x: f64,
    y: f64,
    tall: f64,
    cell: u8,
}

pub struct Witcher {
    stage: Stage,
    clouds: Bank,
    mist: Mist,
    /// The light behind the sword: its pixels, and how bright each is, up to 9.
    halo: Vec<(u32, u8)>,
    grass: Vec<Blade>,
    /// Every pixel of the sword, over the lights behind it.
    sword: Vec<usize>,
    /// The pixels of the marks, each with how far down the sword it is.
    marks: Vec<(usize, f64)>,
    /// The medallion: its pixels from the middle of its top, and their colour numbers.
    wolf: Vec<(i32, i32, u8)>,
    foot: (i32, i32),
    /// Where crows sit, and whether they look left.
    perches: Vec<(f64, f64, bool)>,
    /// The roofs that smoke.
    roofs: [(f64, f64); 2],
    tall: f64,
    floor: f64,
}

impl Witcher {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        // What is in the middle keeps its shape on a narrow or a very wide screen.
        let unit = wide.min(floor * 1.72);
        let mid = |x: f64| wide * 0.5 + x * unit;
        // What stands beside the sword is smaller where there is little room.
        let room = clamp(unit / floor * 0.6 + 0.1);
        let tall = floor * 0.66;
        let foot = (w / 2, round(floor * 0.795));
        let stand = foot.1 as f64;
        let horizon = round(floor * 0.74);
        let mut stage = Stage::new(w, h, horizon, &KEYS, &PAINTS);

        let k = floor / 294.;
        let ridge = |i: usize, x: f64| {
            let (base, high, step) = [(0.68, 0.2, 90.), (0.725, 0.15, 60.), (0.775, 0.12, 44.)][i];
            let seed = 3. + i as f64 * 7.;
            floor * (base + high * (0.42 - fractal((x - wide * 0.5) / step / k + seed, seed)))
        };
        stage.land(|x| ridge(0, x), MIST + 1);
        // A tower that nobody lives in, on the ridge.
        let (tx, high) = (round(mid(-0.17)), floor * 0.2 * room);
        let half = round(floor * 0.03 * room);
        let base = ridge(0, tx as f64) + floor * 0.03;
        for i in -half - 1..=half + 1 {
            let u = i as f64 / half as f64;
            // Its right side has come down; on the left some of the battlement stands.
            let gone = (smooth(-0.1, 0.9, u) * 0.4 + hash((i / 3) as f64, 8.) * 0.12) * high + if u < 0. && (i + half) / 2 % 2 == 1 { high * 0.06 } else { 0. };
            for y in round(base - high + gone)..=round(base) {
                let down = (y as f64 - base + high) / high;
                let window = (i == -half / 3 || i == -half / 3 + 1) && ((0.24..0.34).contains(&down) || (0.55..0.65).contains(&down));
                if i.abs() <= half || down > 0.85 || down < 0.13 {
                    stage.set(tx + i, y, if window { MIST } else { TOWER + (u + (dither(tx + i, y) - 0.5) * 0.5 > -0.1) as u8 });
                }
            }
        }
        stage.land(|x| ridge(1, x), MIST + 2);
        // A village, and bare trees behind it.
        for i in 0..w / 6 {
            let n = i as f64;
            let (x, high) = (round(n * 6. + hash(n, 70.) * 6.), floor * (0.015 + 0.045 * noise(n / 5. / k, 71.)) * (0.6 + hash(n, 72.) * 0.6));
            let top = round(ridge(1, x as f64) - high);
            stage.rect(x, top, 1, round(high) + 2, MIST + 2);
            // A crown without leaves is a haze of twigs.
            let r = high * 0.45;
            for (i, j) in (0..=round(r * 2.)).flat_map(|j| (round(-r)..=round(r)).map(move |i| (i, j))) {
                if (i as f64 / r * 1.2).hypot(j as f64 / r - 1.) < 1. && hash((x + i) as f64, (top + j) as f64) < 0.5 {
                    stage.set(x + i, top + j, MIST + 2);
                }
            }
        }
        let mut roofs = [(0., 0.); 2];
        for (i, (x, down, half)) in [(0.135, 0.0, 0.026), (0.315, 0.0, 0.03), (0.185, 0.02, 0.038), (0.262, 0.035, 0.044)].into_iter().enumerate() {
            let (px, half) = (mid(x), half * floor * clamp(room + 0.15));
            let foot = ridge(1, px) + down * floor;
            hut(&mut stage, (round(px), round(foot)), half, i as f64 * 3. + 1.);
            if i >= 2 {
                roofs[i - 2] = (px - half * 0.4, foot - half * 1.65);
            }
        }
        stage.land(|x| ridge(2, x).max(floor * 0.755), MIST + 3);

        // The top of the hill, where the sword is.
        let crest = |x: f64| {
            let u = (x - wide * 0.5) / unit;
            stand - floor * 0.035 + floor * 0.085 * smooth(0.06, 0.62, u.abs()) + (noise(x / 23., 6.) - 0.5) * floor * 0.016
        };
        // An old tree on the left and a small one on the right.
        let root = |x: f64| (mid(x), crest(mid(x)) + 5.);
        let oak = root(-0.4);
        limb(&mut stage, oak, -1.85, floor * 0.42 * room, floor * 0.05 * room, 11.);
        limb(&mut stage, (oak.0 - 2., oak.1), -2.3, floor * 0.3 * room, floor * 0.026 * room, 7.);
        limb(&mut stage, root(0.46), -1.6, floor * 0.24 * room, floor * 0.02 * room, 23.);

        for x in 0..w {
            let px = x as f64;
            let top = crest(px);
            for y in round(top)..h {
                let k = (y as f64 - top) / (h as f64 - top);
                let v = 0.24 + k * 0.62 + (fractal(px / 26., y as f64 / 7.) - 0.5) * 0.9;
                stage.set(x, y, GRASS + shade(v, 6, x, y));
            }
        }

        // A fence that nobody mends.
        let mut perches = vec![];
        let posts = [(0.15, 0.062, 0.006), (0.235, 0.078, -0.008), (0.32, 0.07, 0.016), (0.4, 0.085, -0.004), (0.49, 0.08, 0.01)].map(|(x, high, lean)| {
            let foot = (mid(x), crest(mid(x)) + floor * 0.02);
            (foot, (foot.0 + lean * floor, foot.1 - high * floor * room))
        });
        let (thick, on) = (floor * 0.012 * room, |post: ((f64, f64), (f64, f64)), k: f64| (mix(post.0 .0, post.1 .0, k), mix(post.0 .1, post.1 .1, k)));
        for (i, pair) in posts.windows(2).enumerate() {
            // The rails: whole, fallen at one end, or gone.
            for (from, to) in [&[(0.8, 0.78), (0.45, 0.42)][..], &[(0.75, 0.1)], &[(0.82, 0.8), (0.4, 0.44)], &[(0.42, 0.46)]][i] {
                beam(&mut stage, on(pair[0], *from), on(pair[1], *to), thick * 0.7);
            }
        }
        for (i, (foot, top)) in posts.into_iter().enumerate() {
            beam(&mut stage, foot, top, thick * 1.2);
            if i == 1 || i == 3 {
                perches.push((top.0 + thick * 0.5, top.1, i == 1));
            }
        }

        // The sword; the ground closes over it, unevenly.
        let s = tall / SUNK;
        let top = foot.1 - round(tall);
        let mut marks = vec![];
        let side = round(245. * s);
        for y in -2..=round(tall) {
            for x in -side..=side {
                // The middle of a pixel is the middle of the sword.
                let cell = most((x as f64 - 0.5) / s, y as f64 / s, 1. / s, sword);
                if cell != 0 && y as f64 <= tall - hash(x as f64, 58.) * 3. {
                    stage.set(foot.0 + x, top + y, cell);
                }
            }
        }
        // The marks are made of whole pixels: down the groove, and a few on the arms of the guard.
        let mut mark = |x: i32, y: i32| {
            let at = (top + y) * w + foot.0 + x;
            stage.set(foot.0 + x, top + y, MARK);
            marks.push((at as usize, y as f64 / tall));
        };
        let dot = round(s * 9.).max(1);
        let mut y = round((GUARD + 200.) * s);
        for n in 0.. {
            if y + 3 * dot > round(GROOVE * s) {
                break;
            }
            for (j, i) in (0..3 * dot).flat_map(|j| (0..3 * dot).map(move |i| (j, i))) {
                // Too small for shapes: a dash.
                let on = if s < 0.1 { i == 1 && j < 2 } else { MARKS[n % 6][(j / dot) as usize] >> (i / dot) & 1 == 1 };
                if on {
                    mark(i - 3 * dot / 2, y + j);
                }
            }
            y += 4 * dot + if n % 3 == 2 { 2 * dot } else { 0 };
        }
        for n in 0..4 {
            let (x, y) = (round((72. + n as f64 * 17.) * s), round((GUARD + 48. + n as f64 * 16.) * s));
            if s > 0.1 {
                mark(x, y);
                mark(-x, y);
            }
        }

        // The medallion, with a dark line round it, or it is lost on the blade.
        let size = s * WOLF;
        let edge = round(100. * size);
        let seen = |x: i32, y: i32| most((x as f64 - 0.5) / size, y as f64 / size, 1. / size, wolf);
        let mut medal = vec![];
        for (x, y) in (-1..=round(155. * size) + 1).flat_map(|y| (-edge..=edge).map(move |x| (x, y))) {
            let near = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(i, j)| seen(x + i, y + j) != 0);
            match seen(x, y) {
                0 if near => medal.push((x, y, IRON + 4)),
                0 => (),
                cell => medal.push((x, y, cell)),
            }
        }

        let sword = (0..stage.back.len()).filter(|i| (SILVER..EYE).contains(&stage.back[*i])).collect();

        // Grass that the wind goes through, from the far rows to the near ones.
        let mut grass = vec![];
        let rows = round(floor * 0.085).max(8);
        for row in 0..rows {
            let k = row as f64 / rows as f64;
            for i in 0..w / 7 {
                let n = (row * 1000 + i) as f64;
                let x = hash(n, 50.) * wide;
                let y = mix(crest(x) + 1., h as f64 + 6., k.powf(1.15)) + hash(n, 51.) * 3.;
                let bloom = noise(x / 34. + 5., y / 13.) > 0.6 && hash(n, 52.) < 0.75;
                let tall = floor * (0.018 + 0.05 * k) * (0.6 + hash(n, 53.) * 0.9) * if bloom { 0.8 } else { 1. };
                let cell = if bloom { BLOOM } else { GRASS + 1 + (hash(n, 54.) * 2.4 + k * 1.2) as u8 };
                grass.push(Blade { x, y, tall, cell });
            }
        }
        // Tufts at the foot of the sword.
        for i in 0..26 {
            let n = i as f64;
            let x = foot.0 as f64 + (n / 25. - 0.5) * 150. * s;
            grass.push(Blade { x, y: stand + (hash(n, 55.) * 16. - 4.) * s, tall: (46. + hash(n, 56.) * 62.) * s, cell: GRASS + 1 + (hash(n, 57.) * 3.) as u8 });
        }
        let mut halo = vec![];
        for (i, _) in stage.back.iter().enumerate().filter(|c| is_sky(&stage.back, c.0)) {
            let (x, y) = (i as i32 % w, i as i32 / w);
            let away = ((x - foot.0) as f64).hypot(y as f64 - stand + tall * 0.42) / floor / 0.52;
            let n = ((1. - away).max(0.).powi(2) * 6.75 + dither(x, y)).floor() as u8;
            if n > 0 {
                halo.push((i as u32, n));
            }
        }
        let clouds = Bank::new(w, horizon, (floor * 0.42, floor * 0.12), 7., |k| 0.66 - 0.32 * smooth(0.3, 0.95, k));
        let mist = Mist::new(w, round(floor * 0.63), round(floor * 0.2));
        Witcher { stage, clouds, mist, halo, grass, sword, marks, wolf: medal, foot, perches, roofs, tall, floor }
    }
}

impl Scene for Witcher {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        self.stage.canvas.sun_and_moon(&self.stage.back, self.stage.horizon, 0.9, h, self.stage.night);
        self.clouds.draw(&mut self.stage, 2.2);
        let Stage { canvas, back, lut, now, night, lamps, .. } = &mut self.stage;
        let (now, night, lamps) = (*now, *night, *lamps);
        let (wide, floor, tall) = (canvas.width as f64, self.floor, self.tall);
        let (x, y) = (self.foot.0 as f64, self.foot.1 as f64);

        // The storm is open behind the sword.
        let halo = mix3([120., 104., 66.], [30., 74., 88.], night);
        let halo: [Rgb; 10] = std::array::from_fn(|n| halo.map(|c| c * n as f64 / 9.));
        for (i, n) in &self.halo {
            canvas.add(*i as usize, halo[*n as usize]);
        }
        self.mist.draw(canvas, back, now, lut[MIST as usize]);

        // Crows go round over the hill, and two stay on the fence.
        let crow = lut[CROW as usize];
        for n in [0., 1., 2., 3., 4.] {
            let turn = now * (0.16 + hash(n, 60.) * 0.06) + n * 1.9;
            let px = x + turn.cos() * floor * (0.42 + n * 0.07);
            let py = floor * (0.2 + n * 0.035) + turn.sin() * floor * 0.07;
            // They flap for a while, and then glide.
            let up = if (now * 0.5 + n * 2.).sin() > 0. { (now * 8. + n).sin() * 1.6 } else { -0.6 };
            for i in [-3., -2., -1., 0., 1., 2., 3f64] {
                canvas.put_in_sky(back, px + i, py - up * i.abs() / 2., crow);
            }
            canvas.put_in_sky(back, px, py + 1., crow);
        }
        let sits: [&[&str]; 2] = [&["..##..", ".####.", "..###.", ".####.", "####..", "#.#..."], &["..##..", "..####", "..###.", ".####.", "####..", "#.#..."]];
        for (n, (px, py, left)) in self.perches.iter().enumerate() {
            let looks = noise(now * 0.4, 61. + n as f64) > 0.5;
            for (j, row) in sits[looks as usize].iter().enumerate() {
                for (i, _) in row.bytes().enumerate().filter(|c| c.1 == b'#') {
                    let i = if *left { 5 - i } else { i };
                    canvas.put(px - 3. + i as f64, py - 5. + j as f64, crow);
                }
            }
        }

        // Smoke of two hearths goes off with the wind.
        let smoke = lut[SMOKE as usize].to_le_bytes();
        for (n, (px, py)) in self.roofs.iter().enumerate() {
            for i in 0..round(floor * 0.13) {
                let k = i as f64 / (floor * 0.13);
                let sway = (k * 7. - now * 0.7 + n as f64 * 2.).sin() * floor * 0.008 * k + k * k * floor * 0.07;
                let half = 0.5 + k * floor * 0.014;
                for j in round(-half)..=round(half) {
                    let (sx, sy) = (round(px + sway) + j, round(*py) - i);
                    if sx < 0 || sx >= canvas.width || sy < 0 || (1. - k) * 1.1 < dither(sx, sy) {
                        continue;
                    }
                    let at = (sy * canvas.width + sx) as usize;
                    if back[at] < THATCH {
                        let old = canvas.pixels[at].to_le_bytes();
                        canvas.pixels[at] = pack(std::array::from_fn(|j| mix(old[j] as f64, smoke[j] as f64, 0.55)));
                    }
                }
            }
        }

        // Light of the marks on the mist and the grass.
        let breath = 0.75 + 0.25 * (now * 0.8).sin();
        canvas.glow(x, y - tall * 0.3, round(tall * 0.4), [26., 54., 84.], 0.6 * lamps * breath);
        canvas.glow(x, y + tall * 0.02, round(tall * 0.26), [26., 54., 74.], 0.5 * lamps);
        for i in &self.sword {
            canvas.pixels[*i] = lut[back[*i] as usize];
        }

        // A light runs slowly down the marks.
        let (faint, bright) = (lut[MARK as usize].to_le_bytes(), lut[MARK as usize + 1].to_le_bytes());
        for (i, down) in &self.marks {
            let v = 0.55 + 0.45 * (now * 0.9 - down * 9.).sin();
            canvas.pixels[*i] = pack(std::array::from_fn(|j| mix(faint[j] as f64, bright[j] as f64, v)));
        }
        for n in 0..4 {
            let down = (GUARD + 250. + n as f64 * 130.) / SUNK;
            canvas.glow(x, y - tall + down * tall, round(tall * 0.075).max(2), [24., 52., 84.], (0.55 + 0.45 * (now * 0.9 - down * 9.).sin()) * lamps * 0.6);
        }

        // The medallion hangs from the arms of the guard, and the wind moves it.
        let s = tall / SUNK;
        let sway = ((now * 1.3).sin() * 0.6 + (now * 0.47 + 1.).sin() * 0.4) * 16. * s;
        let (mx, my) = (round(x + sway), round(y - tall + (GUARD + 122.) * s));
        for side in [-1., 1.] {
            let (from, to) = ((x + side * 62. * s, y - tall + (GUARD + 40.) * s), (mx as f64 + side * 10. * s, my as f64 + 12. * s));
            let n = (to.1 - from.1).abs().max((to.0 - from.0).abs()).ceil();
            for i in steps(0., n) {
                let k = i / n;
                let cell = IRON + if i as i32 % 2 == 0 { 2 } else { 4 };
                canvas.put(mix(from.0, to.0, k), mix(from.1, to.1, k) + (k * PI).sin() * 10. * s, lut[cell as usize]);
            }
        }
        for (i, j, cell) in &self.wolf {
            canvas.put((mx + i) as f64, (my + j) as f64, lut[*cell as usize]);
        }
        canvas.glow(mx as f64, my as f64 + 44. * WOLF * s, round(60. * s).max(2), [70., 14., 10.], lamps * (0.6 + 0.3 * (now * 0.6).sin()));

        // Gusts run over the grass from the left, and it shines where it bends.
        for Blade { x, y, tall, cell } in &self.grass {
            let gust = noise((x - now * 46.) / 64., y / 40.);
            let bend = 0.15 + gust * 0.95 + (now * 5. + x).sin() * 0.06;
            let shine = (gust > 0.62) as u8;
            let n = round(*tall).max(2);
            for i in 0..n {
                let k = i as f64 / n as f64;
                let cell = match *cell {
                    BLOOM if k > 0.45 => BLOOM + (i % 2) as u8 + 1 - shine,
                    BLOOM => GRASS + 4,
                    _ if k < 0.35 => cell + 1,
                    _ => cell - shine,
                };
                let px = x + bend * k * k * tall;
                if px < wide {
                    canvas.put(px, y - i as f64 * (1. - bend * k * 0.25), lut[cell as usize]);
                }
            }
        }

        // A griffin crosses the sky, the way they do over Velen.
        let t = now % 34.;
        if t < 11. {
            let s = (floor / 160.).clamp(1.6, 2.6);
            let x = -28. + t / 11. * (wide + 56.);
            let y = floor * 0.11 + (t * 0.8).sin() * 4.;
            // By day a dark hide; by night the moon catches the wings.
            let hide = pack(mix3([28., 26., 32.], [176., 190., 214.], night));
            for (j, row) in GRIFFIN[(t * 6.) as usize & 1].iter().enumerate() {
                for (i, c) in row.bytes().enumerate() {
                    if c != b'#' {
                        continue;
                    }
                    for a in 0..round(s) {
                        for b in 0..round(s) {
                            canvas.put_in_sky(back, x + i as f64 * s + a as f64, y + j as f64 * s + b as f64, hide);
                        }
                    }
                }
            }
        }
    }
}
