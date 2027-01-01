//! The coiled sword in a bonfire, on a plain of ash. After Dark Souls III; drawn from scratch.

use crate::art::*;
use crate::stage::*;
use std::f64::consts::PI;

const NIGHT: Key = Key {
    hour: 0., sky: [0x08080e, 0x120f18, 0x33201f, 0x5c3022, 0x864424], far: 0x54291b, near: 0x0a080a,
    cloud: [0x0e0c12, 0x2a1c20], light: [0.2, 0.17, 0.2],
};
const NOON: Key = Key {
    hour: 10.5, sky: [0x8c7e4a, 0xae9b54, 0xceba66, 0xe4d07c, 0xf4e6a8], far: 0xdac888, near: 0x2a2820,
    cloud: [0x86774a, 0xd8c676], light: [1., 0.97, 0.84],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5., ..NIGHT },
    Key { hour: 7.2, sky: [0x5a5558, 0x857870, 0xb2997c, 0xdcb886, 0xf4d8a0], far: 0xcfae88, near: 0x25201f, cloud: [0x5e5656, 0xc8a884], light: [0.84, 0.74, 0.66] },
    NOON,
    Key { hour: 15., ..NOON },
    Key { hour: 18.2, sky: [0x5a2a18, 0x963e18, 0xd0601c, 0xf0902c, 0xffc458], far: 0xe08834, near: 0x24120c, cloud: [0x4c2418, 0xd46c24], light: [1.04, 0.66, 0.42] },
    Key { hour: 19.8, sky: [0x1c1218, 0x3c181c, 0x74261a, 0xb0401c, 0xe07428], far: 0xa84420, near: 0x140a0c, cloud: [0x201218, 0x6e281c], light: [0.5, 0.32, 0.3] },
    Key { hour: 22., sky: [0x0a080c, 0x180e12, 0x441e1a, 0x762e1a, 0xa8481e], far: 0x642a18, near: 0x0c0809, cloud: [0x120c10, 0x361a18], light: [0.24, 0.18, 0.19] },
    Key { hour: 24., ..NIGHT },
];

const PAINTS: [Paint; 45] = [
    // Ash, from light to shade: far off, nearer, and here.
    Paint::Lit(0xe4decc, 0.62), Paint::Lit(0xbcb5a4, 0.62), Paint::Lit(0x938c80, 0.62), Paint::Lit(0x6c6660, 0.62), Paint::Lit(0x484442, 0.62),
    Paint::Lit(0xe4decc, 0.3), Paint::Lit(0xbcb5a4, 0.3), Paint::Lit(0x938c80, 0.3), Paint::Lit(0x6c6660, 0.3), Paint::Lit(0x484442, 0.3),
    Paint::Lit(0xe4decc, 0.05), Paint::Lit(0xbcb5a4, 0.05), Paint::Lit(0x938c80, 0.05), Paint::Lit(0x6c6660, 0.05), Paint::Lit(0x484442, 0.05),
    // What stands far off, from its top down into the haze: the castle, the towers, and those nearer.
    Paint::Depth(0.58), Paint::Depth(0.68), Paint::Depth(0.79), Paint::Depth(0.9),
    Paint::Depth(0.32), Paint::Depth(0.42), Paint::Depth(0.55), Paint::Depth(0.7),
    // Old swords: far, nearer, here, and the edge that the light finds.
    Paint::Depth(0.4), Paint::Depth(0.2), Paint::Depth(0.), Paint::Lit(0xa89c88, 0.3), Paint::Lit(0xa89c88, 0.),
    // Bone.
    Paint::Lit(0xf4ead0, 0.), Paint::Lit(0xb8a888, 0.), Paint::Lit(0x4c4236, 0.),
    // The iron of the sword, from its edge in the light to its shade.
    Paint::Lamp(0xa48460, 0xf09450), Paint::Lamp(0x5e4a3a, 0x8c4424), Paint::Lamp(0x3a2c24, 0x482218), Paint::Lamp(0x1a1412, 0x1e0f0e),
    // The embers in its folds.
    Paint::Lamp(0xa83010, 0xa82808), Paint::Lamp(0xec4c10, 0xf04c10), Paint::Lamp(0xff9424, 0xff9420), Paint::Lamp(0xffe478, 0xffe880),
    // Fire, from its outside in: pale by day.
    Paint::Lamp(0xec9a50, 0xc03008), Paint::Lamp(0xfcbc64, 0xf06410), Paint::Lamp(0xffe09a, 0xffac28), Paint::Lamp(0xfffae0, 0xfff0a0),
    // Ash in the air.
    Paint::Lit(0xf6f0dc, 0.1), Paint::Lit(0x8c867a, 0.2),
];
const ASH: u8 = PAINT;
const CASTLE: u8 = PAINT + 15;
const TOWER: u8 = PAINT + 19;
const RELIC: u8 = PAINT + 23;
const BONE: u8 = PAINT + 28;
const IRON: u8 = PAINT + 31;
const EMBER: u8 = PAINT + 35;
const FIRE: u8 = PAINT + 39;
const FLAKE: u8 = PAINT + 43;

