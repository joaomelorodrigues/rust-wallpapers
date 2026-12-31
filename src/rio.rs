//! Rio de Janeiro over Guanabara bay, as it is seen from Niteroi: the Sugarloaf at the left, Corcovado at the right.

use crate::art::*;
use crate::stage::*;
use std::f64::consts::{PI, TAU};

const NIGHT: Key = Key {
    hour: 0., sky: [0x060a22, 0x0c1636, 0x15264e, 0x243c68, 0x3c5680], far: 0x2a446c, near: 0x060e1e,
    cloud: [0x142444, 0x34507c], light: [0.2, 0.28, 0.46],
};
const NOON: Key = Key {
    hour: 9.5, sky: [0x1c74c8, 0x3494dc, 0x64b8ea, 0x9cd8f0, 0xd4f0f0], far: 0x9ccce0, near: 0x1c4c40,
    cloud: [0xb8dcf0, 0xffffff], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key {
        hour: 7., sky: [0x3c5c9c, 0x6c80b8, 0xb498bc, 0xf0aca8, 0xffd8b0], far: 0xd0a0b4, near: 0x2c3850,
        cloud: [0xb88cb0, 0xffd4c0], light: [1., 0.82, 0.76],
    },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key {
        hour: 18.2, sky: [0x34508c, 0x7c689c, 0xd8806c, 0xfca050, 0xffd070], far: 0xe0945c, near: 0x38283c,
        cloud: [0xb46468, 0xffc070], light: [1., 0.74, 0.5],
    },
    Key {
        hour: 19.8, sky: [0x1a1c4c, 0x3c2c6c, 0x803c7c, 0xc85474, 0xf48860], far: 0x8c4874, near: 0x181434,
        cloud: [0x582c64, 0xd46078], light: [0.56, 0.42, 0.56],
    },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];
const PAINTS: [Paint; 72] = [
    // Three ranges far away.
    Paint::Depth(0.92), Paint::Depth(0.84), Paint::Depth(0.76),
    // Forest from light to shade: on Tijuca, on Corcovado and the hills beside it, on the hills of the shore, and nearest.
    Paint::Lit(0x86b878, 0.58), Paint::Lit(0x68a068, 0.58), Paint::Lit(0x4c8458, 0.58), Paint::Lit(0x3a6c50, 0.58),
    Paint::Lit(0x84b45c, 0.34), Paint::Lit(0x5c984c, 0.34), Paint::Lit(0x3e7a44, 0.34), Paint::Lit(0x285c3c, 0.34),
    Paint::Lit(0x84b04c, 0.18), Paint::Lit(0x58923e, 0.18), Paint::Lit(0x387438, 0.18), Paint::Lit(0x205434, 0.18),
    Paint::Lit(0x7ca844, 0.08), Paint::Lit(0x508838, 0.08), Paint::Lit(0x306834, 0.08), Paint::Lit(0x1a4a30, 0.08),
    // Granite: the Sugarloaf's, and Corcovado's farther off.
    Paint::Lit(0xdcbc9c, 0.08), Paint::Lit(0xbc9880, 0.08), Paint::Lit(0x987868, 0.08), Paint::Lit(0x745c58, 0.08), Paint::Lit(0x54464a, 0.08),
    Paint::Lit(0xccb09c, 0.32), Paint::Lit(0xa88c80, 0.32), Paint::Lit(0x847070, 0.32), Paint::Lit(0x645860, 0.32), Paint::Lit(0x504a54, 0.32),
    // Soapstone, which has floodlights by night, and what it stands on.
    Paint::Lamp(0xf4eee0, 0xfffcec), Paint::Lamp(0xd8d4c8, 0xe0dcc4), Paint::Lamp(0xa4a8a8, 0xb0b0a4), Paint::Lamp(0x8c9094, 0xa09478),
    Paint::Lit(0x4c4c50, 0.1), Paint::Lit(0x34363c, 0.1),
    // Walls of the blocks, each with its shade, and their windows by day.
    Paint::Lit(0xfcf8f0, 0.1), Paint::Lit(0xc8ccd4, 0.12), Paint::Lit(0xf4e8d4, 0.1), Paint::Lit(0xc4b8ac, 0.12), Paint::Lit(0xe4ecf0, 0.14), Paint::Lit(0xb0c0cc, 0.14),
    Paint::Lit(0x8898a8, 0.14),
    // Houses of the favela, and their shade.
    Paint::Lit(0xe07850, 0.06), Paint::Lit(0xf0c450, 0.06), Paint::Lit(0x54a4c8, 0.06), Paint::Lit(0xf09898, 0.06), Paint::Lit(0xf4ece0, 0.06), Paint::Lit(0x78bc94, 0.06),
    Paint::Lit(0x74504c, 0.06),
    // Sand: far, near and wet.
    Paint::Lit(0xf8e4b4, 0.06), Paint::Lit(0xfce8b8, 0.), Paint::Lit(0xecd098, 0.), Paint::Lit(0xc4a478, 0.),
    // The promenade: white stone, black stone, and its kerb.
    Paint::Lamp(0xf4f0e4, 0x807468), Paint::Lamp(0xdcd6cc, 0x685e58), Paint::Lamp(0x3c3c48, 0x20202c), Paint::Lit(0xb8b0a8, 0.),
    // Water: what is mixed into the sky far out and near by, and foam.
    Paint::Lit(0x1c84b8, 0.46), Paint::Lit(0x0c6088, 0.1), Paint::Lit(0x48c8c0, 0.), Paint::Lit(0xffffff, 0.), Paint::Lit(0xc0ece8, 0.),
    // Palms: trunk, and leaves from light to shade.
    Paint::Lit(0xa88c6c, 0.), Paint::Lit(0x6c5448, 0.), Paint::Lit(0x9cc048, 0.), Paint::Lit(0x4c8c38, 0.), Paint::Lit(0x245c34, 0.),
    // Steel, a dark for birds, and a hull.
    Paint::Lit(0x4c545c, 0.06), Paint::Depth(-0.2), Paint::Lit(0xf8f8f4, 0.), Paint::Lit(0x3c7ca4, 0.), Paint::Lamp(0xf4f4ec, 0xffecb0),
];
const FAR: u8 = PAINT;
const FOREST: u8 = PAINT + 3;
const ROCK: u8 = PAINT + 19;
const CLIFF: u8 = PAINT + 24;
const STATUE: u8 = PAINT + 29;
const PLINTH: u8 = PAINT + 33;
const BLOCK: u8 = PAINT + 35;
const PANE: u8 = PAINT + 41;
const HOUSE: u8 = PAINT + 42;
const EAVE: u8 = PAINT + 48;
const SAND: u8 = PAINT + 49;
const PAVING: u8 = PAINT + 53;
const KERB: u8 = PAINT + 56;
const SEA: u8 = PAINT + 57;
const FOAM: u8 = PAINT + 60;
const TRUNK: u8 = PAINT + 62;
const LEAF: u8 = PAINT + 64;
const STEEL: u8 = PAINT + 67;
const BIRD: u8 = PAINT + 68;
const HULL: u8 = PAINT + 69;
const LAMP: u8 = PAINT + 71;

