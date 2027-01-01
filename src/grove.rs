//! The Master Sword in Korok Forest. After The Legend of Zelda: Breath of
//! the Wild; drawn from scratch.

use crate::art::*;
use crate::stage::*;
use std::f64::consts::PI;

// No sky is seen from in here.
const NIGHT: Key = Key {
    hour: 0., sky: [0; 5], far: 0x1e586e, near: 0x04101a,
    cloud: [0; 2], light: [0.2, 0.36, 0.5],
};
const NOON: Key = Key {
    hour: 9.5, sky: [0; 5], far: 0x7ce8c0, near: 0x08382c,
    cloud: [0; 2], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key { hour: 7., sky: [0; 5], far: 0xc4d898, near: 0x103430, light: [1., 0.86, 0.72], ..NIGHT },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key { hour: 18.2, sky: [0; 5], far: 0xe8b464, near: 0x20301e, light: [1.06, 0.8, 0.52], ..NIGHT },
    Key { hour: 19.8, sky: [0; 5], far: 0x685c88, near: 0x101c2a, light: [0.56, 0.5, 0.64], ..NIGHT },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];

const PAINTS: [Paint; 67] = [
    // The mist between the trees, from the clearing into the dark.
    Paint::Depth(1.), Paint::Depth(0.88), Paint::Depth(0.76), Paint::Depth(0.64), Paint::Depth(0.52), Paint::Depth(0.4),
    Paint::Depth(0.28), Paint::Depth(0.17), Paint::Depth(0.07), Paint::Depth(-0.2),
    // Bark.
    Paint::Lit(0x8c8c58, 0.08), Paint::Lit(0x5e6c48, 0.06), Paint::Lit(0x3c5040, 0.05), Paint::Lit(0x263a34, 0.04), Paint::Lit(0x142626, 0.02),
    // Leaves.
    Paint::Lit(0xa8dc54, 0.02), Paint::Lit(0x5cac44, 0.03), Paint::Lit(0x2c7840, 0.03), Paint::Lit(0x145038, 0.02), Paint::Lit(0x0c342c, 0.),
    // Stone.
    Paint::Lit(0xf4ecc0, 0.), Paint::Lit(0xcfc08c, 0.), Paint::Lit(0x9c9068, 0.), Paint::Lit(0x66644e, 0.), Paint::Lit(0x383f38, 0.),
    // Moss.
    Paint::Lit(0xdcf854, 0.), Paint::Lit(0x9cd43c, 0.), Paint::Lit(0x5c9c34, 0.), Paint::Lit(0x2c6834, 0.),
    // The sword: its hilt, the ribbon round it and its gold, each in light, plain and in shade.
    Paint::Lamp(0xa8b4ff, 0x90a0f8), Paint::Lamp(0x6870b4, 0x5864b4), Paint::Lamp(0x222c60, 0x1c2660),
    Paint::Lamp(0x94d060, 0x74bc5c), Paint::Lamp(0x5c9044, 0x447840), Paint::Lamp(0x1c4424, 0x18381f),
    Paint::Lamp(0xfff0a8, 0xf4e098), Paint::Lamp(0xffb828, 0xe8a42c), Paint::Lamp(0x94600c, 0x78500e),
    // Its blade: the edge in light, the flat, what is cut in it, and the edge in shade.
    Paint::Lamp(0xfcffff, 0xe8fcff), Paint::Lamp(0xa0dcec, 0x90dcf8), Paint::Lamp(0x5ca4bc, 0x4898c8), Paint::Lamp(0x4c7498, 0x3c74ac),
    // Silent Princess: white, blue and deep blue.
    Paint::Lamp(0xffffff, 0xd4f4ff), Paint::Lamp(0x58b8f4, 0x54c0ff), Paint::Lamp(0x2878d8, 0x2c88f0),
    // The blossom of the Deku Tree, far up in the mist.
    Paint::Lit(0xffc4c4, 0.22), Paint::Lit(0xf09ca4, 0.3), Paint::Lit(0xc07888, 0.36),
    // Koroks: their wood and its spots, and masks of three leaves, each with its veins; and ink.
    Paint::Lit(0xdcd8b0, 0.), Paint::Lit(0x8c9868, 0.), Paint::Lit(0xc86428, 0.), Paint::Lit(0x7c3414, 0.),
    Paint::Lit(0xf4dc3c, 0.), Paint::Lit(0xb89820, 0.), Paint::Lit(0x4cb840, 0.), Paint::Lit(0x1c7034, 0.), Paint::Lit(0x1c2018, 0.),
    // Mushrooms.
    Paint::Lit(0xd87848, 0.), Paint::Lit(0xf4e4c0, 0.),
    // What shines by itself, whatever the hour: a fairy and its wings, and a Blupee.
    Paint::Lamp(0xfffff4, 0xfffff4), Paint::Lamp(0x4cd888, 0x4cd888), Paint::Lamp(0x2c9c80, 0x2c9c80),
    Paint::Lamp(0xb4f0ff, 0xa0ecff), Paint::Lamp(0x60b8e8, 0x54b4f0), Paint::Lamp(0xffd860, 0xffd860), Paint::Lamp(0xf07038, 0xf07038), Paint::Lamp(0xe8fcff, 0xe8fcff),
];
const MIST: u8 = PAINT;
const BARK: u8 = PAINT + 10;
const LEAF: u8 = PAINT + 15;
const STONE: u8 = PAINT + 20;
const MOSS: u8 = PAINT + 25;
const HILT: u8 = PAINT + 29;
const RIBBON: u8 = PAINT + 32;
const GOLD: u8 = PAINT + 35;
const STEEL: u8 = PAINT + 38;
const PETAL: u8 = PAINT + 42;
const BLOSSOM: u8 = PAINT + 45;
const KOROK: u8 = PAINT + 48;
const SHROOM: u8 = PAINT + 57;
const FAIRY: u8 = PAINT + 59;
const BLUPEE: u8 = PAINT + 62;

// The sword is measured from its model in the game: 1000 wide, its middle at 500, from 45 down to its
// point at 3899. What comes later covers what came before.