// The sword is measured from a model of the one in the game, seen from the front: its middle at 387, from
// 95 down to its point at 3107. What comes later covers what came before.
const SWORD: [(u8, Shape); 38] = [
    // The loop at its end, open.
    (IRON + 1, &[(366., 98.), (398., 94.), (418., 116.), (428., 170.), (425., 218.), (408., 272.), (410., 390.), (420., 600.), (416., 650.), (354., 650.), (350., 600.),
        (362., 390.), (362., 320.), (346., 254.), (332., 200.), (334., 150.), (348., 114.)]),
    (IRON, &[(384., 93.), (400., 94.), (420., 118.), (430., 170.), (427., 218.), (410., 272.), (396., 262.), (408., 200.), (406., 150.), (390., 122.)]),
    (0, &[(382., 122.), (400., 144.), (405., 190.), (396., 240.), (380., 262.), (365., 232.), (360., 186.), (366., 144.)]),
    // The grip, and the knot under it.
    (IRON + 1, &[(388., 280.), (410., 290.), (410., 390.), (420., 600.), (394., 600.), (388., 400.)]),
    (EMBER, &[(372., 380.), (388., 370.), (390., 590.), (372., 590.)]),
    (IRON + 2, &[(354., 645.), (418., 645.), (431., 700.), (430., 750.), (412., 850.), (424., 892.), (350., 892.), (362., 850.), (344., 760.), (342., 700.)]),
    (IRON + 3, &[(354., 645.), (374., 645.), (368., 740.), (384., 850.), (374., 892.), (350., 892.), (362., 850.), (344., 760.), (342., 700.)]),
    (IRON, &[(408., 650.), (420., 650.), (433., 700.), (431., 755.), (416., 800.), (408., 760.), (413., 700.)]),
    // The guard: two arms that end in points, and flow down into the blade.
    (IRON + 2, &[(202., 886.), (290., 888.), (352., 880.), (424., 880.), (500., 882.), (574., 904.), (530., 936.), (478., 964.), (466., 1010.), (306., 1010.), (326., 968.), (262., 938.)]),
    (IRON, &[(202., 884.), (290., 886.), (352., 878.), (424., 878.), (500., 882.), (576., 904.), (500., 904.), (290., 906.)]),
    (EMBER + 1, &[(222., 902.), (290., 916.), (340., 958.), (330., 984.), (262., 938.)]),
    (EMBER + 1, &[(560., 906.), (500., 912.), (452., 950.), (462., 984.), (480., 960.), (530., 934.)]),
    // The blade: thick under the guard, and then three turns and a point.
    (IRON + 2, &[(318., 980.), (464., 980.), (476., 1090.), (468., 1170.), (440., 1235.), (422., 1262.), (463., 1343.), (467., 1417.), (443., 1492.), (408., 1537.),
        (455., 1620.), (470., 1703.), (465., 1780.), (440., 1862.), (406., 1927.), (441., 2005.), (466., 2093.), (466., 2183.), (460., 2283.), (437., 2397.), (418., 2503.), (413., 2583.),
        (425., 2683.), (427., 2757.), (413., 2883.), (400., 3010.), (388., 3107.), (380., 3060.), (367., 2930.), (353., 2817.), (357., 2717.), (365., 2577.),
        (360., 2510.), (343., 2410.), (320., 2303.), (313., 2183.), (313., 2117.), (323., 2010.), (355., 1935.), (337., 1890.), (313., 1803.), (302., 1717.), (313., 1637.), (352., 1550.),
        (330., 1510.), (312., 1430.), (312., 1323.), (342., 1262.), (314., 1190.), (300., 1100.), (304., 1030.)]),
    // Its left side in the shade, turn by turn.
    (IRON + 3, &[(304., 1030.), (330., 990.), (350., 1100.), (400., 1230.), (424., 1290.), (410., 1300.), (342., 1262.), (314., 1190.), (300., 1100.)]),
    (IRON + 3, &[(312., 1380.), (340., 1400.), (400., 1500.), (424., 1575.), (414., 1590.), (352., 1550.), (330., 1510.), (312., 1430.)]),
    (IRON + 3, &[(302., 1717.), (330., 1760.), (400., 1890.), (420., 1970.), (410., 1985.), (355., 1935.), (337., 1890.), (313., 1803.)]),
    (IRON + 3, &[(313., 2150.), (340., 2230.), (390., 2400.), (404., 2560.), (365., 2577.), (360., 2510.), (343., 2410.), (320., 2303.)]),
    // Where each turn faces the light.
    (IRON + 1, &[(420., 990.), (464., 990.), (476., 1090.), (468., 1170.), (440., 1235.), (424., 1200.), (436., 1100.)]),
    (IRON, &[(450., 1020.), (468., 1020.), (478., 1090.), (471., 1165.), (456., 1190.), (450., 1150.), (456., 1090.)]),
    (IRON + 1, &[(400., 1250.), (422., 1262.), (463., 1343.), (467., 1417.), (443., 1492.), (428., 1440.), (430., 1350.)]),
    (IRON, &[(434., 1300.), (446., 1300.), (466., 1343.), (470., 1417.), (456., 1450.), (446., 1420.), (446., 1350.)]),
    (IRON + 1, &[(392., 1530.), (408., 1537.), (455., 1620.), (470., 1703.), (465., 1780.), (440., 1862.), (430., 1760.), (426., 1640.)]),
    (IRON, &[(434., 1590.), (446., 1596.), (460., 1630.), (473., 1703.), (468., 1775.), (454., 1812.), (446., 1760.), (450., 1690.)]),
    (IRON + 1, &[(392., 1925.), (406., 1927.), (441., 2005.), (466., 2093.), (466., 2183.), (460., 2283.), (437., 2397.), (430., 2250.), (422., 2060.)]),
    (IRON, &[(428., 1985.), (440., 1995.), (469., 2093.), (469., 2183.), (463., 2283.), (446., 2340.), (446., 2250.), (446., 2100.)]),
    // Embers in the folds: red, orange, and yellow where they are hottest.
    (EMBER, &[(350., 1250.), (376., 1290.), (420., 1420.), (424., 1500.), (414., 1530.), (360., 1440.), (314., 1390.), (314., 1323.)]),
    (EMBER + 1, &[(350., 1257.), (372., 1300.), (414., 1420.), (418., 1523.), (372., 1420.), (322., 1370.), (322., 1325.)]),
    (EMBER + 2, &[(350., 1266.), (368., 1300.), (396., 1400.), (404., 1470.), (366., 1400.), (336., 1340.)]),
    (EMBER + 3, &[(352., 1280.), (366., 1310.), (388., 1400.), (372., 1390.), (350., 1330.)]),
    (EMBER, &[(350., 1552.), (384., 1610.), (428., 1720.), (430., 1830.), (420., 1922.), (382., 1830.), (336., 1740.), (324., 1650.)]),
    (EMBER + 1, &[(350., 1562.), (383., 1630.), (425., 1730.), (426., 1820.), (418., 1915.), (383., 1800.), (344., 1717.), (346., 1643.)]),
    (EMBER + 2, &[(364., 1690.), (404., 1740.), (424., 1810.), (420., 1915.), (394., 1830.)]),
    (EMBER + 3, &[(386., 1780.), (408., 1776.), (424., 1850.), (418., 1908.), (398., 1840.)]),
    (EMBER, &[(364., 2030.), (396., 2070.), (424., 2170.), (430., 2290.), (414., 2505.), (392., 2370.), (350., 2230.), (342., 2110.)]),
    (EMBER + 1, &[(370., 2060.), (394., 2110.), (420., 2180.), (427., 2283.), (413., 2500.), (393., 2357.), (362., 2230.), (354., 2120.)]),
    (EMBER + 3, &[(384., 2180.), (404., 2220.), (422., 2310.), (420., 2400.), (412., 2495.), (398., 2340.)]),
    (EMBER + 1, &[(365., 2577.), (384., 2620.), (400., 2700.), (425., 2690.), (427., 2757.), (413., 2883.), (400., 3010.), (388., 3107.), (380., 3060.), (367., 2930.), (353., 2817.), (357., 2717.)]),
    (EMBER + 2, &[(368., 2600.), (380., 2650.), (404., 2800.), (398., 2950.), (388., 3090.), (374., 2900.), (362., 2780.)]),
];
/// Where the sword goes into the ash.
const SUNK: f64 = 2930.;
/// It is so thin that in whole pixels it needs a little more.
const WIDER: f64 = 1.12;