/// Hills, by where they are from the middle and how high over the water, at 294 rows. Order and heights are those of the
/// terrain as seen from Boa Viagem in Niteroi, 5 km from the Sugarloaf; the gaps between them are narrower.
type Hill = &'static [(f64, f64)];
const OCEAN: Hill = &[
    (-330., 0.), (-310., 7.), (-296., 10.), (-280., 5.), (-268., 8.), (-250., 3.), (-236., 0.),
    (-20., 0.), (0., 22.), (20., 34.), (40., 28.), (70., 38.), (100., 30.), (400., 30.),
];
const TIJUCA: Hill = &[
    (90., 30.), (140., 62.), (160., 80.), (176., 91.), (188., 99.), (196., 102.), (206., 98.), (222., 95.), (240., 90.), (256., 92.), (274., 84.),
    (300., 70.), (330., 74.), (360., 60.), (420., 66.), (480., 50.),
];
const CORCOVADO: Hill = &[
    (40., 10.), (60., 38.), (76., 48.), (90., 58.), (101., 70.), (109., 84.), (115., 97.), (120., 106.), (125., 110.), (136., 110.), (141., 105.),
    (147., 97.), (156., 89.), (170., 82.), (184., 77.), (204., 68.), (230., 58.), (260., 52.), (300., 46.), (400., 36.),
];
const CABRITOS: Hill = &[
    (-24., 0.), (-6., 24.), (4., 36.), (12., 40.), (20., 40.), (28., 50.), (36., 60.), (42., 63.), (48., 61.),
    (56., 49.), (62., 40.), (70., 42.), (78., 40.), (92., 20.), (100., 0.),
];
const MARTA: Hill = &[
    (30., 0.), (44., 13.), (56., 26.), (66., 40.), (75., 54.), (82., 62.), (88., 65.), (94., 63.), (102., 54.), (112., 43.), (126., 34.), (142., 29.),
    (160., 31.), (178., 42.), (196., 52.), (210., 55.), (224., 51.), (244., 40.), (270., 34.), (310., 42.), (350., 30.), (500., 34.),
];
const URCA: Hill = &[
    (-120., 6.), (-94., 32.), (-84., 41.), (-74., 47.), (-60., 50.), (-46., 50.), (-32., 53.), (-18., 55.),
    (-6., 52.), (4., 45.), (14., 33.), (24., 20.), (34., 9.), (44., 2.), (48., 0.),
];
const SUGARLOAF: Hill = &[
    (-206., 0.), (-198., 6.), (-190., 13.), (-184., 26.), (-179., 40.), (-173., 55.), (-166., 70.), (-158., 82.), (-149., 91.), (-140., 96.), (-132., 98.), (-124., 97.),
    (-115., 92.), (-106., 83.), (-98., 71.), (-91., 58.), (-85., 45.), (-79., 32.), (-70., 20.), (-58., 11.), (-44., 5.), (-30., 0.),
];
fn height(hill: Hill, u: f64) -> f64 {
    if u >= hill[hill.len() - 1].0 {
        return hill[hill.len() - 1].1;
    }
    hill.windows(2).find(|p| (p[0].0..p[1].0).contains(&u)).map_or(hill[0].1, |p| mix(p[0].1, p[1].1, (u - p[0].0) / (p[1].0 - p[0].0)))
}
/// Where the cable goes from and to, as the hills are measured.
const CABLE: [(f64, f64); 2] = [(-20., 59.), (-128., 102.)];
const CORCOVADO_TOP: (f64, f64) = (130., 109.);