/// The left wing of the guard, with its colour there and in the right one.
const WING: [(u8, u8, Shape); 10] = [
    (HILT + 1, HILT + 2, &[(333., 900.), (400., 933.), (466., 945.), (425., 1015.), (400., 1040.), (345., 1013.), (301., 965.), (318., 940.)]),
    (HILT, HILT + 1, &[(312., 940.), (380., 973.), (434., 994.), (424., 1015.), (375., 996.), (312., 958.)]),
    (HILT + 2, HILT + 1, &[(243., 773.), (295., 825.), (350., 865.), (400., 892.), (430., 918.), (468., 937.), (466., 945.), (400., 933.), (333., 900.), (302., 875.), (275., 840.)]),
    (HILT, HILT + 2, &[(243., 773.), (275., 840.), (275., 843.), (242., 840.)]),
    // Three feathers, and the dark between them.
    (HILT + 1, HILT + 2, &[(242., 840.), (275., 843.), (203., 900.), (148., 975.), (90., 1085.), (46., 1095.), (112., 975.), (180., 893.)]),
    (HILT + 2, HILT + 1, &[(275., 843.), (275., 872.), (232., 908.), (185., 975.), (133., 1072.), (90., 1085.), (148., 975.), (203., 900.)]),
    (HILT, HILT + 2, &[(275., 872.), (303., 875.), (250., 920.), (212., 975.), (167., 1064.), (133., 1072.), (185., 975.), (232., 908.)]),
    (HILT + 2, HILT + 1, &[(303., 875.), (305., 902.), (280., 925.), (248., 970.), (207., 1052.), (167., 1064.), (212., 975.), (250., 920.)]),
    (HILT + 1, HILT + 2, &[(305., 902.), (333., 900.), (300., 932.), (270., 970.), (232., 1047.), (207., 1052.), (248., 970.), (280., 925.)]),
    (HILT + 2, HILT + 1, &[(333., 900.), (333., 922.), (300., 965.), (263., 1038.), (232., 1047.), (270., 970.), (300., 932.)]),
];
/// The rest, with its colour left and right of a line down it.
const BODY: [(u8, u8, f64, Shape); 24] = [
    // The blade, wide where the crest is cut in it.
    (STEEL, STEEL + 3, 500., &[(411., 1158.), (589., 1158.), (589., 1330.), (612., 1363.), (649., 1402.), (649., 1472.), (632., 1503.), (624., 1530.), (614., 3500.), (580., 3700.), (500., 3899.), (420., 3700.), (386., 3500.), (377., 1530.), (370., 1503.), (351., 1472.), (351., 1402.), (390., 1363.), (411., 1330.)]),
    (STEEL + 1, STEEL + 1, 500., &[(449., 1125.), (462., 1112.), (488., 1096.), (514., 1096.), (543., 1112.), (556., 1135.), (556., 1333.), (578., 1363.), (625., 1400.), (648., 1411.), (648., 1463.), (628., 1474.), (605., 1492.), (578., 1535.), (568., 3480.), (500., 3640.), (436., 3480.), (429., 1540.), (400., 1490.), (351., 1465.), (351., 1410.), (395., 1385.), (430., 1355.), (447., 1333.)]),
    (STEEL + 2, STEEL + 2, 500., &[(430., 1406.), (497., 1406.), (464., 1461.)]),
    (STEEL + 2, STEEL + 2, 500., &[(503., 1406.), (572., 1406.), (537., 1461.)]),
    (STEEL + 2, STEEL + 2, 500., &[(468., 1464.), (535., 1464.), (502., 1517.)]),
    (STEEL + 2, STEEL + 2, 500., &[(482., 1357.), (497., 1357.), (497., 1396.), (482., 1396.)]),
    (STEEL + 2, STEEL + 2, 500., &[(504., 1357.), (519., 1357.), (519., 1396.), (504., 1396.)]),
    (GOLD, GOLD + 1, 500., &[(394., 1159.), (443., 1159.), (443., 1200.), (394., 1200.)]),
    (GOLD, GOLD + 1, 500., &[(557., 1159.), (606., 1159.), (606., 1200.), (557., 1200.)]),
    // What holds it.
    (HILT, HILT, 500., &[(402., 1040.), (428., 1015.), (440., 1060.), (446., 1130.), (443., 1158.), (411., 1158.), (408., 1090.)]),
    (HILT + 2, HILT + 2, 500., &[(572., 1010.), (598., 1040.), (592., 1090.), (590., 1158.), (557., 1158.), (556., 1100.), (560., 1060.)]),
    (HILT + 1, HILT + 1, 500., &[(500., 896.), (440., 990.), (428., 1015.), (440., 1060.), (446., 1130.), (462., 1112.), (488., 1096.), (514., 1096.), (543., 1112.), (556., 1135.), (556., 1080.), (572., 1010.), (550., 965.)]),
    // The round of the guard.
    (HILT + 1, HILT + 2, 515., &[(361., 852.), (639., 852.), (600., 892.), (570., 918.), (532., 937.), (500., 896.), (468., 937.), (430., 918.), (400., 892.)]),
    (HILT + 1, HILT + 2, 465., &[(424., 787.), (576., 787.), (639., 815.), (361., 815.)]),
    (HILT, HILT + 1, 490., &[(361., 815.), (543., 815.), (543., 852.), (361., 852.)]),
    (HILT + 2, HILT + 2, 500., &[(543., 815.), (639., 815.), (639., 852.), (543., 852.)]),
    (HILT, HILT + 2, 523., &[(424., 765.), (576., 765.), (576., 787.), (424., 787.)]),
    // Its stone.
    (GOLD + 1, GOLD + 2, 500., &[(500., 897.), (551., 983.), (513., 1045.), (513., 1092.), (500., 1107.), (487., 1092.), (487., 1045.), (450., 983.)]),
    (GOLD, GOLD + 1, 500., &[(500., 930.), (534., 983.), (500., 1030.), (468., 983.)]),
    // The pommel.
    (HILT + 1, HILT + 2, 516., &[(429., 148.), (571., 148.), (607., 184.), (572., 228.), (427., 228.), (390., 184.)]),
    (HILT, HILT + 2, 500., &[(470., 47.), (528., 47.), (571., 148.), (500., 143.), (429., 148.)]),
    (HILT, HILT + 2, 521., &[(427., 224.), (572., 224.), (572., 248.), (427., 248.)]),
    (HILT, HILT + 1, 492., &[(447., 248.), (516., 248.), (516., 765.), (447., 765.)]),
    (HILT + 2, HILT + 2, 500., &[(516., 248.), (553., 248.), (553., 765.), (516., 765.)]),
];
/// Where the sword goes into the stone.
const SUNK: f64 = 2500.;

/// The colour number at a point of the sword; 0 is none.
fn sword(x: f64, y: f64) -> u8 {
    if (248. ..765.).contains(&y) && (440. ..558.).contains(&x) {
        // A ribbon goes round the grip both ways. A little wider where it crosses, or few pixels lose it.
        let near = |slope: f64| ((y - 380. - (x - 500.) * slope + 63.).rem_euclid(125.5) - 63.).abs() < 28. - (x - 500.).abs() * 0.24;
        if near(1.12) || near(-1.12) {
            return RIBBON + if x < 497. { 0 } else if x < 516. { 1 } else { 2 };
        }
    }
    if let Some((left, right, at, _)) = BODY.iter().rev().find(|part| inside(part.3, x, y)) {
        return if x < *at { *left } else { *right };
    }
    let part = |x: f64| WING.iter().rev().find(|part| inside(part.2, x, y));
    if x < 500. { part(x).map_or(0, |p| p.0) } else { part(1000. - x).map_or(0, |p| p.1) }
}

// ------------------------------------------------------------------ Who lives here

type Sprite = &'static [&'static str];
/// What a letter of the sprites is painted with; 0 is nothing.
const fn paint(letter: u8) -> u8 {
    match letter {
        b'b' => KOROK,
        b'g' => KOROK + 1,
        b'o' => KOROK + 2,
        b'O' => KOROK + 3,
        b'y' => KOROK + 4,
        b'Y' => KOROK + 5,
        b'l' => KOROK + 6,
        b'L' => KOROK + 7,
        b'k' => KOROK + 8,
        b'w' => PETAL,
        b'B' => PETAL + 1,
        b'D' => PETAL + 2,
        b'*' => GOLD + 1,
        b's' => MOSS + 2,
        b'm' => SHROOM,
        b'n' => SHROOM + 1,
        b'W' => FAIRY,
        b'f' => FAIRY + 1,
        b'F' => FAIRY + 2,
        b'c' => BLUPEE,
        b'C' => BLUPEE + 1,
        b'a' => BLUPEE + 2,
        b'e' => BLUPEE + 3,
        b'v' => BLUPEE + 4,
        _ => 0,
    }
}