// Lothric as it is on the cover of the game, far off: 720 wide, its foot at 360.
const LOTHRIC: [Shape; 9] = [
    &[(300., 370.), (304., 270.), (318., 250.), (318., 150.), (310., 130.), (322., 116.), (345., 100.), (353., 88.), (358., 60.), (367., 14.), (375., 60.), (381., 95.), (392., 118.), (402., 106.),
        (418., 125.), (440., 140.), (462., 156.), (470., 184.), (478., 165.), (490., 146.), (506., 165.), (510., 330.), (540., 370.)],
    &[(236., 370.), (243., 230.), (254., 180.), (267., 172.), (273., 136.), (279., 172.), (285., 190.), (289., 260.), (302., 290.), (304., 370.)],
    // The arch between the two.
    &[(276., 168.), (290., 146.), (316., 128.), (318., 142.), (296., 158.), (282., 178.)],
    &[(192., 370.), (196., 250.), (209., 200.), (217., 250.), (219., 370.)],
    &[(222., 370.), (222., 262.), (228., 226.), (234., 262.), (234., 370.)],
    &[(514., 370.), (517., 240.), (517., 202.), (530., 202.), (534., 370.)],
    &[(550., 370.), (552., 212.), (564., 212.), (568., 300.), (577., 290.), (600., 245.), (618., 238.), (625., 325.), (660., 326.), (694., 294.), (712., 300.), (716., 370.)],
    &[(150., 370.), (152., 320.), (160., 296.), (166., 370.)],
    &[(120., 370.), (170., 344.), (190., 330.), (240., 340.), (560., 330.), (720., 340.), (790., 370.)],
];
// Ruins that stand before it, each from a foot at 0 up: a hall and its spire, a tower with two, a tower that falls.
const RUINS: [&[Shape]; 3] = [
    &[&[(0., 0.), (10., 50.), (34., 74.), (44., 150.), (60., 164.), (66., 250.), (120., 290.), (155., 330.), (172., 432.), (182., 420.), (172., 320.), (220., 300.),
        (225., 240.), (254., 240.), (257., 316.), (270., 324.), (288., 316.), (286., 250.),
        (312., 226.), (316., 150.), (350., 90.), (440., 110.), (450., 0.)]],
    &[&[(0., 0.), (4., 80.), (22., 104.), (28., 216.), (52., 250.), (88., 362.), (98., 340.), (94., 250.), (112., 260.),
        (152., 392.), (160., 300.), (160., 260.), (190., 250.), (230., 210.), (260., 160.), (240., 70.), (252., 0.)]],
    &[&[(0., 0.), (66., 214.), (82., 226.), (140., 208.), (146., 190.), (124., 90.), (112., 0.)], &[(150., 0.), (160., 60.), (182., 76.), (200., 40.), (230., 34.), (240., 0.)]],
];

/// How dark a place is, as one of so many shades.
fn shade(v: f64, of: u8, x: i32, y: i32) -> u8 {
    (v * of as f64 + dither(x, y) - 0.5).floor().clamp(0., of as f64 - 1.) as u8
}

/// A silhouette `high` units tall whose left foot is at `x`; it fades into the haze at its foot.
fn far(stage: &mut Stage, picture: impl Fn(f64, f64) -> bool, (wide, high): (f64, f64), (x, foot): (f64, f64), size: f64, cell: u8) {
    let grain = 1. / size;
    for j in 0..=round(high * size) {
        for i in 0..=round(wide * size) {
            if picture((i as f64 + 0.5) * grain, (j as f64 + 0.5) * grain) {
                let (px, py) = (round(x) + i, round(foot) - j);
                let haze = 1. - j as f64 * grain / high * 1.5;
                stage.set(px, py, cell + shade(haze.max(0.), 4, px, py));
            }
        }
    }
}