/// Half of the statue, 100 from its crown to its feet: 30 m, by 28 m from hand to hand.
const HALVES: [Shape; 4] = [
    &[(0., 0.), (3., 0.6), (5., 4.), (5.4, 15.), (0., 17.)],
    // An arm, its hand, and the sleeve that hangs from it.
    &[(0., 15.), (12., 15.5), (30., 17.), (40., 17.6), (47., 16.), (51.6, 17.6), (47., 20.6), (39., 21.6), (33., 28.), (22., 31.), (13., 34.), (0., 40.)],
    &[(0., 15.), (13., 17.), (14., 50.), (12.6, 72.), (0., 80.)],
    &[(0., 60.), (12.4, 62.), (12.4, 100.), (0., 100.)],
];

const CAR: &[&str] = &["...###...", "....#....", "....#....", "...#.#...", "..#...#..", ".OOOOOOO.", "O#######O", "O#######O", "OOOOOOOOO", ".OOOOOOO."];
const SMALL_CAR: &[&str] = &["..#..", ".OOO.", "O###O", "OOOOO"];
/// Frigatebirds: long wings with an elbow, and a forked tail.
const FRIGATE: [&[&str]; 2] = [
    &["...##.......##...", ".####.......####.", "##..###...###..##", "......#####......", ".......###.......", "........#........", ".......#.#......."],
    &[".................", "...###.....###...", ".#######.#######.", "##....#####....##", ".......###.......", "........#........", ".......#.#......."],
];
const SAIL: &[&str] = &["....|....", "...o|....", "...o|o...", "..oo|oo..", "..oo|oo..", ".ooo|ooo.", "....|....", "HHHHHHHHH", ".bbbbbbb."];
const YACHT: &[&str] = &["..|..", "..|..", "..|..", "HHHHH", ".bbb."];
const FERRY: &[&str] = &[
    "......HH............", "....HHHHHHHHHHHH....", "...HwHwHwHwHwHwHH...", ".HHHHHHHHHHHHHHHHHH.",
    ".HwHwHwHwHwHwHwHwHH.", "bbbbbbbbbbbbbbbbbbbb", ".bbbbbbbbbbbbbbbbbb.",
];

struct Window {
    at: usize,
    who: f64,
    light: u32,
}
struct Palm {
    x: f64,
    top: f64,
    /// How long its leaves are.
    reach: f64,
    seed: f64,
}

pub struct Rio {
    stage: Stage,
    clouds: Bank,
    windows: Vec<Window>,
    /// Lamps along the far shore.
    lamps: Vec<(i32, i32)>,
    /// Those of the promenade: where, and how tall.
    posts: Vec<(i32, i32)>,
    palms: Vec<Palm>,
    /// Where the water begins under each column, and where it ends on the sand if no wave comes.
    shore: Vec<i32>,
    beach: Vec<f64>,
    /// How big far things are, and near ones.
    k: f64,
    near: f64,
    sea: f64,
    cx: f64,
}

/// A step of `of` shades, 0 the first and lightest.
fn shade(v: f64, of: u8, x: i32, y: i32) -> u8 {
    (v * of as f64 + dither(x, y) - 0.5).floor().clamp(0., of as f64 - 1.) as u8
}
/// How dark woods are at a place: crowns in clumps, and valleys that run down.
fn woods(x: f64, d: f64, slope: f64, k: f64) -> f64 {
    let (x, d) = (x / k, d / k);
    let folds = noise(x / 15. + d * 0.012, d / 60. + 3.) - 0.5;
    let crowns = noise(x / 3.4 * k.min(1.), d / 2.6 * k.min(1.)) - 0.5;
    0.46 - (slope * 0.17).clamp(-0.22, 0.22) + folds * 0.62 + crowns * 0.42 + (d / 90.).min(0.2) - 0.24 * (1. - smooth(0., 5., d))
}
fn on_cable(t: f64) -> (f64, f64) {
    let [a, b] = CABLE;
    (mix(a.0, b.0, t), mix(a.1, b.1, t) - 13. * 4. * t * (1. - t))
}

impl Rio {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        let cx = (w / 2) as f64;
        // Hills keep their shape; near things follow the height of the screen.
        let k = (floor / 294.).min(wide / 372.);
        let near = (floor / 294.).min(wide / 250.);
        let sea = (floor * 0.665).round();
        let mut stage = Stage::new(w, h, sea as i32, &KEYS, &PAINTS);
        let top = |hill: Hill, x: f64| {
            let h = height(hill, (x - cx) / k);
            if h <= 0. { sea } else { sea - h * k - noise(x / 3., hill[0].0) * 2.2 * k.max(0.6) }
        };
        let slope = |hill: Hill, x: f64| (-3..3).map(|i| { let u = (x - cx) / k + i as f64 * 7.; height(hill, u + 7.) - height(hill, u) }).sum::<f64>() / 42.;