const KOROK_BODY: Sprite = &[
    ".....bbbgbbggb.....", "....bbggbbbbggb....", "...b.bbbbggbbb.b...", "..b..bggbbbbgb..b..", ".....bggbbggbb.....",
    ".....bbbbbggbb.....", ".....bbggbbbbb.....", ".....bb.....bb.....", ".....gg.....gg.....",
];
/// Their heads, behind three leaves.
const KOROK_HEADS: [Sprite; 3] = [
    &[
        "...b...........b...", "...bb.........bb...", "....bb.ooooo.bb....", "....booooOoooob....", "...ooooooOoooooo...", "..oookkooOookkooo..",
        ".OOOOyyOOOOOyyOOOO.", "..ooooyooOooyoooo..", "...ooooookkkooo....", "....oooooOooooo....", ".....booooooob.....",
    ],
    &[
        "...b...........b...", "...bb.........bb...", "....bllll.llllb....", "...lllllLLLlllll...", "...lllLllLllLlll...", "...llkkllLllkkll...",
        "...lLllllLllllLl...", "....lLlllLlllLl....", ".....llkkkkkll.....", "......lllLlll......", ".....bbblLlbbb.....",
    ],
    &[
        "...b...........b...", "...bb.........bb...", "....bb...y...bb....", "....bbb.yyy.bbb....", "......yyyYyyy......", ".....ykkyYykky.....",
        "...yyyYyyYyyYyyy...", "..yyyYyyyYyyyYyyy..", ".yyyYyykkkkkyyYyyy.", "..yYyy.yyYyy.yyYy..", ".....bbbbbbbbb.....",
    ],
];
const PRINCESS: Sprite = &[
    ".....w.....", "....www....", "ww..wBw..ww", "wwwBBDBBwww", ".wwBD*DBww.", "...wB*Bw...", "..wwB.Bww..", ".www.s.www.", ".ww..s..ww.",
    ".....s.....", "...sss.....", "..s..sss...", ".....s..s..", "...sss.....", "..ss.sss...",
];
const MUSHROOM: Sprite = &["..mmm..", ".mmnmm.", "mmmmmmm", "...n...", "...n..."];
const FAIRY_BODY: Sprite = &[".WW.", "WWWW", "WWWW", ".WW."];
const LEFT_WING: [Sprite; 2] = [
    &["Ff....", "FFf...", ".Fff..", "..ff..", "...f..", ".fff..", "fFF...", ".F...."],
    &["......", "......", "ff....", "FFf...", ".Fff..", "..ff..", "fFf...", ".f...."],
];
const RIGHT_WING: [Sprite; 2] = [
    &["....fF", "...fFF", "..ffF.", "..ff..", "..f...", "..fff.", "...FFf", "....F."],
    &["......", "......", "....ff", "...fFF", "..ffF.", "..ff..", "...fFf", "....f."],
];
const BLUPEE_SITS: Sprite = &[
    "..a.......a..", "..av.....va..", "..va.....av..", "..av.....va..", "...va...av...", "...v.....v...", "...ccccccc...", "..cccccccC...",
    "..ceccceCC...", "..ccccccCC...", "...cccccCC...", "...ccccccCC..", "...cccccccCC.", "...ccccccccCC", "...cc.cccccCC", "...cc..cc.CCC",
];

/// Draws a sprite with its foot at a place, `size` times as big, and nothing of it below `ground`.
fn draw(canvas: &mut Canvas, lut: &[u32], sprite: Sprite, x: f64, foot: f64, size: f64, ground: f64) {
    let (wide, high) = (sprite[0].len() as f64 * size, sprite.len() as f64 * size);
    for j in 0..round(high) {
        let row = sprite[((j as f64 + 0.5) / size) as usize % sprite.len()].as_bytes();
        let y = foot - high + j as f64;
        for i in 0..round(wide) {
            let cell = paint(row.get(((i as f64 + 0.5) / size) as usize).copied().unwrap_or(b'.'));
            if cell != 0 && y < ground {
                canvas.put(x - wide / 2. + i as f64, y, lut[cell as usize]);
            }
        }
    }
}

struct Blade {
    x: f64,
    foot: f64,
    tall: f64,
    /// Which way it bends, and how far.
    bend: f64,
    cell: u8,
    kind: Growth,
}
#[derive(Clone, Copy, PartialEq)]
enum Growth {
    Grass,
    /// Long and broad, falls over at its end.
    Reed,
    Fern,
}

struct Korok {
    x: f64,
    foot: f64,
    leaf: usize,
    /// Seconds from one time it comes out to the next, and when in them.
    every: f64,
    at: f64,
}

pub struct Grove {
    stage: Stage,
    /// Pixels in the rays: which, how bright, and in which ray.
    rays: Vec<(usize, f64, usize)>,
    /// The mist over the ground, as a picture that goes round.
    fog: Vec<f64>,
    blades: Vec<Blade>,
    sword: Vec<(i32, i32, u8)>,
    /// Where it stands, and how tall it is.
    foot: (i32, i32),
    tall: f64,
    flowers: Vec<(f64, f64, f64)>,
    koroks: Vec<Korok>,
    floor: f64,
    unit: f64,
}

/// A step of `of` shades, 0 the first and lightest.
fn shade(v: f64, of: u8, x: i32, y: i32) -> u8 {
    (v * of as f64 + dither(x, y) - 0.5).floor().clamp(0., of as f64 - 1.) as u8
}

/// A bough from one point to another by way of a third, thinner towards its end.
fn bough(stage: &mut Stage, way: [(f64, f64); 3], wide: (f64, f64), bark: impl Fn(f64, f64, i32, i32) -> u8) {
    let long = (way[0].0 - way[2].0).hypot(way[0].1 - way[2].1).max(1.) * 1.5;
    for n in 0..=long as i32 {
        let k = n as f64 / long;
        let at = |p: fn((f64, f64)) -> f64| mix(mix(p(way[0]), p(way[1]), k), mix(p(way[1]), p(way[2]), k), k);
        let (x, y) = (at(|p| p.0), at(|p| p.1));
        let r = mix(wide.0, wide.1, k.powf(0.7)) * (0.84 + noise(long * k / 7., wide.0) * 0.32);
        for j in -round(r)..=round(r) {
            for i in -round(r)..=round(r) {
                if (i as f64).hypot(j as f64) <= r {
                    let (px, py) = (round(x) + i, round(y) + j);
                    stage.set(px, py, bark(i as f64 / r.max(1.), j as f64 / r.max(1.), px, py));
                }
            }
        }
    }
}

struct Tree {
    x: f64,
    foot: f64,
    r: f64,
    /// How far its top is from over its foot.
    lean: f64,
    seed: f64,
    /// Where the light comes from: -1 left, 1 right.
    light: f64,
}