/// A sword that someone left here, `lean` to a side, its blade in the ash.
struct Relic {
    x: f64,
    foot: f64,
    tall: f64,
    lean: f64,
    /// Its guard is straight, bent down, or gone with its grip.
    kind: usize,
    /// How near it is: 0 far, 2 here.
    near: u8,
}

fn relic(stage: &mut Stage, relic: &Relic) {
    let Relic { x, foot, tall, lean, kind, near } = *relic;
    let edge = if near == 0 { RELIC + 3 } else { RELIC + 4 };
    let turn = lean.hypot(1.);
    let reach = tall * 0.24 + 2.;
    for j in 0..=round(tall + 2.) {
        let mid = lean * j as f64;
        for i in round(mid - reach)..=round(mid + reach) {
            // Along the sword, and across it.
            let up = (j as f64 + i as f64 * lean) / turn / tall;
            let across = (i as f64 - lean * j as f64) / turn;
            let blade = (tall * (0.022 + 0.012 * (0.7 - up).max(0.) + 0.012 * (kind > 0) as u8 as f64)).max(0.5);
            let bent = if kind == 1 { across.abs() / tall * 0.4 } else { 0. };
            let part = if up < 0.7 {
                kind != 2 || up + across / tall * 1.4 < 0.6
            } else {
                kind != 2 && (up < 0.985 || across.abs() < tall * 0.03 + 0.3)
            };
            let wide = if up < 0.7 { blade } else if up > 0.95 { (tall * 0.028).max(0.8) } else { (tall * 0.013).max(0.5) };
            let guard = kind != 2 && (up + bent - 0.72).abs() < (0.55 / tall).max(0.013) && across.abs() < tall * 0.15;
            if up <= 1. && part && across.abs() <= wide || guard {
                // The light comes from the right.
                let lit = near > 0 && up < 0.7 && !guard && across > wide - 1. && wide > 1.;
                stage.set(round(x) + i, round(foot) - j, if lit { edge } else { RELIC + near });
            }
        }
    }
    // Ash has blown against it.
    for i in -round(tall * 0.12)..=round(tall * 0.12) {
        let high = round(tall * 0.05 * (1. - (i as f64 / tall / 0.12).powi(2)));
        for j in 0..=high {
            stage.set(round(x) + i, round(foot) + 1 - j, ASH + 5 * near + if i > 0 { 1 } else { 2 });
        }
    }
}

const SKULL: [&str; 7] = [".####+.", "#####++", "#--#--+", "#--#--+", "+##-##.", ".#+#+..", ".-#-+.."];
/// Someone who sat down at the fire and stayed.
const REST: [&str; 9] = ["...##...", "..####..", ".######.", "..####..", "...##...", "..####..", ".##..##.", ".#....#.", ".#....#."];

/// Still pixels that something lights up, and how much.
type Light = Vec<(usize, f64)>;

struct Tongue {
    /// From the middle of the fire, and its size, both in its height.
    x: f64,
    wide: f64,
    tall: f64,
    beat: f64,
}

pub struct Bonfire {
    stage: Stage,
    high: Bank,
    sword: Vec<(i32, i32, u8)>,
    foot: (i32, i32),
    tall: f64,
    /// The sky about the sun: where, how far from it, and the angle.
    sun: Vec<(usize, f64, f64)>,
    disc: (i32, i32),
    /// Sky with no gap in the smoke, where no star is seen.
    smoke: Vec<usize>,
    r: f64,
    /// Ground that the fire lights, and embers in the ash.
    warm: Light,
    embers: Light,
    /// Haze over the far plain, twice as wide as the screen, from this row on.
    haze: Vec<f64>,
    first: usize,
    behind: Vec<Tongue>,
    before: Vec<Tongue>,
    /// How hot each pixel is of the box the fire is in: behind the sword, and before it.
    heat: [Vec<f64>; 2],
    floor: f64,
}

impl Bonfire {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        // What is in the middle keeps its shape on a narrow or a very wide screen.
        let unit = wide.min(floor * 1.72);
        let big = floor.min(wide * 1.15);
        let mid = |x: f64| wide * 0.5 + x * unit;
        let horizon = floor * 0.72;
        let mut stage = Stage::new(w, h, round(horizon), &KEYS, &PAINTS);
        let foot = (round(mid(0.)), round(floor * 0.9));
        let stand = foot.1 as f64;
        let tall = h as f64 * 0.54;

        let castle = |x: f64, y: f64| LOTHRIC.iter().any(|s| inside(s, x, 370. - y));
        far(&mut stage, castle, (800., 360.), (mid(-0.3) - big * 0.31, horizon + big * 0.01), big * 0.00078, CASTLE);
        let mut ruin = |n: usize, x: f64, size: f64, cell: u8| {
            far(&mut stage, |x, y| RUINS[n].iter().any(|s| inside(s, x, y)), (450., 440.), (x, horizon + big * 0.03), size * big, cell);
        };
        ruin(0, mid(0.3), 0.00062, CASTLE);
        ruin(2, mid(0.095), 0.00046, CASTLE);
        ruin(1, mid(0.385), 0.00078, TOWER);
        ruin(2, mid(0.205), 0.00076, TOWER);
        if wide > floor {
            // On a narrow screen it would hide the castle.
            ruin(0, mid(-0.58), 0.00062, TOWER);
        }
        // On a very wide screen they go on to both ends.
        for i in 0..round((wide / unit - 1.) / 0.24).max(0) * 2 {
            let n = i as f64;
            let side = if i % 2 == 0 { -0.72 } else { 0.56 };
            let x = side + f64::signum(side) * (i / 2) as f64 * 0.24;
            ruin(i as usize % 3, mid(x), 0.0005 + hash(n, 90.) * 0.0003, if hash(n, 91.) > 0.5 { TOWER } else { CASTLE });
        }