        for x in 0..w {
            let px = x as f64;
            let y = round(top(OCEAN, px));
            stage.rect(x, y, 1, sea as i32 - y, FAR + ((px - cx) > -100. * k) as u8);
        }
        for (hill, row) in [(TIJUCA, 0), (CABRITOS, 1), (CORCOVADO, 1), (MARTA, 2), (URCA, 2), (SUGARLOAF, 3)] {
            for x in 0..w {
                let px = x as f64;
                let (u, lean) = ((px - cx) / k, slope(hill, px));
                if hill == CABRITOS && u > 100. || u < hill[0].0 {
                    continue;
                }
                let peak = top(hill, px);
                for y in round(peak)..sea as i32 {
                    let (d, up) = (y as f64 - peak, (sea - y as f64) / k);
                    let green = woods(px, d, lean, k);
                    let mut cell = FOREST + row * 4 + shade(green, 4, x, y);
                    // Bare rock comes down in streaks, lit from the left.
                    let streak = noise(u / 2.6, up / 34.) * 0.5 + noise(u / 7. + 9., up / 16.) * 0.5;
                    if hill == SUGARLOAF {
                        let foot = 20. + noise(u / 9., 4.) * 16. + smooth(-112., -84., u) * 16.;
                        let ledge = noise(u / 9. + 40., (up + u * 0.35) / 3.2) > 0.86 && u > -160.;
                        let cap = d < (3. + noise(u / 5., 8.) * 5.) * k && (-152. ..-108.).contains(&u);
                        if up > foot && !cap && !ledge {
                            let v = 0.12 + smooth(-172., -92., u) * 0.52 + (streak - 0.5) * 0.7 + smooth(60., 20., up) * 0.1;
                            cell = ROCK + shade(v, 5, x, y);
                        }
                    } else if hill == CORCOVADO {
                        let out = ((u - 128.) / 18.).powi(2) + ((up - 82.) / 24.).powi(2) + (noise(u / 5., up / 7.) - 0.5) * 0.7;
                        if out < 0.9 && d > 4. * k {
                            cell = CLIFF + shade(0.1 + smooth(112., 146., u) * 0.45 + (streak - 0.5) * 0.8, 5, x, y);
                        }
                    }
                    stage.set(x, y, cell);
                }
            }
        }

        // The shore bends towards us at its right.
        let bend = |x: f64| ((x - cx) / k - 20.).max(0.) / 220.;
        let shore: Vec<i32> = (0..w).map(|x| round(sea + (13. * bend(x as f64).powf(1.5)).min(24.) * k)).collect();
        let mut windows = vec![];
        let mut town = |stage: &mut Stage, x: i32, foot: i32, wide: i32, tall: i32, n: f64| {
            let wall = BLOCK + 2 * (hash(n, 9.) * 3.) as u8;
            let top = foot - tall;
            stage.rect(x, top, wide, tall, wall);
            stage.rect(x + wide - 1 - wide / 7, top, 1 + wide / 7, tall, wall + 1);
            if wide > 4 {
                stage.rect(x + 1, top - 1, 2, 1, wall + 1);
            }
            for wy in (top + 2..foot - 1).step_by(2) {
                for wx in (x + 1..x + wide - 1 - wide / 7).step_by(2) {
                    if wx >= 0 && wx < w && wy >= 0 {
                        stage.set(wx, wy, PANE);
                        let light = [0xffd890, 0xffc060, 0xfff0c8, 0xffe0a0][(hash(wx as f64, wy as f64) * 4.) as usize];
                        windows.push(Window { at: (wy * w + wx) as usize, who: hash(wx as f64 * 3.1, wy as f64 * 1.7), light });
                    }
                }
            }
        };
        // White blocks in two rows, higher where they are nearer.
        for row in 0..2 {
            let mut x = round(cx + (30. - row as f64 * 2.) * k);
            while x < w {
                let n = x as f64 * 1.7 + row as f64 * 300.;
                let size = k.max(0.55) * (1. + 0.55 * bend(x as f64).min(1.5));
                let (across, tall) = (round((4. + hash(n, 1.) * 5.) * size).max(3), round((7. + hash(n, 2.).powi(2) * 15. - row as f64 * 2.) * size).max(4));
                let foot = shore[x.clamp(0, w - 1) as usize] - 2 - (1 - row) * round(3. * k);
                if hash(n, 3.) > 0.2 {
                    town(&mut stage, x, foot, across, tall, n);
                }
                x += across + (hash(n, 4.) * 2.4) as i32;
            }
        }
        // The favela climbs the hill: house upon house, those lower down in front.
        let (hw, hh) = (round(4.4 * k).max(2), round(3.6 * k).max(2));
        for row in 0..12 {
            let up = 54. - row as f64 * 3.;
            let half = 6. + row as f64 * 1.5 + hash(row as f64, 6.) * 6.;
            for i in -6..=6 {
                let n = (row * 20 + i) as f64;
                let middle = 87. + (row as f64 * 0.7).sin() * 3.;
                let u = middle + i as f64 * 4.5 + hash(n, 11.) * 2.;
                if (u - middle).abs() > half || hash(n, 12.) < 0.14 {
                    continue;
                }
                let (x, y) = (round(cx + u * k), round(sea - (up + hash(n, 13.) * 2.) * k));
                stage.rect(x, y, hw, hh, HOUSE + (hash(n, 14.) * 6.) as u8);
                // No room for eaves on the smallest.
                if hw > 2 {
                    stage.rect(x + hw - 1, y, 1, hh, EAVE);
                    stage.rect(x, y - 1, hw, 1, if hash(n, 15.) > 0.5 { EAVE } else { HOUSE });
                }
                let at = (x + (hw > 3) as i32, y + hh / 2);
                if at.0 >= 0 && at.0 < w {
                    stage.set(at.0, at.1, PANE);
                    windows.push(Window { at: (at.1 * w + at.0) as usize, who: hash(n, 16.) * 0.7, light: if hash(n, 17.) > 0.3 { 0xffb858 } else { 0xfff0c8 } });
                }
            }
        }
        windows.retain(|v| stage.back[v.at] == PANE);