/// A trunk that widens into the ground, its bark running down into the roots. `bark` gets how dark a
/// place is, from 0 to 1, and how near the light.
fn trunk(stage: &mut Stage, tree: &Tree, bark: impl Fn(f64, f64, i32, i32) -> u8) {
    let Tree { x, foot, r, lean, seed, light } = *tree;
    let folds = |u: f64| 0.5 + 0.5 * (u * 7.4 + seed * 2.3 + (u * 3. + seed).sin()).cos();
    for y in 0..round(foot + r * 0.8) {
        let up = (foot - y as f64).max(0.);
        let bend = (up / foot).powf(1.6) * lean + (up / r * 0.33 + seed).sin() * r * 0.16;
        let half = r * (0.86 + noise(up / r / 1.4, seed * 3.) * 0.24 + 0.9 * (-up / (r * 0.75)).exp() + 0.5 * (-up / (r * 0.24)).exp());
        for px in round(x + bend - half)..=round(x + bend + half) {
            let u = (px as f64 - x - bend) / half;
            // Below its foot only the roots go on, each to an end of its own.
            let below = y as f64 - foot;
            if below > r * 0.75 * folds(u).powf(0.8) * (1. - u * u * 0.75) {
                continue;
            }
            let near = (-up / (r * 1.5)).exp();
            let line = noise(u * 8. + seed * 11., y as f64 / (r * 0.9)) * 0.6 + noise(u * 19. + seed, y as f64 / (r * 0.45)) * 0.4 - 0.5;
            let v = 0.52 - u * light * 0.36 + u.abs().powi(4) * 0.12 + line * 0.75 + (0.5 - folds(u)) * near * 0.7;
            stage.set(px, y, bark(v, u * light, px, y));
        }
    }
}

/// A heap of leaves, light on the side of the clearing.
fn leaves(stage: &mut Stage, x: f64, y: f64, size: (f64, f64), light: f64, seed: f64, cell: impl Fn(f64, i32, i32) -> u8) {
    for j in -round(size.1)..=round(size.1) {
        for i in -round(size.0)..=round(size.0) {
            let (px, py) = (i as f64 / size.0, j as f64 / size.1);
            let clump = noise(i as f64 / 4. + seed * 7., j as f64 / 3.) * 0.7 + noise(i as f64 / 1.7, j as f64 / 1.4 + seed) * 0.3;
            if px * px + py * py > 0.5 + clump * 0.62 {
                continue;
            }
            let v = 0.56 + py * 0.3 - px * light * 0.24 + (0.5 - clump) * 0.8;
            let (px, py) = (round(x) + i, round(y) + j);
            stage.set(px, py, cell(v, px, py));
        }
    }
}

/// A block of stone: its top, as deep as is seen of it, and its front.
fn block(stage: &mut Stage, (from, to): (f64, f64), top: f64, deep: f64, high: f64, seed: f64) {
    for x in round(from)..=round(to) {
        let t = ((x as f64 - from) / (to - from) * 2. - 1.).clamp(-1., 1.);
        // Corners that time took.
        let worn = t.abs().powi(8) * (deep + high) * 0.28;
        let rough = (noise(x as f64 / 6., seed) - 0.5) * 2.4;
        let start = round(top + rough + worn);
        let lip = round(top + deep + (noise(x as f64 / 8., seed + 5.) - 0.5) * deep * 0.7);
        let end = round(top + deep + high - worn * 0.5);
        for y in start..=end {
            let grain = noise(x as f64 / 6., y as f64 / 1.7 + seed) - 0.5;
            let flat = y < lip;
            let crack = noise(x as f64 / 13. + seed, y as f64 / 2.2 + seed * 3.) > 0.86;
            let v = if flat { 0.12 + t.abs() * 0.12 + grain * 0.42 } else { 0.5 + (y - lip) as f64 / high * 0.42 + grain * 0.44 } + if crack { 0.22 } else { 0. };
            let mossy = fractal(x as f64 / 9. + seed * 5., y as f64 / 5.) + t.abs() * 0.12 > if flat { 0.66 } else { 0.62 };
            let cell = if mossy { MOSS + 1 + shade(v + 0.05, 3, x, y) } else { STONE + shade(v, 5, x, y) };
            stage.set(x, y, if y == end { STONE + 4 } else { cell });
        }
    }
}

impl Grove {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        // What is in the middle keeps its shape on a narrow or a very wide screen.
        let unit = wide.min(floor * 1.72);
        let mid = |x: f64| wide * 0.5 + x * unit;
        let mut stage = Stage::new(w, h, 1, &KEYS, &PAINTS);

        // The sword is in the middle of the screen, and all else is laid out about it.
        let tall = floor * 0.4;
        let foot = (round(mid(0.)), round(h as f64 * 0.5 + tall * 0.5));
        let stand = foot.1 as f64;
        let back = stand - floor * 0.075;

        // Mist, brightest behind the sword, in the clumps that leaves make.
        for y in 0..h {
            for x in 0..w {
                let (px, py) = (x as f64, y as f64);
                let away = ((px - mid(0.03)) / unit * 1.45).hypot((py - floor * 0.46) / floor * 1.05);
                let clump = fractal(px / 26., py / 19.) * 0.6 + fractal(px / 8. + 50., py / 6.) * 0.4;
                stage.set(x, y, MIST + shade(0.02 + away * 0.84 + (0.5 - clump) * 0.6, 9, x, y));
            }
        }
        // Trees far in, each row nearer and darker than the one behind.
        let misty = |depth: u8| move |v: f64, _: f64, x: i32, y: i32| MIST + depth + shade(v, 3, x, y);
        for (i, (x, r, lean, depth)) in [
            (-0.05, 0.011, -0.03, 1), (0.085, 0.013, 0.04, 1), (-0.17, 0.017, 0.05, 1), (0.19, 0.015, -0.05, 1), (0.39, 0.014, 0.04, 1), (-0.41, 0.015, -0.05, 1),
            (-0.105, 0.021, -0.07, 2), (0.135, 0.026, 0.09, 2), (-0.225, 0.03, -0.05, 2), (0.26, 0.023, -0.04, 2), (0.35, 0.028, 0.06, 3), (-0.35, 0.026, 0.05, 3), (0.5, 0.03, -0.05, 3), (-0.52, 0.03, 0.05, 3),
        ].into_iter().enumerate() {
            let n = i as f64;
            let tree = Tree { x: mid(x), foot: back - floor * 0.03 + depth as f64 * floor * 0.008, r: r * floor, lean: lean * floor, seed: n + 2., light: -f64::signum(x) };
            // A fork or two, high up.
            for (m, side) in [(0., -1.), (1., 1.)] {
                let y = floor * (0.12 + hash(n, 50. + m) * 0.24);
                let from = tree.x + tree.lean * (1. - y / tree.foot).powf(1.6);
                let to = side * floor * (0.07 + hash(n, 52. + m) * 0.1);
                bough(&mut stage, [(from, y), (from + to * 0.5, y - floor * 0.02), (from + to, y - floor * (0.08 + hash(n, 54.) * 0.08))], (tree.r * 0.5, 0.6), |i, j, x, y| misty(depth)(0.5 + (i + j) * 0.15, 0., x, y));
            }
            trunk(&mut stage, &tree, misty(depth));
        }
        // Leaves of theirs, in the mist.
        for i in 0..40 {
            let n = i as f64;
            let x = hash(n, 56.) - 0.5;
            let y = floor * (hash(n, 57.) * (0.06 + x.abs() * 0.5) + 0.01);
            let r = floor * (0.02 + hash(n, 58.) * 0.03);
            leaves(&mut stage, mid(x), y, (r * 1.9, r), 0., n + 200., |v, x, y| MIST + 1 + (i % 3) as u8 + shade(v, 3, x, y));
        }

        // The Great Deku Tree is above all this: only its blossom is seen, in the gap of the leaves.
        for i in 0..30 {
            let n = i as f64;
            let x = (hash(n, 5.) - 0.5) * 0.9;
            let y = floor * (0.05 * hash(n, 6.) - 0.03 + (x.abs() - 0.06).max(0.) * 0.2);
            let r = floor * (0.018 + hash(n, 7.) * 0.026);
            leaves(&mut stage, mid(x), y, (r * 1.7, r), 0.3, n + 90., |v, x, y| BLOSSOM + shade(v, 3, x, y));
        }