        // Dunes of ash, each nearer than the last, higher to the sides; the light comes from the right.
        let dunes = [(0., 0.012, 90., 0), (0.022, 0.02, 60., 0), (0.05, 0.03, 80., 1), (0.082, 0.026, 56., 1), (0.13, 0.03, 90., 2), (0.262, -0.05, 70., 2)];
        for (n, (down, rise, long, near)) in dunes.into_iter().enumerate() {
            let seed = n as f64 * 17. + 3.;
            let top = |x: f64| {
                let side = smooth(0.06, 0.55, ((x - mid(0.)) / unit).abs());
                horizon + (down - side * rise - (fractal(x / long / floor * 296., seed) - 0.5) * 0.07 * (0.35 + side)) * floor
            };
            let steep: Vec<f64> = (0..w * 2).map(|x| (top(x as f64 + 4.) - top(x as f64 - 4.)) / 5.).collect();
            let slope = |x: f64| steep[(x as usize).min(steep.len() - 1)];
            for x in 0..w {
                let px = x as f64;
                let start = top(px);
                for y in round(start).max(0)..h {
                    let down = (y as f64 - start) / floor;
                    // Ripples that the wind left, longer and wider apart the nearer they are.
                    let deep = (y as f64 - horizon) / floor + 0.03;
                    let ripple = noise((px - mid(0.)) / deep / floor * 0.8 + down * 30., y as f64 / deep / floor * 3.6 + seed) - 0.5;
                    let patch = fractal(px / 40. + seed, y as f64 / 9.) - 0.5;
                    let crest = (1. - down / 0.012).max(0.);
                    let v = 0.4 - slope(px + down * floor * 2.6) * (-down / 0.05).exp() + (down * 5.).min(0.28) + ripple * 0.42 + patch * 0.4 - crest * 0.28 + if n == 5 { 0.25 } else { 0. };
                    stage.set(x, y, ASH + near * 5 + shade(v, 5, x, y));
                }
            }
        }

        // The heap under the sword.
        let half = big * 0.2;
        let heap = |x: f64| {
            let k = ((x - foot.0 as f64) / half).abs().min(1.);
            stand + big * 0.052 * (1. - (1. - k * k).powi(2)) + (noise(x / 5., 4.) - 0.5) * big * 0.008
        };
        for x in round(mid(0.) - half)..=round(mid(0.) + half) {
            let u = (x as f64 - mid(0.)) / half;
            let start = round(heap(x as f64));
            let end = round(stand + big * (0.052 + 0.03 * (1. - u * u).max(0.).sqrt()));
            for y in start..=end {
                let down = (y - start) as f64 / big;
                let v = 0.44 - u * 0.34 + down * 6. + (fractal(x as f64 / 5., y as f64 / 3.) - 0.5) * 0.9;
                stage.set(x, y, ASH + 10 + shade(v, 5, x, y));
            }
        }

        // Bones in it.
        let k = big / 296.;
        for (x, y, long, lean) in [(-0.1, 0.05, 15., 0.3), (-0.06, 0.066, 18., -0.2), (0.085, 0.056, 17., -0.35), (0.045, 0.07, 13., 0.15),
            (-0.14, 0.064, 11., -0.5), (0.13, 0.07, 10., 0.5), (-0.03, 0.036, 10., 0.7), (0.05, 0.034, 9., -0.8)] {
            let long = long * k;
            for i in 0..=round(long) {
                let (px, py) = (round(mid(0.) + x * big) + i, round(stand + y * big + (i as f64 - long / 2.) * lean));
                let knob = i == 0 || i == round(long);
                stage.set(px, py + 1, BONE + 2);
                stage.set(px, py, BONE + (i as f64 > long * 0.7) as u8);
                if knob && k > 0.6 {
                    stage.set(px, py - 1, BONE);
                    stage.set(px, py + 1, BONE + 1);
                }
            }
        }
        for (x, y, s) in [(-0.085, 0.045, 1.), (0.115, 0.058, 1.15), (-0.015, 0.078, 1.)] {
            let s = (s * k).max(0.72);
            for j in 0..round(7. * s) {
                for i in 0..round(7. * s) {
                    let c = SKULL[(j as f64 / s) as usize].as_bytes()[(i as f64 / s) as usize];
                    let cell = match c { b'#' => BONE, b'+' => BONE + 1, b'-' => BONE + 2, _ => continue };
                    stage.set(round(mid(0.) + (x - 0.012) * big) + i, round(stand + y * big - 6. * s) + j, cell);
                }
            }
        }