        // Trees and a strip of sand in front of the houses, and then water.
        for x in 0..w {
            let u = (x as f64 - cx) / k;
            let y = shore[x as usize];
            if u > 36. {
                let tall = round((1.4 + noise(x as f64 / 2.6, 7.) * 3.4) * k.max(0.6));
                for j in 0..tall {
                    stage.set(x, y - 1 - round(k) - j, FOREST + 12 + shade(1. - j as f64 / tall as f64, 4, x, j));
                }
                stage.rect(x, y - 1 - round(k), 1, 1 + round(k), SAND);
            } else if (-206. ..40.).contains(&u) {
                stage.set(x, y - 1, ROCK + 3 + (hash(x as f64, 5.) * 2.) as u8);
            }
            stage.rect(x, y, 1, h - y, SEA);
        }
        let lamps = (0..).map(|i| cx + (40. + i as f64 * 6.5) * k.max(0.75)).take_while(|x| *x < wide).map(|x| (x as i32, shore[x as usize] - 2)).collect();

        // The statue stands sharp on its rock, a good deal bigger than it is from here.
        let (sx, foot) = (round(cx + CORCOVADO_TOP.0 * k) as f64 + 0.5, round(sea - CORCOVADO_TOP.1 * k) as f64);
        let tall = (29. * k).max(18.);
        let base = round(tall * 0.2);
        let r = round(tall * 0.17);
        stage.rect(sx as i32 - r, foot as i32 - base, 2 * r + 1, base + 3, PLINTH);
        stage.rect(sx as i32 + 1, foot as i32 - base + 1, r, base + 2, PLINTH + 1);
        for y in 0..round(tall) {
            for i in -round(tall * 0.54)..=round(tall * 0.54) {
                let unit = 100. / tall;
                // On a small screen its head is a little bigger, or it would be one pixel.
                let head = if tall < 24. && (y as f64) * unit < 15. { 0.65 } else { 1. };
                let seen = most((i.abs() as f64 - 0.5) * unit, y as f64 * unit, unit, |x, y| HALVES.iter().any(|part| inside(part, x.abs() * head, y)) as u8);
                if seen != 0 {
                    let (u, v) = (i as f64 * unit, y as f64 * unit);
                    let under = u.abs() > 14. && v > 22.;
                    // Folds of the robe, and shade at the right and under the arms.
                    let fold = v > 48. && round(u + v * 0.16) % 9 < 3 && tall > 24.;
                    let cell = if u > 8. && v > 30. { 2 } else if under { 2 } else if fold { 1 } else if u > 1. && v > 6. && v < 14. { 1 } else { 0 };
                    stage.set(sx as i32 + i, foot as i32 - base - round(tall) + y, STATUE + cell);
                }
            }
        }

        // Both stations, and the cable between them.
        for (i, (u, up)) in CABLE.into_iter().enumerate() {
            let (x, y) = (round(cx + u * k), round(sea - up * k));
            let half = round(if i == 0 { 7. } else { 5. } * k).max(2);
            stage.rect(x - half, y, 2 * half + 1, round(3. * k).max(2) + 2, BLOCK);
            stage.rect(x - half, y + 1 + round(k), 2 * half + 1, 1, PANE);
            stage.rect(x - half - 1, y - 1, 2 * half + 3, 1, STEEL);
        }
        for i in 0..=400 {
            let (u, up) = on_cable(i as f64 / 400.);
            stage.set(round(cx + u * k), round(sea - up * k), STEEL);
        }

        // The beach this side, and its promenade of black and white waves.
        let (sand, walk) = (sea + (floor - sea) * 0.55, floor - 23. * near);
        let beach: Vec<f64> = (0..w).map(|x| sand + ((x as f64 / wide - 0.62) * 2.).powi(2) * 7. * near + noise(x as f64 / 40., 3.) * 2.).collect();
        for x in 0..w {
            let y = round(beach[x as usize]);
            for y in y..h {
                let v = 0.6 - (y as f64 - beach[x as usize]) / (10. * near) + noise(x as f64 / 9., y as f64 / 2.) * 0.5;
                stage.set(x, y, SAND + 1 + shade(v, 2, x, y));
            }
        }
        // The same waves on every screen, as many rows as there are for them.
        let deep = (h as f64 - walk) * 0.65;
        let band = 0.105;
        for y in round(walk)..h {
            let far = deep / (deep + y as f64 - walk);
            for x in 0..w {
                // It widens less than it should: true to the eye, a wide screen would show a star.
                let across = (x as f64 - cx) * far.powf(0.4) / deep / 1.4;
                let v = far / band + (across * TAU).sin() * 0.5;
                let black = v.rem_euclid(2.) < 1.;
                let worn = hash(x as f64, y as f64) > 0.9;
                stage.set(x, y, if black { PAVING + 2 } else { PAVING + worn as u8 });
            }
        }
        stage.rect(0, round(walk) - 1, w, 2, KERB);