        // Trees nearer, in half the mist, and the green at the far side of the clearing.
        for (i, (x, r, lean, down)) in [(-0.295, 0.036, -0.05, 0.), (0.29, 0.04, 0.06, 0.012), (0.475, 0.034, 0.02, 0.02), (-0.49, 0.036, -0.03, 0.02)].into_iter().enumerate() {
            let tree = Tree { x: mid(x), foot: back + floor * down, r: r * floor, lean: lean * floor, seed: i as f64 * 1.7 + 11., light: -f64::signum(x) };
            trunk(&mut stage, &tree, misty(5));
            let top = floor * (0.16 + i as f64 * 0.03);
            bough(&mut stage, [(tree.x + tree.lean * 0.4, top + floor * 0.1), (tree.x + tree.lean, top), (tree.x + tree.lean + x.signum() * -0.12 * floor, top - floor * 0.12)], (tree.r * 0.5, tree.r * 0.16), |i, j, x, y| misty(5)(0.5 + (i + j) * 0.2, 0., x, y));
        }
        // On a very wide screen the forest goes on to both ends.
        for i in 0..round((wide / unit - 1.) / 0.1).max(0) * 2 {
            let n = i as f64;
            let side = if i % 2 == 0 { -1. } else { 1. };
            let x = side * (0.56 + (i / 2) as f64 * 0.05 + hash(n, 81.) * 0.03);
            let tree = Tree {
                x: mid(x), foot: back + floor * hash(n, 82.) * 0.05, r: floor * (0.022 + hash(n, 83.) * 0.03), lean: floor * (hash(n, 84.) - 0.5) * 0.16, seed: n + 30., light: -side,
            };
            let depth = 4 + (hash(n, 85.) * 3.) as u8;
            trunk(&mut stage, &tree, misty(depth));
            let r = floor * (0.06 + hash(n, 86.) * 0.05);
            leaves(&mut stage, tree.x + tree.lean, floor * hash(n, 87.) * 0.14, (r * 1.9, r), -side, n + 300., |v, x, y| LEAF + 1 + shade(v, 4, x, y));
        }
        for i in 0..44 {
            let n = i as f64;
            let x = (hash(n, 11.) - 0.5) * wide / unit * 1.04;
            let r = floor * (0.022 + hash(n, 13.) * 0.03);
            let depth = 2 + (x.abs() * 7.).min(3.) as u8;
            leaves(&mut stage, mid(x), back + floor * (0.012 - hash(n, 12.) * 0.035), (r * 1.9, r), -x.signum(), n, |v, x, y| MIST + depth + shade(v, 4, x, y));
        }

        // The ground: moss in the sun, and shade under the trees.
        let ground = |x: f64| back + noise(x / 15., 6.) * floor * 0.025 + smooth(0.16, 0.5, ((x - mid(0.)) / unit).abs()) * floor * 0.012;
        for x in 0..w {
            let px = x as f64;
            for y in round(ground(px))..h {
                let py = y as f64;
                let spot = |cx: f64, cy: f64, rx: f64, ry: f64| (1. - ((px - mid(cx)) / unit / rx).hypot((py - stand - cy * floor) / floor / ry)).max(0.);
                let sun = spot(0.02, 0.01, 0.4, 0.13) * 1.1 + spot(0.17, 0.24, 0.24, 0.12) * 1.3 + spot(-0.2, 0.2, 0.16, 0.08) * 0.8;
                // Tufts, that cover the ones behind them.
                let tuft = noise(px / 2.3, py / 3.4) * 0.6 + noise(px / 11., py / 5.) * 0.7 - 0.65;
                let v = 1.0 - sun * 0.95 + tuft * 0.75;
                stage.set(x, y, if v < 0.95 { MOSS + shade(v, 4, x, y) } else { LEAF + 2 + shade((v - 0.9) * 1.5, 3, x, y) });
            }
        }

        // Stones that stand about the clearing, old and round, each on one that lies.
        for (i, (x, y, high)) in [(-0.225, -0.035, 0.15), (0.215, -0.04, 0.14), (-0.125, -0.058, 0.08), (0.12, -0.06, 0.085)].into_iter().enumerate() {
            let (cx, base, high) = (mid(x), stand + y * floor, high * floor);
            let half = high * 0.21;
            block(&mut stage, (cx - half * 1.9, cx + half * 1.9), base - high * 0.05, high * 0.07, high * 0.09, i as f64 + 40.);
            for j in 0..round(high) {
                let k = j as f64 / high;
                let across = half * (0.92 + 0.12 * (k * PI).sin()) * (1. - (1. - (k / 0.3).min(1.)).powi(2) * 0.95).max(0.).sqrt();
                for i in -round(across)..=round(across) {
                    let (px, py) = (round(cx) + i, round(base - high) + j);
                    let u = i as f64 / across.max(1.);
                    let grain = fractal(px as f64 / 4., py as f64 / 5.) - 0.5;
                    let v = 0.56 + u * x.signum() * 0.3 - (1. - k) * 0.12 + grain * 0.7;
                    let mossy = grain > 0.14 - (k - 0.4).abs() * 0.12;
                    stage.set(px, py, if mossy { MOSS + 1 + shade(v, 3, px, py) } else { STONE + 1 + shade(v, 4, px, py) });
                }
            }
        }

        // The round of flat stone the sword is on, and the steps up to it, of blocks that have moved.
        let row = |stage: &mut Stage, y: f64, half: f64, deep: f64, high: f64, parts: i32, seed: f64| {
            let mut from = mid(-half) + (hash(seed, 70.) - 0.5) * unit * 0.03;
            let end = mid(half) + (hash(seed, 71.) - 0.5) * unit * 0.03;
            let step = (end - from) / parts as f64;
            for i in 0..parts {
                let n = seed * 10. + i as f64;
                let to = if i == parts - 1 { end } else { from + step * (0.78 + hash(n, 72.) * 0.44) };
                block(stage, (from, to), stand + (y + (hash(n, 73.) - 0.5) * 0.012) * floor, deep * floor, high * floor * (0.86 + hash(n, 74.) * 0.28), n);
                from = to + 1.;
            }
        };
        row(&mut stage, -0.03, 0.2, 0.05, 0.012, 3, 1.);
        row(&mut stage, 0.005, 0.235, 0.045, 0.034, 4, 2.);
        row(&mut stage, 0.085, 0.16, 0.028, 0.04, 3, 3.);
        row(&mut stage, 0.152, 0.175, 0.03, 0.044, 2, 4.);
        row(&mut stage, 0.228, 0.15, 0.034, 0.048, 3, 5.);
        // The way that leads here.
        for (i, (x, y, r)) in [(-0.05, 0.325, 0.07), (0.075, 0.335, 0.05)].into_iter().enumerate() {
            block(&mut stage, (mid(x - r), mid(x + r)), stand + y * floor, 0.024 * floor, 0.018 * floor, 60. + i as f64);
        }