        let mut relics = vec![];
        for (x, y, tall, lean, kind, near) in [
            (-0.16, 0.775, 0.06, 0.1, 0, 0), (0.135, 0.77, 0.055, -0.16, 0, 0), (0.2, 0.785, 0.065, 0.22, 1, 0), (-0.25, 0.79, 0.07, -0.2, 2, 0), (0.33, 0.775, 0.06, 0.05, 0, 0),
            (-0.21, 0.86, 0.13, 0.24, 0, 1), (0.255, 0.87, 0.14, -0.14, 1, 1), (-0.43, 0.845, 0.11, -0.3, 0, 1), (0.455, 0.85, 0.12, 0.26, 0, 1),
            (-0.33, 0.975, 0.25, -0.17, 1, 2), (0.365, 0.985, 0.23, 0.22, 0, 2), (-0.225, 0.965, 0.13, 0.4, 2, 2),
        ] {
            relics.push(Relic { x: mid(x), foot: floor * y, tall: tall * big, lean, kind, near });
        }
        for i in 0..round((wide / unit - 1.) * 14.).max(0) {
            let n = i as f64;
            let side = if i % 2 == 0 { -1. } else { 1. };
            let near = (hash(n, 95.) * 2.6) as u8;
            let deep = [0.775, 0.85, 0.96][near as usize] + hash(n, 96.) * 0.02;
            let tall = [0.06, 0.12, 0.2][near as usize] * (0.85 + hash(n, 97.) * 0.4);
            relics.push(Relic { x: mid(side * (0.52 + (i / 2) as f64 * 0.08)), foot: floor * deep, tall: tall * big, lean: (hash(n, 98.) - 0.5) * 0.7, kind: (hash(n, 99.) * 3.) as usize, near });
        }
        relics.sort_by(|a, b| a.foot.total_cmp(&b.foot));
        relics.iter().for_each(|r| relic(&mut stage, r));

        // The light of the fire on the ash: less with the distance, more where it is uneven, none behind a sword.
        let (mut warm, mut embers) = (vec![], vec![]);
        for y in round(horizon)..h {
            for x in 0..w {
                let (px, py) = (x as f64 - mid(0.), (y as f64 - stand - big * 0.02) * 3.4);
                let (away, i) = (px.hypot(py), (y * w + x) as usize);
                let cell = stage.back[i];
                if is_sky(&stage.back, i) || (CASTLE..RELIC).contains(&cell) {
                    continue;
                }
                let dark = relics.iter().any(|r| {
                    let (rx, ry) = (r.x - mid(0.), (r.foot - stand - big * 0.02) * 3.4);
                    let far = rx.hypot(ry);
                    let along = (px * rx + py * ry) / far;
                    along > far + 2. && along < far + r.tall * 2.4 && ((px * ry - py * rx) / far).abs() < r.tall * 0.03 * along / far + 0.4
                });
                let part = if (ASH..CASTLE).contains(&cell) { 1. - (cell - ASH) as f64 % 5. * 0.2 } else if cell < BONE { 0.8 } else { [0.9, 0.55, 0.1][(cell - BONE) as usize] };
                let v = (1. - away / big / 0.86).max(0.).powi(2) * part * if dark { 0.3 } else { 1. };
                let v = (v * 9. + dither(x, y)).floor() / 9.;
                if v > 0. {
                    warm.push((i, v));
                }
                let near = 1. - (px / big / 0.12).hypot((y as f64 - stand - big * 0.018) / big / 0.034);
                if near > 0. && cell < BONE && hash(x as f64, y as f64) < near * 0.5 {
                    embers.push((i, hash(y as f64, x as f64) * 9.));
                }
            }
        }

        let size = (SUNK - 95.) / tall;
        let mut cells = vec![];
        for y in 0..round(tall) {
            let half = round(220. / size);
            let top = 95. + y as f64 * size;
            let parts: Vec<_> = SWORD.iter().rev().filter(|(_, s)| s.iter().any(|p| p.1 >= top) && s.iter().any(|p| p.1 <= top + size)).collect();
            for x in -half..=half {
                let part = |x: f64, y: f64| parts.iter().find(|(_, shape)| inside(shape, 387. + x / WIDER, y)).map_or(0, |part| part.0);
                let cell = most((x as f64 - 0.5) * size, top, size, part);
                if cell != 0 {
                    cells.push((foot.0 + x, foot.1 + 3 - round(tall) + y, cell));
                }
            }
        }

        let disc = (round(mid(0.235)), round(floor * 0.3));
        let r = (big * 0.088).round();
        let mut sun = vec![];
        for y in 0..round(horizon) {
            for x in 0..w {
                let (i, j) = ((x - disc.0) as f64, (y - disc.1) as f64);
                let at = (y * w + x) as usize;
                if i.hypot(j) < r * 3.7 && is_sky(&stage.back, at) {
                    sun.push((at, i.hypot(j), j.atan2(i)));
                }
            }
        }

        let gap = |x: f64, y: f64| fractal(x / 50. + 60., y / 22.) > 0.57 && ((x - mid(0.)) / unit).abs() > 0.07 && y < horizon * 0.7;
        let smoke = (0..w * round(horizon)).filter(|i| !gap((i % w) as f64, (i / w) as f64)).map(|i| i as usize).collect();

        // The haze ends where it begins.
        let (first, rows) = (round(horizon - floor * 0.11), round(floor * 0.17));
        let row = wide * 2.;
        let mut haze = vec![];
        for y in 0..rows {
            let k = (y as f64 / rows as f64 * PI).sin();
            for x in 0..w * 2 {
                let f = |x: f64| fractal(x / 60. + 7., y as f64 / 9.);
                let v = mix(f(x as f64), f(x as f64 - row), smooth(row * 0.7, row, x as f64));
                haze.push(((v * 1.9 - 0.5).max(0.) * k * 6. + dither(x, y)).floor() / 6.);
            }
        }