        let mut posts = vec![];
        for v in [0.31, 0.69] {
            let (x, foot, tall) = (round(wide * v), round(walk) + 1, round(34. * near));
            stage.rect(x, foot - tall, 1, tall, STEEL);
            stage.rect(x - round(4. * near), foot - tall, 2 * round(4. * near) + 1, 1, STEEL);
            posts.push((x, foot - tall + 1));
        }
        // Coconut palms lean out of the way of the view.
        let mut palms = vec![];
        for (i, (v, foot, tall, lean)) in [(0.015, 8., 118., 9.), (0.1, 2., 82., -8.), (0.925, 1., 74., 9.), (0.985, 9., 128., -7.)].into_iter().enumerate() {
            let foot = walk + foot * near;
            let tall = tall * near;
            for j in 0..=round(tall) {
                let t = j as f64 / tall;
                let half = (mix(2.1, 1., t) + if t < 0.06 { 1. } else { 0. }) * near;
                let x = wide * v + lean * near * t.powf(1.7);
                for i in -round(half)..=round(half) {
                    let ring = j % 4 == 0 || i as f64 > half * 0.3;
                    stage.set(round(x) + i, round(foot) - j, TRUNK + ring as u8);
                }
            }
            palms.push(Palm { x: wide * v + lean * near, top: foot - tall, reach: (33. + (i % 2) as f64 * 3.) * near, seed: i as f64 });
        }
        // Few clouds at the height of the statue.
        let clouds = Bank::new(w, sea as i32, (52., 11.), 12.7, |v| 0.42 - 0.24 * smooth(0.12, 0.28, v) + 0.3 * smooth(0.42, 0.75, v));
        Rio { clouds, stage, windows, lamps, posts, palms, shore, beach, k, near, sea, cx }
    }

    /// Draws a boat where there is water, `x` its middle and `y` its lowest row.
    fn boat(&mut self, rows: &[&str], x: f64, y: f64, lit: f64) {
        let Stage { canvas, back, lut, .. } = &mut self.stage;
        for (j, row) in rows.iter().enumerate() {
            for (i, c) in row.bytes().enumerate() {
                let (px, py) = (round(x) + i as i32 - row.len() as i32 / 2, round(y) + 1 - rows.len() as i32 + j as i32);
                if c == b'.' || px < 0 || px >= canvas.width || py < 0 {
                    continue;
                }
                let at = (py * canvas.width + px) as usize;
                // Trunks and lamps are nearer.
                if (TRUNK..=TRUNK + 1).contains(&back[at]) || back[at] == STEEL && py as f64 > self.sea {
                    continue;
                }
                canvas.pixels[at] = match c {
                    b'H' | b'o' => lut[HULL as usize],
                    b'b' => lut[HULL as usize + 1],
                    b'w' => pack(mix3(rgb(lut[PANE as usize]), [255., 220., 130.], lit)),
                    _ => lut[STEEL as usize],
                };
            }
        }
    }
}

fn rgb(pixel: u32) -> Rgb {
    let c = pixel.to_le_bytes();
    [c[0] as f64, c[1] as f64, c[2] as f64]
}

/// How many are up and at home, from 0 to 1.
fn awake(h: f64) -> f64 {
    0.3 - 0.1 * smooth(0., 2., h) * (1. - smooth(5., 6., h)) + 0.3 * smooth(5.4, 6.6, h) * (1. - smooth(7., 8., h)) + 0.5 * (smooth(17., 19.6, h) - smooth(22., 24., h))
}

impl Scene for Rio {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        // At its height the moon goes slower, and so stays clear of the statue.
        let t = (h + 12.) % 24. - 12.5;
        let moon = (24.5 + t * (0.8 + 0.2 * (t / 4.7).powi(6))) % 24.;
        let sky = if t.abs() < 4.7 { moon } else { h };
        self.stage.canvas.sun_and_moon(&self.stage.back, self.stage.horizon, 0.9, sky, self.stage.night);
        self.clouds.draw(&mut self.stage, 0.9);
        let (k, near, sea, cx) = (self.k, self.near, self.sea, self.cx);
        let Stage { canvas, back, lut, now, night, lamps, .. } = &mut self.stage;
        let (now, night, lamps, w) = (*now, *night, *lamps, canvas.width);
        let wide = w as f64;

        let up = awake(h);
        for window in &self.windows {
            if window.who < up && lamps + window.who > 0.75 {
                canvas.pixels[window.at] = pack(hex(window.light).map(|c| c * mix(0.75, 1., lamps)));
            }
        }
        for (x, y) in &self.lamps {
            canvas.glow(*x as f64, *y as f64, 4, [255., 190., 100.], 0.75 * lamps);
        }
        // Floodlights on the statue.
        let (sx, sy) = (cx + CORCOVADO_TOP.0 * k, sea - (CORCOVADO_TOP.1 + 20.) * k);
        // A halo round nothing: only the sky takes it.
        let (reach, halo) = (round(40. * k.max(0.6)), [150., 170., 200.]);
        canvas.disc(back, Disc { x: round(sx), y: round(sy), r: -1, colour: 0, reach, halo, power: 0.6 * lamps, rings: None, crescent: false });
        for (u, y) in CABLE {
            canvas.glow(cx + u * k, sea - y * k + 1., round(7. * k).max(3), [255., 190., 100.], 0.6 * lamps);
        }