        // The stone that holds the sword has three corners, one of them towards us.
        let (half, deep) = (floor * 0.085, floor * 0.05);
        let top = stand - deep * 0.42;
        for j in 0..=round(deep) {
            let k = j as f64 / deep;
            let across = half * (1. - k * 0.96);
            for i in -round(across)..=round(across) {
                let (x, y) = (foot.0 + i, round(top) + j);
                let edge = across - (i as f64).abs() < 2.2 || j < 2;
                let grain = noise(x as f64 / 3., y as f64 / 2.) - 0.5;
                stage.set(x, y, STONE + shade(if edge { 0.04 } else { 0.3 } + grain * 0.3 + (i as f64 / half) * 0.12, 5, x, y));
            }
            // Its two sides.
            for (side, dark) in [(-1, 0.56), (1, 0.8)] {
                for d in 1..=round(floor * 0.02) {
                    let (x, y) = (foot.0 + side * round(across), round(top) + j + d);
                    stage.set(x, y, STONE + shade(dark + d as f64 / floor * 4., 5, x, y));
                    stage.set(x - side, y, STONE + shade(dark + d as f64 / floor * 4., 5, x - side, y));
                }
            }
        }
        let size = (SUNK - 45.) / tall;
        let mut cells = vec![];
        for y in 0..round(tall) {
            let half = round(460. / size);
            for x in -half..=half {
                let cell = most(500. + (x as f64 - 0.5) * size, 45. + y as f64 * size, size, sword);
                if cell != 0 {
                    cells.push((foot.0 + x, foot.1 + 1 - round(tall) + y, cell));
                }
            }
        }

        // Rocks beside the steps.
        for (x, y, r) in [(-0.285, 0.055, 0.062), (-0.235, 0.105, 0.045), (-0.33, 0.115, 0.036), (0.28, 0.06, 0.052), (0.235, 0.112, 0.036), (0.32, 0.12, 0.03), (-0.2, 0.215, 0.026), (0.205, 0.235, 0.03)] {
            let r = r * floor;
            for j in -round(r)..=round(r * 0.62) {
                for i in -round(r * 1.6)..=round(r * 1.6) {
                    let (px, py) = (i as f64 / r / 1.35, j as f64 / r);
                    if px.abs().powf(2.4) + py.abs().powf(2.4) > 0.66 + noise(i as f64 / 6. + x * 90., j as f64 / 5.) * 0.42 {
                        continue;
                    }
                    let grain = fractal(i as f64 / 6. + x * 50., j as f64 / 4.) - 0.5;
                    let v = 0.42 + py * 0.5 + px * f64::signum(x) * 0.3 + grain * 0.75;
                    let (sx, sy) = (round(mid(x)) + i, round(stand + floor * y) + j);
                    stage.set(sx, sy, if grain > 0.1 - (py < -0.2) as u8 as f64 * 0.1 { MOSS + 1 + shade(v, 3, sx, sy) } else { STONE + shade(v, 5, sx, sy) });
                }
            }
        }

        // The two great trees at either side.
        for (x, down, r, lean, seed) in [(-0.43, 0.115, 0.074, -0.07, 3.1), (0.435, 0.15, 0.084, 0.08, 5.6)] {
            let side = -f64::signum(x);
            let tree = Tree { x: mid(x), foot: stand + down * floor, r: r * floor, lean: lean * floor, seed, light: side };
            let bark = |v: f64, near: f64, px: i32, py: i32| {
                let up = (tree.foot - py as f64) / floor;
                let mossy = fractal(px as f64 / 5., py as f64 / 8.) * 0.7 + fractal(px as f64 / 17., py as f64 / 30.) * 0.3 + (0.16 - up * 0.5).max(0.) * 0.9 + near * 0.05 > 0.62;
                if mossy { MOSS + 1 + shade(v + 0.12, 3, px, py) } else { BARK + shade(v, 5, px, py) }
            };
            let from = tree.x + tree.lean * 0.45;
            let r = tree.r;
            let wood = |i: f64, j: f64, px: i32, py: i32| bark(0.55 + j * 0.3 - i * side * 0.2 + (noise(px as f64 / 5., py as f64 / 2.) - 0.5) * 0.5, 0., px, py);
            for (y, to, up, thick) in [(0.33, 0.12, 0.1, 0.46), (0.26, -0.13, 0.05, 0.42), (0.2, 0.2, -0.05, 0.4)] {
                bough(&mut stage, [(from, floor * y), (from + side * to * unit * 0.5, floor * (y - 0.03)), (from + side * to * unit, floor * up)], (r * thick, r * 0.14), wood);
            }
            trunk(&mut stage, &tree, bark);
        }
        // Leaves overhead, thick at the corners, and what hangs from them.
        let green = |v: f64, x: i32, y: i32| LEAF + shade(v, 5, x, y);
        for i in 0..84 {
            let n = i as f64;
            let x = hash(n, 15.) * wide;
            let out = ((x - mid(0.)) / unit).abs().min(0.62);
            if out < 0.17 {
                continue;
            }
            let y = floor * (hash(n, 16.) * (out - 0.13) * 0.52 - 0.02);
            let r = floor * (0.022 + hash(n, 17.) * 0.03 + out * 0.045);
            leaves(&mut stage, x, y, (r * 1.8, r), if x < mid(0.) { 1. } else { -1. }, n + 40., green);
        }
        for i in 0..26 {
            let n = i as f64;
            let x = (0.24 + hash(n, 75.) * 0.27) * if i % 2 == 0 { -1. } else { 1. };
            let (from, long) = (floor * 0.06, floor * (0.09 + hash(n, 76.) * 0.17) * (x.abs() * 2.2).min(1.));
            for d in 0..round(long) {
                let px = round(mid(x) + (d as f64 / 9. + n).sin() * 1.3);
                let py = round(from) + d;
                stage.set(px, py, LEAF + 2 + (d % 5 > 2) as u8);
                if d % 4 == (n as i32 & 3) {
                    stage.set(px + if d % 8 < 4 { 1 } else { -1 }, py, LEAF + 1);
                }
            }
        }
        // Bushes on either side, that leave the way free, and grass over the roots and round the stones.
        for i in 0..30 {
            let n = i as f64;
            let side = if i % 2 == 0 { -1. } else { 1. };
            let x = side * (0.29 + hash(n, 77.) * 0.3);
            let y = stand + floor * (0.1 + hash(n, 78.) * 0.17);
            let r = floor * (0.022 + hash(n, 79.) * 0.03);
            leaves(&mut stage, mid(x), y, (r * 1.8, r), -side, n + 130., |v, x, y| LEAF + shade(v + 0.08, 5, x, y));
        }
        let k = floor / 294.;
        for (x, y) in [(-0.375, 0.2), (-0.355, 0.215), (0.365, 0.235), (0.345, 0.225), (-0.255, 0.15)] {
            let Stage { back, canvas, .. } = &mut stage;
            let (rows, size) = (MUSHROOM.len() as f64 * k, k);
            for j in 0..round(rows) {
                for i in 0..round(7. * size) {
                    let cell = paint(MUSHROOM[((j as f64 + 0.5) / size) as usize % 5].as_bytes()[((i as f64 + 0.5) / size) as usize % 7]);
                    let (px, py) = (round(mid(x)) + i, round(stand + y * floor - rows) + j);
                    if cell != 0 && px >= 0 && px < canvas.width && py >= 0 && py < canvas.height {
                        back[(py * canvas.width + px) as usize] = cell;
                    }
                }
            }
        }