        let tongue = |(x, wide, tall): (f64, f64, f64)| Tongue { x, wide, tall, beat: hash(x * 1000., 7.) * 40. };
        let behind = [(0.02, 0.2, 1.), (-0.17, 0.17, 0.8), (0.19, 0.16, 0.7), (-0.33, 0.12, 0.48), (0.34, 0.11, 0.4)].map(tongue).into();
        let before = [(-0.12, 0.14, 0.4), (0.1, 0.14, 0.34), (-0.26, 0.1, 0.24), (0.25, 0.11, 0.3), (0., 0.14, 0.22)].map(tongue).into();
        Bonfire {
            high: Bank::new(w, round(horizon), (96., 20.), 3.7, |v| 0.62 - 0.5 * smooth(0.1, 0.5, v)),
            sword: cells,
            foot,
            tall,
            sun,
            disc,
            smoke,
            r,
            warm,
            embers,
            haze,
            first: first as usize,
            behind,
            before,
            heat: [vec![], vec![]],
            floor: big,
            stage,
        }
    }

    /// The sun, that a black disc covers from dusk to dawn: `dark` is how far.
    fn sun(&mut self, dark: f64, low: f64) {
        let Stage { canvas, lut, now, .. } = &mut self.stage;
        let (now, r, wide) = (*now, self.r, canvas.width as usize);
        let halo = mix3(mix3([70., 66., 40.], [120., 70., 20.], low), [150., 52., 14.], dark);
        let disc = pack(mix3(mix3([255., 251., 226.], [255., 226., 150.], low), [255., 190., 90.], dark));
        let breath = 0.88 + 0.12 * (now * 0.5).sin();
        let (sx, sy) = ((1. - dark) * r * 2.4, (dark - 1.) * r * 1.3);
        let ring = smooth(0.9, 1., dark);
        for (i, d, angle) in &self.sun {
            let (x, y) = ((i % wide) as i32, (i / wide) as i32);
            let v = (1. - (d - r).max(0.) / r / 3.).max(0.).powi(2) * breath;
            let v = (v * 8. + dither(x, y)).floor() / 8.;
            if v > 0. {
                canvas.add(*i, halo.map(|c| c * v));
            }
            if *d <= r {
                canvas.pixels[*i] = disc;
            }
            let black = ((x - self.disc.0) as f64 - sx).hypot((y - self.disc.1) as f64 - sy);
            if dark > 0. && *d <= r + 0.5 && black <= r {
                canvas.pixels[*i] = pack([5., 3., 4.]);
            }
            if ring > 0. && *d > r - 1. && *d < r * 1.4 {
                // Fire licks out of the ring, here and there.
                let lick = noise(angle.cos() * 3. + now * 0.13 + 9., angle.sin() * 3. + 9. - now * 0.09);
                let out = (d - r) / r - (lick - 0.42).max(0.) * 0.34 * breath;
                let cell = if *d < r + 0.6 { 3 } else if *d < r + 1.6 { 2 } else if out < 0.02 { 1 } else if out < 0.06 { 0 } else { continue };
                if ring > dither(x, y) {
                    canvas.pixels[*i] = lut[(FIRE + cell) as usize];
                }
            }
        }
    }

    /// Tongues of fire, as one: the hotter, the further in.
    fn fire(&mut self, front: bool, power: f64) {
        let Stage { canvas, lut, now, .. } = &mut self.stage;
        let now = *now;
        let tall = self.floor * 0.21 * power;
        let (half, high) = (round(tall * 0.75), round(tall * 1.5));
        let wide = half * 2 + 1;
        let hot = &mut self.heat[front as usize];
        hot.clear();
        hot.resize((wide * (high + 1)) as usize, 0.);
        let mut warm = |x: f64, j: i32, heat: f64| {
            let i = round(x) + half;
            if (0..wide).contains(&i) && (0..=high).contains(&j) {
                // Tongues that meet are hotter, and one.
                let at = &mut hot[(j * wide + i) as usize];
                *at = 1. - (1. - *at) * (1. - heat);
            }
        };
        for Tongue { x, wide, tall: size, beat } in if front { &self.before } else { &self.behind } {
            let long = tall * size * (0.72 + 0.5 * noise(now * 1.7, *beat));
            let bend = |up: f64| ((up / tall * 7. - now * 5.5 + beat).sin() * 0.085 + (up / tall * 3. - now * 2.3 + beat * 2.).sin() * 0.06) * tall * (up / tall).min(1.);
            for j in 0..=round(long) {
                let k = j as f64 / long;
                let thick = (wide * tall * (1. - k).powf(0.9) * (0.7 + 1.7 * k * (1. - k)) * (0.6 + k * 4.).min(1.)).max(0.5);
                let middle = x * tall * (1. - 0.3 * k) + bend(j as f64);
                for i in round(-thick)..=round(thick) {
                    let d = (i as f64 / thick).abs().min(1.);
                    warm(middle + i as f64, j, 0.05 + (1. - d * d) * (1. - k * 0.75) * 0.95);
                }
            }
            // Its tip breaks off and goes up.
            let t = (now * (0.8 + hash(*beat, 3.) * 0.4) + beat) % 1.;
            let (up, r) = (long * (0.8 + t * 0.62), (1. - t) * tall * 0.05 * (size + 0.4));
            for j in -round(r * 1.8)..=round(r * 1.8) {
                for i in -round(r)..=round(r) {
                    let d = (i as f64 / r).hypot(j as f64 / r / 1.8);
                    if d <= 1. {
                        warm(x * tall * 0.55 + bend(up) + i as f64, round(up) + j, 0.05 + (1. - d) * 0.5 * (1. - t));
                    }
                }
            }
        }
        for (n, near) in self.heat[front as usize].iter().enumerate() {
            // What is before the sword has no rim but on the sword.
            if *near <= if front { 0.16 } else { 0. } {
                continue;
            }
            let heat = if front { 1. - (1. - near) * (1. - self.heat[0][n]) } else { *near };
            let (i, j) = (n as i32 % wide - half, n as i32 / wide);
            let cell = if heat > 0.94 { 3 } else if heat > 0.64 { 2 } else if heat > 0.27 { 1 } else { 0 };
            // It stands on the heap, that falls away to both sides, and on what lies there.
            let base = self.foot.1 as f64 + self.floor * (0.012 + (i as f64 / self.floor * 8.).powi(2) * 0.02 - noise(i as f64 / 2.6 + 40., 3.) * 0.016);
            canvas.put((self.foot.0 + i) as f64, base - j as f64, lut[(FIRE + cell) as usize]);
        }
    }
}