        // One car goes up as the other comes down, and both wait at the stations.
        let turn = (now / 46.).rem_euclid(2.);
        let part = |t: f64| smooth(0.08, 0.92, t);
        let t = if turn < 1. { part(turn) } else { 1. - part(turn - 1.) };
        let rows = if k > 0.7 { CAR } else { SMALL_CAR };
        for t in [t, 1. - t] {
            let (u, y) = on_cable(0.04 + t * 0.92);
            let (x, y) = (round(cx + u * k), round(sea - y * k));
            for (j, row) in rows.iter().enumerate() {
                for (i, c) in row.bytes().enumerate() {
                    if c != b'.' {
                        let on = if j * 2 >= rows.len() { lamps } else { 0. };
                        let colour = if c == b'O' { lut[HULL as usize] } else { pack(mix3(rgb(lut[STEEL as usize]), [255., 214., 120.], on)) };
                        canvas.put((x + i as i32 - row.len() as i32 / 2) as f64, (y + j as i32) as f64, colour);
                    }
                }
            }
            canvas.glow(x as f64, y as f64 + 7. * k, 6, [255., 210., 120.], 0.4 * lamps);
        }

        // The bay has the sky in it, and all that stands along it upside down.
        let tint = [0, 1, 2].map(|i| rgb(lut[SEA as usize + i]));
        let (foam, thin) = (lut[FOAM as usize], lut[FOAM as usize + 1]);
        let last = self.beach.iter().fold(0f64, |a, b| a.max(*b));
        let deep = last - sea;
        for y in sea as i32..=round(last) {
            let far = (y as f64 - sea) / deep;
            let sway = round((y as f64 * 1.1 - now * 1.3).sin() * (0.7 + far * 2.2));
            let sky = rgb(lut[round(SKY as f64 - 6. - far * 26.) as usize]);
            let base = mix3(sky, mix3(tint[0], tint[1], far), 0.46 + far * 0.26);
            let mut ripple = 0.;
            for x in 0..w {
                let at = (y * w + x) as usize;
                let edge = self.shore[x as usize];
                if back[at] != SEA || y < edge {
                    continue;
                }
                let d = y - edge;
                let over = (edge - 1 - d).max(0) * w + (x + sway).clamp(0, w - 1);
                if x & 1 == 0 || ripple == 0. {
                    ripple = noise(x as f64 / (5. + far * 16.), y as f64 * 1.2 + now * 0.64);
                }
                let mirror = 0.36 * (1. - far * 0.8) * (ripple < 0.72) as i32 as f64;
                let c = mix3(base, rgb(canvas.pixels[over as usize]), mirror);
                let bright = if ripple > 0.8 { 1.16 } else if ripple < 0.2 { 0.93 } else { 1. };
                // Pale green over the sand.
                let off = self.beach[x as usize] - y as f64;
                let shallow = if off < 26. { (smooth(26., 0., off) * 3.3 + dither(x, y)).floor() / 6. } else { 0. };
                canvas.pixels[at] = pack(mix3(c.map(|c| c * bright), tint[2], shallow));
            }
        }
        // Each lamp draws a line of light on the water.
        if lamps > 0.02 {
            for (i, (x, y)) in self.lamps.iter().enumerate() {
                for j in 2..round(deep * 0.5) {
                    let row = y + j;
                    let there = noise(row as f64 * 0.8 - now * 0.9, i as f64 * 3.7);
                    let v = lamps * (1. - j as f64 / (deep * 0.5)) * there * 0.8;
                    let off = round((row as f64 * 0.9 - now * 1.4 + i as f64).sin() * (j as f64 / 14.).min(1.6));
                    let half = (there > 0.6) as i32;
                    for px in x + off - half..=x + off + half {
                        let at = (row * w + px.clamp(0, w - 1)) as usize;
                        if back[at] == SEA {
                            canvas.add(at, [255. * v, 180. * v, 90. * v]);
                        }
                    }
                }
            }
        }

        // Boats: some at anchor under Urca, a sail, and the ferry to Niteroi.
        for i in 0..6 {
            let n = i as f64;
            let (x, y) = (cx + (6. + n * 17. + hash(n, 90.) * 9.) * k, sea + (7. + hash(n, 91.) * 9.) * k);
            self.boat(YACHT, x, y + ((now * 0.9 + n * 2.).sin() * 0.7).round(), lamps);
        }
        let way = |speed: f64, start: f64| (wide * start + now * speed).rem_euclid(wide + 60.) - 30.;
        let bob = ((now * 0.8).sin() * 0.7).round();
        self.boat(FERRY, wide - way(2.6, 0.75), sea + deep * 0.28, lamps);
        self.boat(if near > 0.7 { SAIL } else { YACHT }, way(1.7, 0.3), sea + deep * 0.52 + bob, lamps);