        // Rays from the upper right, soft at their edges, the widest on the sword.
        let mut rays = vec![];
        for y in 0..h {
            for x in 0..w {
                let (px, py) = ((x as f64 - mid(0.)) / unit, y as f64 / floor);
                let across = px + (py - 0.56) * 0.4;
                let end = 1. - smooth(0.7, 1.02, py);
                for (i, (at, half, power)) in [(0., 0.062, 1.), (0.115, 0.03, 0.75), (0.185, 0.02, 0.5), (-0.13, 0.026, 0.5), (0.3, 0.034, 0.55), (-0.27, 0.02, 0.35)].iter().enumerate() {
                    let v = (1. - ((across - at) / half).abs()).max(0.).powf(0.6) * power * end;
                    let v = (v * 5. + dither(x, y)).floor() / 5.;
                    if v > 0. {
                        rays.push(((y * w + x) as usize, v, i));
                    }
                }
            }
        }
        // Mist lies on the ground, thickest at the far side.
        let rows = round(floor * 0.2);
        let fog = (0..rows * w * 2)
            .map(|i| {
                let (x, y) = ((i % (w * 2)) as f64, (i / (w * 2)) as f64);
                let end = w as f64 * 2.;
                let f = |x: f64| fractal(x / 46., y / 9. + 7.);
                let v = mix(f(x), f(x - end), smooth(end * 0.75, end, x));
                let k = y / rows as f64;
                ((v - 0.36).max(0.) * 2.4 * (k * PI).sin().powf(0.8) * 6. + dither(x as i32, y as i32)).floor() / 6.
            })
            .collect();

        // Grass: short in the sun and round all that stands, and long blades and ferns at the corners.
        let mut blades = vec![];
        for i in 0..w * 5 {
            let n = i as f64;
            let (x, y) = (hash(n, 20.) * wide, stand - floor * 0.05 + hash(n, 21.).powf(0.8) * (h as f64 - stand + floor * 0.09));
            let (ox, oy) = ((x - mid(0.)) / unit, (y - stand) / floor);
            // Not on the steps.
            let steps = ox.abs() < if oy < 0.08 { 0.235 } else { 0.175 } && oy < 0.3;
            if steps && hash(n, 22.) > 0.03 {
                continue;
            }
            let sun = (1. - (ox - 0.1).hypot((oy - 0.2) * 1.3) / 0.42).clamp(0., 1.);
            // In patches, as it grows, and not each blade a colour of its own.
            let patch = fractal(x / 16., y / 7.) * 0.8 + hash(n, 23.) * 0.2 - sun * 0.42;
            let cell = if patch < 0.2 { MOSS + 1 } else if patch < 0.36 { MOSS + 2 } else if patch < 0.5 { LEAF + 2 } else { LEAF + 3 };
            blades.push(Blade { x, foot: y, tall: floor * (0.012 + oy.max(0.) * 0.05 + hash(n, 25.) * 0.016), bend: hash(n, 26.) - 0.5, cell, kind: Growth::Grass });
        }
        for i in 0..120 {
            let n = i as f64;
            let side = if i % 2 == 0 { -1. } else { 1. };
            let out = hash(n, 27.);
            let kind = if i % 7 == 0 { Growth::Fern } else { Growth::Reed };
            blades.push(Blade {
                x: wide * 0.5 + side * (wide * 0.5 - out * out * unit * 0.25),
                foot: h as f64 * (0.95 + hash(n, 28.) * 0.09),
                tall: floor * (0.09 + hash(n, 29.) * 0.15) * (1. - out * 0.45) * if kind == Growth::Fern { 1.2 } else { 1. },
                bend: (hash(n, 30.) - 0.5) * 2.6,
                cell: LEAF + 1 + (hash(n, 31.) * 3.) as u8,
                kind,
            });
        }
        // Ferns farther in, at the edge of the clearing.
        for i in 0..36 {
            let n = i as f64;
            let side = if i % 2 == 0 { -1. } else { 1. };
            let plant = (i / 6) as f64;
            blades.push(Blade {
                x: mid(side * (0.27 + hash(plant, 32.) * 0.1)),
                foot: stand + floor * (0.02 + hash(plant, 33.) * 0.15),
                tall: floor * (0.05 + hash(n, 34.) * 0.035),
                bend: (i % 6) as f64 * 0.8 - 2. + hash(n, 35.) * 0.4,
                cell: LEAF + 1 + (hash(n, 36.) * 2.) as u8,
                kind: Growth::Fern,
            });
        }
        blades.sort_by(|a, b| a.foot.total_cmp(&b.foot));

        let flowers = [(-0.315, 0.05, 1.), (0.225, 0.15, 1.1), (0.33, 0.06, 0.9), (-0.335, 0.075, 0.9), (-0.215, 0.29, 1.4), (0.245, 0.3, 1.5), (0.28, 0.275, 1.2), (-0.18, 0.18, 1.)];
        let flowers = flowers.map(|(x, y, s)| (mid(x), stand + y * floor, s * k)).to_vec();
        let koroks = [(0.275, 0.05, 1, 31., 2.), (-0.268, 0.075, 0, 23., 4.), (0.33, 0.205, 2, 41., 9.)];
        let koroks: Vec<Korok> = koroks.map(|(x, y, leaf, every, at)| Korok { x: mid(x), foot: stand + y * floor, leaf, every, at }).into();
        Grove { stage, rays, fog, blades, sword: cells, foot, tall, flowers, koroks, floor, unit }
    }
}

impl Scene for Grove {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        let Stage { canvas, lut, now, night, lamps, .. } = &mut self.stage;
        let (now, night, lamps, wide) = (*now, *night, *lamps, canvas.width as f64);
        let (floor, k) = (self.floor, self.floor / 294.);
        let stand = self.foot.1 as f64;
        let mid = |x: f64| wide * 0.5 + x * self.unit;

        // The sun's rays by day, the moon's by night, and hardly any between the two.
        let low = smooth(15.5, 18., h) + 1. - smooth(6.5, 9., h);
        let day = smooth(6., 7.4, h) * (1. - smooth(18.4, 20., h));
        let sun = mix3([92., 104., 62.], [120., 76., 26.], clamp(low));
        let ray: Rgb = std::array::from_fn(|j| sun[j] * day + [16., 40., 62.][j] * night);
        // Leaves move somewhere above, and each ray comes and goes.
        let power: [f64; 6] = std::array::from_fn(|i| 0.74 + 0.26 * (now * (0.23 + i as f64 * 0.05) + i as f64 * 2.1).sin());
        for (i, v, n) in &self.rays {
            let v = v * power[*n];
            canvas.add(*i, ray.map(|c| c * v));
        }

        // The mist goes slowly by, over the far side of the clearing.
        let fog: Rgb = mix3([70., 92., 74.], [20., 44., 58.], night);
        let (w, row) = (canvas.width as usize, canvas.width as usize * 2);
        let (first, shift) = (round(stand - floor * 0.15).max(0) as usize, (now * 2.2) as usize % row);
        for (y, line) in self.fog.chunks_exact(row).enumerate() {
            for x in 0..w {
                let v = line[(x + shift) % row];
                if v > 0. {
                    canvas.add((first + y) * w + x, fog.map(|c| c * v));
                }
            }
        }

        let pulse = 0.84 + 0.16 * (now * 0.9).sin();
        let mut stands = false;
        let mut koroks = self.koroks.iter().peekable();
        for blade in &self.blades {
            while let Some(korok) = koroks.next_if(|korok| korok.foot < blade.foot) {
                peek(canvas, lut, korok, now, k * 1.25);
            }
            if !stands && blade.foot > stand + floor * 0.012 {
                stands = true;
                shine(canvas, lut, (&self.sword, self.foot, self.tall), now, lamps, pulse);
            }
            grow(canvas, lut, blade, now);
        }
        for (x, y, size) in &self.flowers {
            let sway = (now * 0.9 + x).sin() * 0.7;
            draw(canvas, lut, PRINCESS, x + sway, *y, *size, f64::MAX);
            canvas.glow(x + sway, y - 11. * size, round(11. * size), [40., 130., 230.], (0.12 + 0.5 * lamps) * pulse);
        }