impl Scene for Bonfire {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        let (now, lamps, night) = (self.stage.now, self.stage.lamps, self.stage.night);
        let (wide, floor, stand) = (self.stage.canvas.width as f64, self.floor, self.foot.1 as f64);
        let x = self.foot.0 as f64;
        if night > 0. {
            for i in &self.smoke {
                self.stage.canvas.pixels[*i] = self.stage.lut[self.stage.back[*i] as usize];
            }
        }
        self.high.draw(&mut self.stage, 0.8);
        let dark = 1. - smooth(5., 6.8, h) + smooth(18.4, 19.6, h);
        let low = 1. - smooth(6.5, 9.5, h) + smooth(15., 18., h);
        self.sun(dark, low);

        let Stage { canvas, lut, .. } = &mut self.stage;
        let fog = mix3([24., 22., 13.], [22., 10., 7.], night);
        let (w, shift) = (canvas.width as usize, (now * 2.4) as usize % (canvas.width as usize * 2));
        for (y, line) in self.haze.chunks_exact(w * 2).enumerate() {
            for (x, v) in line[shift..].iter().chain(line).take(w).enumerate() {
                if *v > 0. {
                    canvas.add((self.first + y) * w + x, fog.map(|c| c * v));
                }
            }
        }

        // The fire: its light on the land and in the air, then what is behind the sword, the sword, and what is before it.
        let flicker = 0.86 + 0.14 * noise(now * 2.6, 5.);
        let power = mix(0.14, 1., lamps) * flicker;
        for (i, v) in &self.warm {
            canvas.add(*i, [220. * v * power, 92. * v * power, 24. * v * power]);
        }
        for (i, beat) in &self.embers {
            let on = 0.5 + 0.5 * (now * 0.8 + beat).sin();
            canvas.pixels[*i] = lut[(EMBER + (on * 2.99) as u8) as usize];
        }
        canvas.glow(x, stand - floor * 0.09, round(floor * 0.33), [140., 54., 15.], (0.1 + 0.42 * lamps) * flicker);
        let size = mix(0.55, 1., lamps);
        self.fire(false, size);
        let Stage { canvas, lut, .. } = &mut self.stage;
        for (x, y, cell) in &self.sword {
            canvas.put(*x as f64, *y as f64, lut[*cell as usize]);
            if *cell >= EMBER && *cell < FIRE {
                // The heat goes up through the folds.
                let v = 26. * ((*y as f64 / self.tall) * 14. + now * 1.4).sin() - 8.;
                canvas.add((y * canvas.width + x) as usize, [v, v * 0.6, v * 0.2]);
            }
        }
        self.fire(true, size);

        let Stage { canvas, lut, .. } = &mut self.stage;
        // Sparks go up from it.
        for i in 0..round(mix(9., 22., lamps)) {
            let n = i as f64;
            let life = (now * (0.13 + hash(n, 31.) * 0.12) + hash(n, 30.)) % 1.;
            let (px, py) = (x + (hash(n, 32.) - 0.5) * floor * (0.14 + life * 0.3) + (now * 1.3 + n * 2.).sin() * life * floor * 0.03, stand - floor * (0.06 + life * (0.35 + hash(n, 33.) * 0.4)));
            let cell = if life < 0.35 { 2 } else if life < 0.7 { 1 } else { 0 };
            if life < 0.6 + hash(n, 34.) * 0.4 {
                canvas.put(px, py, lut[(EMBER + 1 + cell - (cell > 1) as u8) as usize]);
            }
        }
        // Ash comes down, slowly, all over the land.
        let flakes = round(wide * 0.13);
        let deep = canvas.height as f64;
        for i in 0..flakes {
            let n = i as f64;
            let near = hash(n, 41.);
            let life = (now * (0.016 + near * 0.022) + hash(n, 40.)) % 1.;
            let px = (hash(n, 42.) * wide + life * floor * 0.3 + (now * 0.5 + n).sin() * floor * 0.012) % wide;
            // None on the sun or in the fire, where it would be a hole.
            if (px - self.disc.0 as f64).hypot(life * deep - self.disc.1 as f64) < self.r + 3. || (px - x).hypot(life * deep - stand + floor * 0.06) < floor * 0.12 {
                continue;
            }
            canvas.put(px, life * deep, lut[(FLAKE + (near < 0.6) as u8) as usize]);
            if near > 0.85 {
                canvas.put(px + 1., life * deep, lut[FLAKE as usize]);
            }
        }

        // A hollow sits by the fire. Now and then the head lifts, as if it heard something.
        let k = (floor / 150.).clamp(1.6, 2.6);
        let (px, py) = (x - floor * 0.24, stand - floor * 0.04);
        let lift = if now % 17. > 14. { -k } else { 0. };
        let ash = lut[(BONE + 1) as usize];
        let bone = lut[BONE as usize];
        for (j, row) in REST.iter().enumerate() {
            for (i, c) in row.bytes().enumerate() {
                if c != b'#' {
                    continue;
                }
                let colour = if j < 4 { bone } else { ash };
                for a in 0..round(k) {
                    for b in 0..round(k) {
                        canvas.put(px + i as f64 * k + a as f64, py + j as f64 * k + b as f64 + if j < 4 { lift } else { 0. }, colour);
                    }
                }
            }
        }
    }
}