        // Waves come in one after another and run out on the sand.
        let Stage { canvas, back, lut, .. } = &mut self.stage;
        const EVERY: f64 = 5.;
        for x in 0..w {
            let px = x as f64;
            let edge = self.beach[x as usize];
            let mut paint = |y: f64, c: u32| {
                let at = round(y).max(0) as usize * w as usize + x as usize;
                if back[at] == SEA || (SAND..SAND + 4).contains(&back[at]) {
                    canvas.pixels[at] = c;
                }
            };
            for n in 0..4 {
                let count = (now / EVERY).floor() - n as f64;
                let late = noise(px / 60., 0.) * 0.35;
                let t = (now / EVERY - count - late) / 3.4;
                if !(0. ..1.).contains(&t) {
                    continue;
                }
                let y = edge - deep * 0.46 * (1. - t).powf(1.25) + (noise(px / 17., count * 3.) - 0.5) * 3.;
                let whole = noise(px / 26., count * 5. + 2.);
                if whole > 1.05 - t * 1.25 {
                    let thick = round((t * 3.6 * near.max(0.7)).min((whole - 1.05 + t * 1.25) * 14.));
                    paint(y - 1., lut[SEA as usize + 2]);
                    for j in 0..=thick {
                        paint(y + j as f64, if j > 0 && hash(px, j as f64 + count) < 0.3 { thin } else { foam });
                    }
                } else if t > 0.3 {
                    paint(y, lut[SEA as usize + 2]);
                }
            }
            // The last of a wave, and the wet sand it leaves.
            let beat = now / EVERY + 0.5 - noise(px / 60., 0.) * 0.35;
            let run = (beat * TAU).sin() * 0.5 + 0.5;
            let out = edge + (run * 5. + noise(px / 13., 5.) * 2.5) * near.max(0.7);
            let reach = edge + (6.4 + noise(px / 13., 5.) * 2.5) * near.max(0.7);
            for y in round(edge)..=round(reach) {
                paint(y as f64, if y < round(out) { mix_px(thin, lut[SEA as usize + 2], 0.5) } else if y == round(out) { foam } else { lut[SAND as usize + 3] });
            }
        }

        if night < 0.1 {
            // Frigatebirds hang in the wind over the bay and hardly beat a wing.
            for i in 0..4 {
                let n = i as f64;
                let a = now * (0.1 + n * 0.017) + n * 2.1;
                let (x, y) = (cx + (-60. + n * 34. + a.cos() * 46.) * k, sea - (134. + (n * 1.9).sin() * 16. + a.sin() * 9.) * k);
                let rows = FRIGATE[((now * 0.4 + n * 1.7).sin() > 0.75) as usize];
                let step = if i < 2 && k > 0.7 { 1 } else { 2 };
                for (j, row) in rows.iter().enumerate().step_by(step) {
                    for (i, c) in row.bytes().enumerate().step_by(step) {
                        if c == b'#' {
                            canvas.put_in_sky(back, x.floor() + (i / step) as f64, y.floor() + (j / step) as f64, lut[BIRD as usize]);
                        }
                    }
                }
            }
        }
        for (x, y) in &self.posts {
            for side in [-1., 1.] {
                canvas.put(*x as f64 + side * 4. * near, *y as f64, lut[LAMP as usize]);
                canvas.glow(*x as f64 + side * 4. * near, *y as f64, round(13. * near).max(6), [255., 170., 80.], 0.5 * lamps);
            }
        }

        // Palms: leaves that bow under their weight and stir.
        let colours = [lut[LEAF as usize], lut[LEAF as usize + 1], lut[LEAF as usize + 2]];
        for palm in &self.palms {
            let gust = noise(now * 0.35 + palm.seed * 5., 1.) - 0.5;
            for leaf in 0..11 {
                let n = leaf as f64;
                // Those at the back first, dark.
                let turn = [0.02, 0.98, 0.3, 0.72, 0.5, 0.14, 0.87, 0.4, 0.62, -0.13, 1.12][leaf] * PI;
                let turn = turn + (hash(palm.seed, n) - 0.5) * 0.24 + gust * 0.12 + (now * 1.1 + n * 1.9 + palm.seed).sin() * 0.03;
                let long = palm.reach * (0.8 + hash(n, palm.seed + 20.) * 0.25);
                let (dx, dy) = (turn.cos(), turn.sin());
                let count = round(long * 1.25);
                for s in 0..=count {
                    let t = s as f64 / count as f64;
                    let x = palm.x + dx * long * t;
                    let y = palm.top - dy * long * t * 0.75 + long * 0.62 * t * t;
                    let hang = (t * 5.).min(1.) * (1. - t.powi(3)) * long * 0.25;
                    for j in 0..=round(hang) {
                        if j > 1 && s % 3 == 0 {
                            continue;
                        }
                        let c = if j == 0 { (leaf < 5) as usize } else if j as f64 > hang * 0.55 || leaf < 5 { 2 } else { 1 };
                        canvas.put(x + dx * j as f64 * 0.5, y + j as f64, colours[c]);
                    }
                }
            }
            for (i, j) in [(-2., 2.), (0., 3.), (2., 2.), (-1., 4.)] {
                canvas.put(palm.x + i, palm.top + j, lut[TRUNK as usize + 1]);
            }
        }
    }
}


fn mix_px(a: u32, b: u32, k: f64) -> u32 {
    pack(mix3(rgb(a), rgb(b), k))
}