        // A Blupee sits there on some nights' hours, until it is gone.
        let t = now % 48.;
        let there = night * smooth(8., 9., t) * (1. - smooth(33., 33.4, t));
        if there > 0.5 {
            let (x, y) = (mid(-0.255), stand + floor * 0.255 - if t % 6. < 0.4 { (t % 6. / 0.4 * PI).sin() * 4. * k } else { 0. });
            canvas.glow(x, y - 8. * k, round(26. * k), [50., 140., 220.], 0.5 * pulse);
            draw(canvas, lut, BLUPEE_SITS, x, y, k * 1.15, f64::MAX);
        }

        // Fairies: one by day, more once it is dark.
        for i in 0..if lamps > 0.5 { 4 } else { 1 } {
            let n = i as f64;
            let across = |t: f64| (t * 0.21 + n * 1.9).sin() * 0.2 + (t * 0.57 + n).sin() * 0.05;
            let height = |t: f64| stand - floor * (0.17 + 0.1 * (t * 0.33 + n * 2.7).sin() + 0.02 * (t * 1.7 + n).sin());
            let (x, y) = (mid(across(now)), height(now));
            // A few motes hang where she was, then fall away.
            for j in 0..5 {
                let age = (now * 0.8 + j as f64 * 0.2 + n * 0.37).fract();
                let t = now - age * 1.25;
                canvas.glow(mid(across(t)), height(t) + age * age * 15. * k, 2, [255., 210., 120.], 1. - age);
            }
            canvas.glow(x, y, round(17. * k), [220., 120., 200.], 0.55);
            // Wings trail the flight. Both show while she hovers at a turn.
            let dx = across(now + 0.1) - across(now - 0.1);
            let beat = (now * (6. + n * 0.37) + n) as usize & 1;
            let size = k * 1.4;
            let foot = y + 2. * size;
            if dx > -0.0015 {
                draw(canvas, lut, LEFT_WING[beat], x - 3. * size, foot, size, f64::MAX);
            }
            if dx < 0.0015 {
                draw(canvas, lut, RIGHT_WING[beat], x + 3. * size, foot, size, f64::MAX);
            }
            draw(canvas, lut, FAIRY_BODY, x, foot, size, f64::MAX);
        }

        // The Deku Tree's petals come down through the light, and at night there are fireflies too.
        for i in 0..26 {
            let n = i as f64;
            let life = (now * (0.028 + hash(n, 61.) * 0.03) + hash(n, 60.)) % 1.;
            let x = mid((hash(n, 62.) - 0.5) * 1.1) + (now * 0.7 + n * 2.).sin() * 9. * k - life * 30. * k;
            let y = life * floor * 1.05;
            let colour = lut[(BLOSSOM + (i % 2) as u8) as usize];
            canvas.put(x, y, colour);
            if (now * 2. + n).sin() > 0. {
                canvas.put(x + 1., y, colour);
            } else {
                canvas.put(x, y + 1., colour);
            }
            if lamps > 0.1 {
                let on = (now * 1.1 + n * 2.3).sin().max(0.);
                let (x, y) = (wide * hash(n, 64.) + (now * 0.4 + n).sin() * 9., floor * (0.45 + hash(n, 65.) * 0.55) + (now * 0.6 + n).sin() * 5.);
                canvas.glow(x, y, 3, [200., 235., 100.], on * lamps);
            }
        }
    }
}

/// A Korok comes up out of the grass, looks, shakes, and hides again.
fn peek(canvas: &mut Canvas, lut: &[u32], korok: &Korok, now: f64, k: f64) {
    let t = (now + korok.at) % korok.every;
    let up = smooth(0., 0.7, t) * (1. - smooth(korok.every * 0.7, korok.every * 0.7 + 0.4, t));
    if up == 0. {
        return;
    }
    let x = korok.x + if t % 5. > 4. { (now * 17.).sin() * 1.2 * k } else { 0. };
    let hop = if t % 7. < 0.5 { (t % 7. * 2. * PI).sin() * 3. * k } else { 0. };
    let (body, foot) = (KOROK_BODY.len() as f64 * k, korok.foot + (1. - up) * 21. * k - hop);
    draw(canvas, lut, KOROK_BODY, x, foot, k, korok.foot);
    draw(canvas, lut, KOROK_HEADS[korok.leaf], x, foot - body, k, korok.foot);
}

type Standing<'a> = (&'a [(i32, i32, u8)], (i32, i32), f64);

/// The sword, in a light of its own that breathes, strongest where the blade goes into the stone.
fn shine(canvas: &mut Canvas, lut: &[u32], (cells, foot, tall): Standing, now: f64, lamps: f64, pulse: f64) {
    let (x, y) = (foot.0 as f64, foot.1 as f64);
    canvas.glow(x, y - tall * 0.4, round(tall * 0.62), [50., 130., 235.], (0.18 + 0.24 * lamps) * pulse);
    canvas.glow(x, y - tall * 0.14, round(tall * 0.3), [70., 170., 245.], (0.3 + 0.16 * lamps) * pulse);
    let gleam = now % 9. / 1.4 * tall;
    for (x, y, cell) in cells {
        canvas.put(*x as f64, *y as f64, lut[*cell as usize]);
        let down = (y - foot.1) as f64 + tall + (x - foot.0) as f64;
        if (down - gleam).abs() < tall * 0.035 && *x >= 0 && *x < canvas.width && *y >= 0 {
            canvas.add((y * canvas.width + x) as usize, [60.; 3]);
        }
    }
}

fn grow(canvas: &mut Canvas, lut: &[u32], blade: &Blade, now: f64) {
    let Blade { x, foot, tall, bend, cell, kind } = *blade;
    // Hardly a wind gets in here.
    let air = (noise(x / 60. - now * 0.3, foot / 40.) - 0.4) * 0.5 + (now * 0.8 + x).sin() * 0.05;
    let light = if cell > LEAF && cell < STONE { cell - 1 } else { cell };
    for j in 0..round(tall) {
        let k = j as f64 / tall;
        if kind == Growth::Grass {
            canvas.put(x + (bend + air) * tall * k * k * 0.7, foot - j as f64, lut[if k > 0.6 { light } else { cell } as usize]);
            continue;
        }
        // It falls over at its end.
        let dx = (bend * 0.6 + air * 0.5) * tall * k * k;
        let (px, py) = (x + dx, foot - j as f64 * (1. - 0.32 * k * bend.abs().min(1.8)));
        canvas.put(px, py, lut[if k > 0.55 { light } else { cell } as usize]);
        if kind == Growth::Reed {
            if k < 0.72 {
                canvas.put(px + 1., py, lut[(cell + 1).min(LEAF + 4) as usize]);
            }
        } else if j % 3 == 0 && k > 0.12 {
            // Leaves in pairs, shorter towards the end.
            let long = round((1. - k) * tall * 0.26 + 1.);
            for i in 1..=long {
                let droop = i as f64 * 0.55;
                canvas.put(px - i as f64, py + droop, lut[light as usize]);
                canvas.put(px + i as f64, py + droop, lut[cell as usize]);
            }
        }
    }
}
