//! Lisbon: a yellow tram climbs past a miradouro, over the roofs, the castle and the bridge on the Tagus.

use crate::art::*;
use crate::stage::*;

const NIGHT: Key = Key {
    hour: 0., sky: [0x070c24, 0x0c1534, 0x142248, 0x20335e, 0x3a4a74], far: 0x26365e, near: 0x080a18,
    cloud: [0x141e40, 0x26345e], light: [0.27, 0.32, 0.52],
};
const NOON: Key = Key {
    hour: 9.5, sky: [0x1f6cc0, 0x3c8cd8, 0x68b0e8, 0x9cd0f0, 0xd4ecf4], far: 0xa4c8dc, near: 0x20283c,
    cloud: [0xbcd8ec, 0xffffff], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key {
        hour: 7., sky: [0x4a68ac, 0x8484bc, 0xd09cb4, 0xf8bca0, 0xffe0b0], far: 0xc49cb0, near: 0x2c2440,
        cloud: [0xa888b0, 0xffd0b0], light: [0.96, 0.8, 0.78],
    },
    NOON,
    Key { hour: 15.5, ..NOON },
    Key {
        hour: 18.2, sky: [0x3c5c9c, 0x8c7ca4, 0xe49c80, 0xfcb864, 0xffdc8c], far: 0xd89c80, near: 0x2c1c30,
        cloud: [0xa8748c, 0xffc488], light: [1.06, 0.82, 0.62],
    },
    Key {
        hour: 19.8, sky: [0x201f50, 0x40306c, 0x844478, 0xcc6068, 0xf49860], far: 0x74507c, near: 0x181230,
        cloud: [0x48305c, 0xb05c70], light: [0.6, 0.48, 0.62],
    },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];

/// Houses of the hills: white, cream, pink, ochre and blue tiles, each with its shade; then roofs and glass.
const TOWN_COLOURS: [u32; 14] = [
    0xfaf4e6, 0xc0bccc, 0xf6e0a8, 0xc4a488, 0xf0b4a4, 0xb47c88, 0xe8b854, 0xac7c4c, 0xa8c8dc, 0x7090b0, 0xe87c50, 0xc85838, 0x8c3c34, 0x4c5468,
];
const OWN: usize = 73;
const PAINTS: [Paint; OWN + 42] = {
    let mut all = [const { Paint::Depth(0.) }; OWN + 42];
    let own: [Paint; OWN] = [
        // Hills over the river, and the river.
        Paint::Lit(0x7c9c84, 0.62), Paint::Lit(0x5c8474, 0.5), Paint::Lit(0xc8c4b8, 0.4),
        Paint::Lit(0x3c84b8, 0.12), Paint::Lit(0x4c98c4, 0.2), Paint::Lit(0x68acd0, 0.3), Paint::Lit(0x94c8dc, 0.45),
        // The bridge, and Christ the King.
        Paint::Lit(0xd8462c, 0.12), Paint::Lit(0x9c3430, 0.14), Paint::Lit(0xd86048, 0.32),
        Paint::Lamp(0xf0e4cc, 0xf8dca0), Paint::Lamp(0xa89c98, 0xa8845c),
        // The castle, by night in its floodlights.
        Paint::Lamp(0xf0cc94, 0xf0b464), Paint::Lamp(0xd0a470, 0xc48444), Paint::Lamp(0x94705c, 0x7c4c3c), Paint::Lit(0x5c4444, 0.1),
        // Leaves far off, and near.
        Paint::Lit(0x7ca058, 0.16), Paint::Lit(0x4c7c4c, 0.14), Paint::Lit(0x2c5844, 0.12), Paint::Lit(0x1c3c3a, 0.1),
        // Jacaranda, and bougainvillea.
        Paint::Lit(0xc8a8f8, 0.), Paint::Lit(0x9c78e0, 0.), Paint::Lit(0x6c4cb0, 0.), Paint::Lit(0x443078, 0.),
        Paint::Lit(0xff70b4, 0.), Paint::Lit(0xdc3890, 0.), Paint::Lit(0x902468, 0.), Paint::Lit(0x5a3c34, 0.), Paint::Lit(0x38282c, 0.),
        // Limestone, from light to dark.
        Paint::Lit(0xfcf0d8, 0.), Paint::Lit(0xdcccb4, 0.), Paint::Lit(0xb0a094, 0.), Paint::Lit(0x786c70, 0.),
        // Cobbles, from light to dark, and the rails.
        Paint::Lit(0x9490a0, 0.), Paint::Lit(0x767488, 0.), Paint::Lit(0x5e5c72, 0.), Paint::Lit(0x444458, 0.), Paint::Lit(0xdce4ec, 0.),
        // Tiles on the near house: white, blue and dark blue. Then a pink wall and its shade.
        Paint::Lit(0xe8f0f4, 0.), Paint::Lit(0x94bcdc, 0.), Paint::Lit(0x4478b8, 0.), Paint::Lit(0xf4a894, 0.), Paint::Lit(0xcc7c74, 0.),
        // Shutters, iron, glass, red clay.
        Paint::Lit(0x3c8464, 0.), Paint::Lit(0x24584c, 0.), Paint::Lit(0x1c2430, 0.), Paint::Lit(0x587890, 0.), Paint::Lit(0x34485c, 0.),
        Paint::Lit(0xf08450, 0.), Paint::Lit(0xc85434, 0.), Paint::Lit(0x84342c, 0.),
        // The tram: yellow, white, wood, roof, wine red, iron, glass, lamp and board. By night it is lit from the street.
        Paint::Lamp(0xffcc28, 0xdc9c30), Paint::Lamp(0xf0ac18, 0xb8782c), Paint::Lamp(0xc88018, 0x845028),
        Paint::Lamp(0xfffaea, 0xd0bca0), Paint::Lamp(0xdcd0bc, 0x988480), Paint::Lamp(0x9c5828, 0x70401c),
        Paint::Lamp(0xd0c4a8, 0x686478), Paint::Lamp(0xa4987c, 0x4c4a60), Paint::Lamp(0x746a5c, 0x343448),
        Paint::Lamp(0x7c2428, 0x4c1c2c), Paint::Lamp(0x2c2024, 0x141220),
        Paint::Lamp(0x2c3844, 0xffd078), Paint::Lamp(0x90b8c4, 0xffecac), Paint::Lamp(0x4c4844, 0x905c34),
        Paint::Lamp(0xfff4cc, 0xffffe4), Paint::Lamp(0x20242c, 0x58482c),
        // Washing: white, blue, red and yellow. A lantern.
        Paint::Lit(0xffffff, 0.), Paint::Lit(0x4c90d0, 0.), Paint::Lit(0xe05048, 0.), Paint::Lit(0xf8d060, 0.),
        Paint::Lamp(0xe8ecdc, 0xffe49c), Paint::Lit(0xf4a040, 0.05),
    ];
    let mut i = 0;
    while i < OWN {
        if let Paint::Lit(c, haze) = own[i] {
            all[i] = Paint::Lit(c, haze);
        } else if let Paint::Lamp(day, on) = own[i] {
            all[i] = Paint::Lamp(day, on);
        }
        i += 1;
    }
    // The same houses three times, the far ones in more haze.
    while i < OWN + 42 {
        all[i] = Paint::Lit(TOWN_COLOURS[(i - OWN) % 14], [0.34, 0.18, 0.05][(i - OWN) / 14]);
        i += 1;
    }
    all
};
const FAR: u8 = PAINT;
const WATER: u8 = PAINT + 3;
const BRIDGE: u8 = PAINT + 7;
const CHRIST: u8 = PAINT + 10;
const CASTLE: u8 = PAINT + 12;
const LEAF: u8 = PAINT + 16;
const JACARANDA: u8 = PAINT + 20;
const BLOOM: u8 = PAINT + 24;
const BARK: u8 = PAINT + 27;
const STONE: u8 = PAINT + 29;
const COBBLE: u8 = PAINT + 33;
const RAIL: u8 = PAINT + 37;
const TILE: u8 = PAINT + 38;
const PINK: u8 = PAINT + 41;
const SHUTTER: u8 = PAINT + 43;
const IRON: u8 = PAINT + 45;
const GLASS: u8 = PAINT + 46;
const CLAY: u8 = PAINT + 48;
const YELLOW: u8 = PAINT + 51;
const WHITE: u8 = PAINT + 54;
const WOOD: u8 = PAINT + 56;
const ROOF: u8 = PAINT + 57;
const WINE: u8 = PAINT + 60;
const UNDER: u8 = PAINT + 61;
const PANE: u8 = PAINT + 62;
const RIDER: u8 = PAINT + 64;
const HEAD: u8 = PAINT + 65;
const BOARD: u8 = PAINT + 66;
const CLOTH: u8 = PAINT + 67;
const LAMP: u8 = PAINT + 71;
const FERRY: u8 = PAINT + 72;
const TOWN: u8 = PAINT + OWN as u8;

/// The tram is measured from a picture of a Remodelado, seen from its front corner: 615 wide, and up from the rail at 0.
const LONG: f64 = 615.;
const WIRE: f64 = 462.;
const HEADLIGHT: (f64, f64) = (524., 107.);

fn tram(x: f64, y: f64) -> u8 {
    let within = |a: f64, b: f64, c: f64, d: f64| (a..b).contains(&x) && (c..d).contains(&y);
    let round_at = |cx: f64, cy: f64, r: f64| (x - cx).hypot(y - cy) < r;
    // The pantograph: its frame, and the two arms that fold up to the wire.
    if y > 380. && x < 380. {
        let arm = |ax: f64, ay: f64, bx: f64, by: f64| (ay..by).contains(&y) && (x - mix(ax, bx, (y - ay) / (by - ay))).abs() < 6.5;
        return match () {
            _ if within(205., 285., 452., 460.) || within(170., 325., 388., 396.) => UNDER,
            _ if arm(185., 394., 285., 424.) || arm(305., 394., 205., 424.) => UNDER,
            _ if y >= 424. && (arm(285., 424., 225., 454.) || arm(205., 424., 265., 454.)) => UNDER,
            _ if within(322., 380., 380., 402.) => ROOF + 1,
            _ => 0,
        };
    }
    // The board over the driver, that says nothing here.
    if y > 372. && within(392., 575., 372., 424.) {
        return if within(400., 566., 381., 414.) { BOARD } else { ROOF + 1 };
    }
    // The roof comes down in a curve at both ends.
    if y >= 334. {
        let end = clamp((x + 4.) / 60.).min(clamp((LONG + 4. - x) / 90.));
        let top = 334. + 48. * (1. - (1. - end).powi(2)).sqrt();
        return if y > top || !(-4. ..LONG + 4.).contains(&x) { 0 } else if y > top - 13. { ROOF } else if y > 350. { ROOF + 1 } else { ROOF + 2 };
    }
    if !(0. ..LONG).contains(&x) {
        return 0;
    }
    if y >= 326. {
        return WINE;
    }
    let front = x >= 392.;
    if y < 38. {
        // The slats that keep people from the wheels, the step under the door, and the wheels.
        let slope = (38. - y) * 0.3;
        return match () {
            _ if within(445. - slope, 590. + slope, 0., 34.) => if y % 11. < 6. { WINE } else { UNDER },
            _ if within(318., 400., 12., 40.) => WINE,
            _ if round_at(95., 30., 30.) || round_at(250., 30., 30.) || within(60., 330., 24., 40.) => UNDER,
            _ => 0,
        };
    }
    if y < 60. {
        return if front { WINE } else if (30. ..392.).contains(&x) { UNDER } else { 0 };
    }
    if (322. ..392.).contains(&x) {
        // The door: two leaves, glass above, and yellow with a narrow pane below.
        let leaf = (x - 322.) % 35.;
        return match () {
            _ if y > 296. => WHITE,
            _ if !(5. ..30.).contains(&leaf) => if y > 172. { WHITE + 1 } else { YELLOW + 2 },
            _ if y > 180. => PANE,
            _ if (11. ..24.).contains(&leaf) && (80. ..166.).contains(&y) => PANE,
            _ => YELLOW + 1,
        };
    }
    if front {
        if round_at(HEADLIGHT.0, HEADLIGHT.1, 13.) {
            return HEAD;
        }
        if round_at(HEADLIGHT.0, HEADLIGHT.1, 21.) || round_at(456., 78., 8.) || round_at(592., 80., 7.) {
            return WINE;
        }
        for (a, b) in [(400., 474.), (484., 560.), (569., 606.)] {
            if within(a, b, 176., 306.) {
                // Wood round the glass, light on it, and who drives.
                let driver = (a == 484.) && (round_at(524., 246., 13.) || within(506., 546., 184., 234.));
                return match () {
                    _ if !within(a + 8., b - 8., 185., 298.) => WOOD,
                    _ if driver => RIDER,
                    _ if y - (x - a) * 0.9 > 236. => PANE + 1,
                    _ => PANE,
                };
            }
        }
        return match () {
            _ if y > 182. => if x > 600. { WHITE + 1 } else { WHITE },
            _ if y > 174. => WINE,
            _ if x > 596. => YELLOW + 2,
            _ => YELLOW,
        };
    }
    // The side: six windows, and boards under them.
    let (i, part) = (((x - 20.) / 45.).floor(), (x - 20.).rem_euclid(45.));
    if y > 172. {
        if !(0. ..6.).contains(&i) || !(4. ..41.).contains(&part) || !(180. ..290.).contains(&y) {
            return if y > 302. { WHITE } else { WHITE + 1 };
        }
        let sits = hash(i, 7.) > 0.35 && (round_at(20. + i * 45. + 24., 222., 11.) || y < 210. && (part - 24.).abs() < 15.);
        return if sits { RIDER } else if y > 262. && part < 34. { PANE + 1 } else { PANE };
    }
    if y > 164. { WINE } else if y < 74. || (112. ..118.).contains(&y) { YELLOW + 2 } else { YELLOW + 1 }
}

struct Window {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    /// How late they are up.
    who: f64,
    light: u32,
    /// The glass, that nothing may be built in front of.
    cell: u8,
}

struct Cloth {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    cell: u8,
}

pub struct Lisbon {
    stage: Stage,
    clouds: Bank,
    windows: Vec<Window>,
    washing: Vec<Cloth>,
    /// The tram on its way down, and on its way up, by pixels from the rail under its middle.
    trams: [Vec<(i32, i32, u8)>; 2],
    /// How big one of its measures is.
    unit: f64,
    street: Street,
    /// Lanterns near, and lamps in the streets below.
    lanterns: Vec<(i32, i32)>,
    lamps: Vec<(i32, i32)>,
    /// The river: where it glitters, and when.
    water: Vec<(i32, i32, f64)>,
    bridge: Bridge,
    castle: (f64, f64, f64),
    christ: (f64, f64),
}

/// The rail that the tram's near wheels are on.
#[derive(Clone, Copy)]
struct Street {
    middle: f64,
    y: f64,
    steep: f64,
}

impl Street {
    fn at(&self, x: f64) -> f64 {
        self.y - (x - self.middle) * self.steep
    }
}

/// The two towers, the water under them, and how big a metre is.
#[derive(Clone, Copy)]
struct Bridge {
    south: f64,
    north: f64,
    water: f64,
    metre: f64,
}

impl Bridge {
    const DECK: f64 = 70.;
    const TOP: f64 = 190.5;

    /// How far the cable is above the water, in metres.
    fn cable(&self, x: f64) -> f64 {
        let span = self.north - self.south;
        let part = (x - self.south) / span;
        if (0. ..=1.).contains(&part) {
            return mix(Self::DECK + 16., Self::TOP, (part * 2. - 1.).powi(2));
        }
        // To each side the cable runs 483 m, to the main span's 1013.
        let out = if part < 0. { -part } else { part - 1. } / (483. / 1013.);
        mix(Self::TOP, Self::DECK, out) - 26. * (out * (1. - out)).max(0.) * 2.
    }
    fn ends(&self) -> (f64, f64) {
        let side = (self.north - self.south) * 483. / 1013.;
        (self.south - side, self.north + side)
    }
}

/// A round of leaves: light on its upper left, dark below.
fn crown(stage: &mut Stage, x: f64, y: f64, rx: f64, ry: f64, cell: u8) {
    for j in round(-ry)..=round(ry) {
        for i in round(-rx)..=round(rx) {
            let (px, py) = (round(x) + i, round(y) + j);
            let (u, v) = (i as f64 / rx, j as f64 / ry);
            let clump = noise(px as f64 / 3.2, py as f64 / 2.4);
            if u.hypot(v) < 0.72 + clump * 0.42 {
                let shade = 1.7 + v * 1.2 + u * 0.5 - (clump - 0.5) * 2.2 + (dither(px, py) - 0.5) * 0.7;
                stage.set(px, py, cell + shade.floor().clamp(0., 3.) as u8);
            }
        }
    }
}

/// A house on the hill. `near` goes from 0 to 2.
fn house(stage: &mut Stage, windows: &mut Vec<Window>, (x, foot, wide, tall): (i32, i32, i32, i32), near: u8, n: f64) {
    let first = TOWN + near * 14;
    let kind = [0, 0, 0, 0, 0, 1, 1, 2, 3, 4][(hash(n, 40.) * 10.) as usize];
    let wall = first + kind * 2;
    let (roof, glass) = (first + 10, first + 13);
    let side = wide / 5;
    let top = foot - tall;
    stage.rect(x, top, wide - side, tall, wall);
    stage.rect(x + wide - side, top, side, tall, wall + 1);
    stage.rect(x, top, wide, 1, wall + 1);
    // Red clay, in courses, with light on the side to the left.
    let rise = (wide as f64 * 0.24).clamp(2., 9.) as i32;
    for j in 0..rise {
        for i in x - 1 + j..=x + wide - j {
            let shaded = i > x + wide - side - j / 2;
            let shade = if shaded || j == 0 { 2 } else if near > 0 && i % 3 == 0 { 1 } else if j == rise - 1 { 0 } else { (hash(i as f64 / 3., (top - j) as f64) > 0.62) as u8 };
            stage.set(i, top - j, roof + shade);
        }
    }
    if hash(n, 41.) > 0.45 {
        let cx = x + 2 + (hash(n, 42.) * (wide - 5).max(1) as f64) as i32;
        stage.rect(cx, top - rise - 1, 1 + near as i32, rise.min(4), wall);
        stage.rect(cx, top - rise - 2, 1 + near as i32, 1, roof + 2);
    }
    let (w, h, across, down) = [(1, 2, 3, 4), (2, 3, 5, 6), (3, 5, 7, 9)][near as usize];
    for wy in (top + 2 + near as i32 / 2..foot - h).step_by(down) {
        for wx in (x + 1 + near as i32..=x + wide - side - w - 1).step_by(across) {
            if near == 2 {
                // Stone round the window, and a sill.
                stage.rect(wx - 1, wy - 1, w + 2, h + 2, first + if kind == 0 { 3 } else { 0 });
            }
            stage.rect(wx, wy, w, h, glass);
            let who = hash(wx as f64 * 3.1, wy as f64 * 1.7 + n);
            let light = [0xffd884, 0xffc060, 0xfff0c0, 0xffa858][(hash(wx as f64, wy as f64) * 4.) as usize];
            windows.push(Window { x: wx, y: wy, w, h, who, light, cell: glass });
        }
    }
}

/// A house on the street itself, from `left` to `right`, a metre being `m`: tiles or a pink wall, and iron balconies.
fn facade(stage: &mut Stage, windows: &mut Vec<Window>, washing: &mut Vec<Cloth>, (left, right): (i32, i32), ground: impl Fn(f64) -> f64, m: f64, storeys: i32) {
    let tiled = storeys == 3;
    let px = |v: f64| round(v * m).max(1);
    let mid = (left + right) as f64 / 2.;
    let base = round(ground(mid));
    let storey = px(3.);
    let top = base - storey * storeys;
    for x in left..right {
        let foot = round(ground(x as f64));
        for y in top..foot {
            // Tiles in fours, a ring where they meet.
            let (u, v) = (((x - left).rem_euclid(8) as f64 - 3.5).abs(), ((y - top).rem_euclid(8) as f64 - 3.5).abs());
            let ring = u + v;
            let cell = if tiled {
                if !(1.5..=6.5).contains(&ring) { TILE + 2 } else if (2.5..4.5).contains(&ring) { TILE + 1 } else { TILE }
            } else {
                PINK + (noise(x as f64 / 9., y as f64 / 6.) + dither(x, y) * 0.1 > 0.93) as u8
            };
            stage.set(x, y, cell);
        }
        // A foot of stone.
        stage.rect(x, foot - px(0.55), 1, px(0.55), STONE + 2);
        stage.set(x, foot - px(0.55), STONE + 1);
    }
    let edge = px(0.28);
    for y in top..base + px(0.5) {
        let long = edge + if (y - top) / px(0.45) % 2 == 0 { px(0.14) } else { 0 };
        for x in [right - long, left].into_iter().take(if left > 0 { 2 } else { 1 }) {
            for i in 0..long {
                if ((y) as f64) < ground((x + i) as f64) {
                    stage.set(x + i, y, if (y - top) % px(0.45) == 0 { STONE + 2 } else { STONE + (i == long - 1) as u8 });
                }
            }
        }
    }
    // The eaves, and the roof over them.
    for j in 0..px(1.1) {
        for x in left - px(0.3)..right + px(0.3) - j / 2 {
            let shade = if j < 2 || (x + j / 3) % 4 == 0 { 2 } else { (x % 4 == 2 || j % 5 == 0) as u8 };
            stage.set(x, top - j, CLAY + shade);
        }
    }
    stage.rect(left, top + 1, right - left, px(0.16), STONE);
    stage.rect(left, top + 1 + px(0.16), right - left, 1, STONE + 3);

    let bays = (((right - left) as f64 / m / 2.1) as i32).max(1);
    let step = (right - left) as f64 / bays as f64;
    for s in 0..storeys {
        let street = s == storeys - 1;
        let floor = top + storey * (s + 1);
        for b in 0..bays {
            let cx = round(left as f64 + (b as f64 + 0.5) * step);
            let (half, tall, frame) = (px(0.46), px(2.), px(0.12));
            let y = floor - tall - if street { px(0.1) } else { 0 };
            let door = street && b % 2 == 1;
            let bottom = if street { y + px(1.3) } else { floor };
            let foot = if door { round(ground(cx as f64)) } else if street { bottom + frame } else { floor };
            stage.rect(cx - half - frame, y - frame, (half + frame) * 2 + 1, foot - y + frame, STONE);
            stage.rect(cx + half + frame, y - frame, 1, foot - y + frame, STONE + 2);
            if door {
                // The door on the street.
                stage.rect(cx - half, y, half * 2 + 1, foot - y, SHUTTER);
                stage.rect(cx, y, 1, foot - y, SHUTTER + 1);
                for (dy, tall) in [(0.25, 0.7), (1.15, 0.6)] {
                    stage.rect(cx - half + 2, y + px(dy), half - 3, px(tall), SHUTTER + 1);
                    stage.rect(cx + 2, y + px(dy), half - 3, px(tall), SHUTTER + 1);
                }
                continue;
            }
            stage.rect(cx - half, y, half * 2 + 1, bottom - y, GLASS + 1);
            for j in 0..bottom - y {
                // Shutters, folded back, and the bars of the window.
                let slat = SHUTTER + (j % 2) as u8;
                stage.rect(cx - half, y + j, px(0.16), 1, slat);
                stage.rect(cx + half + 1 - px(0.16), y + j, px(0.16), 1, slat);
            }
            let inner = half - px(0.16);
            for (x, w) in [(cx - inner, inner), (cx + 1, inner)] {
                for wy in (y + 1..bottom - 2).step_by(px(0.5) as usize + 1) {
                    let h = px(0.5).min(bottom - 1 - wy);
                    stage.rect(x, wy, w, h, GLASS);
                    windows.push(Window { x, y: wy, w, h, who: hash(b as f64 + 3., s as f64 + tiled as i32 as f64), light: 0xffcc74, cell: GLASS });
                }
            }
            if street {
                continue;
            }
            // The balcony, its iron and its flowers.
            let (out, high) = (half + px(0.34), px(0.85));
            stage.rect(cx - out, floor, out * 2 + 1, px(0.1), STONE);
            stage.rect(cx - out, floor + px(0.1), out * 2 + 1, 1, STONE + 3);
            for x in cx - out..=cx + out {
                if (x - cx + out) % 3 == 0 || x == cx + out {
                    stage.rect(x, floor - high, 1, high, IRON);
                }
            }
            stage.rect(cx - out, floor - high, out * 2 + 1, 1, IRON);
            stage.rect(cx - out, floor - 2, out * 2 + 1, 1, IRON);
            for i in 0..out * 2 {
                let v = hash((i / 2) as f64, (s * 7 + b) as f64);
                if v > 0.45 {
                    stage.rect(cx - out + i, floor - high - (v * 3.) as i32, 1, 2 + (v * 3.) as i32, if v > 0.72 { BLOOM + (i % 2) as u8 } else { LEAF + 1 });
                }
            }
            // The washing hangs under it.
            if s + b != 1 || !tiled {
                continue;
            }
            stage.rect(cx - out, floor + px(0.28), out * 2 + 1, 1, IRON);
            let mut x = cx - out + 1;
            for i in 0..5 {
                let w = px(0.3 + hash(i as f64, 60. + s as f64) * 0.24);
                if x + w > cx + out {
                    break;
                }
                let h = px(0.5 + hash(i as f64, 61. + s as f64) * 0.4);
                washing.push(Cloth { x, y: floor + px(0.28) + 1, w, h, cell: CLOTH + ((i + s * 2) % 4) as u8 });
                x += w + 1;
            }
        }
        if s > 0 {
            for x in left..right - edge {
                let y = top + storey * s + px(0.1);
                if (TILE..=PINK + 1).contains(&stage.back[(y * stage.canvas.width + x.max(0)) as usize]) {
                    stage.set(x, y, STONE + 1);
                }
            }
        }
    }
}

impl Lisbon {
    pub fn new(w: i32, h: i32) -> Self {
        let (wide, floor, cx) = (w as f64, (h - LIFT) as f64, w as f64 / 2.);
        // The view is laid out on 494 by 294, with its middle at 247.
        let v = (wide / 494.).min(floor / 294.).max(0.58);
        let at = |x: f64| cx + (x - 247.) * v;
        let horizon = round(floor * mix(0.36, 0.42, smooth(1.2, 0.7, wide / floor)));
        let sea = horizon as f64;
        let unit = (floor * mix(0.28, 0.34, smooth(260., 134., floor)) / 424.).min(wide * 0.62 / LONG);
        // A metre of the street.
        let m = unit * 119.;
        let street = Street { middle: cx, y: floor * 0.865, steep: (0.27 * floor / wide).min(0.12) };
        let mut stage = Stage::new(w, h, horizon, &KEYS, &PAINTS);
        let (mut windows, mut washing, mut lamps, mut lanterns) = (vec![], vec![], vec![], vec![]);

        // The river, and the hills over it: Almada to the left, cliffs with Christ the King on them.
        for y in horizon..h {
            for x in 0..w {
                let far = 1. - (y - horizon) as f64 / (34. * v);
                let shade = far * 3. + noise(x as f64 / 9., y as f64 * 1.3) * 1.6 - 0.8 + dither(x, y) * 0.8;
                stage.set(x, y, WATER + shade.floor().clamp(0., 3.) as u8);
            }
        }
        let bridge = Bridge { south: at(352.), north: at(452.), water: sea + 4. * v, metre: 0.165 * v };
        let cliff = |x: f64| {
            let x = (x - cx) / v + 247.;
            13. * v * (1. - smooth(334., 358., x)) * (0.86 + noise(x / 16., 5.) * 0.28) + 9. * v * smooth(440., 492., x) * (0.8 + noise(x / 20., 8.) * 0.5)
        };
        for x in 0..w {
            let up = cliff(x as f64);
            let top = round(sea - up);
            for y in top..round(sea + 3. * v) {
                if up < 0.8 {
                    break;
                }
                let earth = (y - top) as f64 / up + dither(x, y) * 0.6 + noise(x as f64 / 4., y as f64 / 3.) * 0.4;
                stage.set(x, y, FAR + if earth > 1.25 { 2 } else { (earth > 0.7) as u8 });
            }
        }
        // His pedestal is 82 m high, four legs that meet under a slab; he is 28 m, and as wide with his arms out.
        let metre = bridge.metre * 1.5;
        let (kx, foot) = (round(at(321.)), round(sea - cliff(at(321.)) + 1.));
        let (slab, half) = (round(82. * metre).max(6), round(11. * metre).max(1));
        for j in 0..slab {
            let half = half + j * 2 / slab;
            let y = foot - slab + j;
            stage.rect(kx - half, y, half + 1, 1, CHRIST);
            stage.rect(kx + 1, y, half, 1, CHRIST + 1);
            if j > slab / 4 {
                stage.rect(kx, y, 1, 1, FAR);
            }
        }
        stage.rect(kx - half - 1, foot - slab, half * 2 + 3, 1, CHRIST);
        let tall = round(28. * metre).max(4);
        let christ = (kx as f64, (foot - slab - tall / 2) as f64);
        stage.rect(kx, foot - slab - tall, 1, tall, CHRIST);
        stage.rect(kx + 1, foot - slab - tall + 2, 1, tall - 2, CHRIST + 1);
        stage.rect(kx - tall / 2, foot - slab - tall + 1 + tall / 5, tall / 2 * 2 + 2, 1, CHRIST);

        // The bridge of the 25th of April: its deck, cables and hangers, and two towers with crosses between their legs.
        let up = |metres: f64| round(bridge.water - metres * bridge.metre);
        let (from, to) = bridge.ends();
        for x in round(from).max(0)..w {
            let xf = x as f64;
            stage.rect(x, up(Bridge::DECK), 1, 1, BRIDGE);
            stage.set(x, up(Bridge::DECK) + 1, BRIDGE + 1 + (x % 2) as u8);
            if xf < to {
                let y = up(bridge.cable(xf));
                stage.set(x, y, BRIDGE);
                if x % 4 == 0 {
                    stage.rect(x, y + 1, 1, up(Bridge::DECK) - y - 1, BRIDGE + 2);
                }
            }
            // On the north side it comes in on tall piers.
            if xf >= to - 1. && x % 7 == 0 || x == round(from) {
                stage.rect(x, up(Bridge::DECK) + 2, 2, round(Bridge::DECK * bridge.metre), CHRIST + 1);
            }
        }
        let leg = if v > 0.75 { 2 } else { 1 };
        let gap = if v > 0.75 { 3 } else { 1 };
        for tower in [bridge.south, bridge.north] {
            let left = round(tower) - leg - gap / 2;
            let (top, foot) = (up(Bridge::TOP + 4.), up(0.));
            for y in top..=foot {
                stage.rect(left, y, leg, 1, BRIDGE);
                stage.rect(left + leg + gap, y, leg, 1, BRIDGE + 1);
                let part = (y - top) % (gap * 2);
                if part < gap {
                    stage.set(left + leg + part, y, BRIDGE + 1);
                }
            }
            stage.rect(left, top + 1, leg * 2 + gap, 1, BRIDGE);
            stage.rect(left - 1, foot, leg * 2 + gap + 2, 2, CHRIST + 1);
        }

        // Where the town ends towards the river, from the castle's hill down to the Baixa and up again.
        let edge = |x: f64| {
            let x = (x - cx) / v + 247.;
            sea + v * (-24. * smooth(-60., 100., x) * (1. - smooth(238., 318., x)) + 30. * smooth(256., 330., x) - 12. * smooth(400., 520., x) + 6. * (1. - smooth(-60., 60., x)))
        };
        // The castle, from a picture of it from the west: across from 65 to 900, its walls from 230 to 595.
        let k = 0.37 * v;
        let (left, ground) = (at(103.), edge(at(160.)) + 4. * v);
        let on = |x: f64| left + (x - 230.) * k;
        for (x, y, rx, ry) in [
            (120., 0., 40., 26.), (170., 4., 46., 30.), (210., 10., 40., 26.), (380., 50., 10., 26.), (446., 48., 18., 24.), (622., 24., 26., 34.), (662., 36., 40., 24.),
            (700., 24., 34., 22.), (734., 2., 30., 20.), (650., 6., 50., 26.), (710., -4., 50., 24.),
        ] {
            crown(&mut stage, on(x), ground - y * k, rx * k, ry * k, LEAF);
        }
        let castle_top = ground - 86. * k;
        for (a, b, high, tower) in [
            (262., 313., 44., false), (340., 408., 54., false), (432., 474., 52., false), (503., 547., 56., false),
            (230., 262., 62., true), (313., 340., 68., true), (408., 432., 71., true), (474., 503., 73., true), (547., 595., 84., true),
        ] {
            let (x0, x1, top) = (round(on(a)), round(on(b)), round(ground - high * k));
            for x in x0..x1 {
                let notch = (x - x0) % 2;
                for y in top - 1 + notch..round(ground) + 2 {
                    let worn = noise(x as f64 / 3., y as f64 / 2.);
                    let shade = if tower { (x > x1 - 1 - (x1 - x0) / 3) as u8 * 2 } else { 1 };
                    stage.set(x, y, CASTLE + (shade + (worn > 0.82) as u8).min(2));
                }
            }
            if tower {
                stage.set((x0 + x1) / 2 - 1, top + round(16. * k), CASTLE + 3);
            }
        }
        // The hill under it: trees, the wall that goes down to the left, and the long one before the houses.
        for x in round(on(40.))..round(on(960.)) {
            let xf = x as f64;
            let top = edge(xf) + 3. * v;
            for y in round(top)..round(top + 26. * v) {
                stage.set(x, y, LEAF + 1 + ((noise(xf / 4., y as f64 / 3.) * 3.2) as u8).min(2));
            }
        }
        for i in 0..34 {
            let n = i as f64;
            let x = on(70. + n * 26.);
            crown(&mut stage, x, edge(x) + (5. + hash(n, 31.) * 9.) * v, (6. + hash(n, 32.) * 4.) * v, (4. + hash(n, 33.) * 2.) * v, LEAF);
        }
        for x in round(on(65.))..round(on(262.)) {
            let part = (x as f64 - on(65.)) / (on(262.) - on(65.));
            let y = round(mix(ground + 38. * k, ground - 40. * k, part));
            stage.rect(x, y - (x % 2), 1, round(9. * k) + (x % 2), CASTLE + 1 - (x % 4 / 3) as u8);
        }
        for (x, rx) in [(285., 30.), (365., 26.), (455., 22.), (515., 34.), (575., 28.)] {
            crown(&mut stage, on(x), ground - 4. * k, rx * k, 17. * k, LEAF);
        }
        for x in round(on(420.))..round(on(760.)) {
            let y = round(ground + 24. * k + (x as f64 - on(420.)).max(0.) * 0.02 + (edge(x as f64) - edge(on(420.))).max(0.));
            stage.rect(x, y, 1, round(18. * k), CASTLE + 1);
            stage.set(x, y, CASTLE);
        }

        // Rows of houses, each lower and larger than the one behind.
        let wall = |x: f64| street.at(x) - 0.62 * m - m;
        let mut n = 0.;
        let mut row = 0.;
        let mut part = 0.;
        while part < 1. {
            let size = mix(11., 34., part) * mix(v, 1., 0.35);
            let near = if part < 0.2 { 0 } else if part < 0.52 { 1 } else { 2 };
            let mut x = -hash(row, 20.) * size;
            while x < wide {
                n += 1.;
                let across = size * (0.75 + hash(n, 21.) * 0.9);
                let mid = x + across / 2.;
                let inside_hill = smooth(on(40.), on(120.), mid) * (1. - smooth(on(800.), on(1000.), mid));
                let top = edge(mid) + (7. + 17. * inside_hill) * v;
                let foot = mix(top, wall(mid) + 0.2 * m, part) + (hash(n, 22.) - 0.5) * size * 0.3;
                let tall = size * (0.55 + hash(n, 23.) * 0.5);
                if hash(n, 24.) > 0.9 {
                    crown(&mut stage, mid, foot - size * 0.3, size * 0.45, size * 0.42, LEAF);
                } else {
                    house(&mut stage, &mut windows, (round(x), round(foot + size * 0.35), round(across), round(tall + size * 0.35)), near, n);
                }
                if hash(n, 25.) > 0.8 {
                    lamps.push((round(x), round(foot - size * 0.2)));
                }
                x += across - hash(n, 26.) * size * 0.1;
            }
            part += size * 0.5 / (wall(cx) - sea).max(60.);
            row += 1.;
        }

        // The miradouro: a wall to lean on, and the pavement at its foot.
        for x in 0..w {
            let xf = x as f64;
            let (rail, top) = (round(street.at(xf)), round(wall(xf)));
            let kerb = rail - round(0.5 * m);
            let foot = round(wall(xf) + m * 0.92);
            for y in top..h {
                let down = y - top;
                let cell = if y < foot {
                    let (course, long) = (round(0.3 * m).max(3), round(0.62 * m).max(5));
                    let joint = down % course == 0 || (x + down / course * long / 2) % long == 0;
                    let worn = noise(xf / 5., y as f64 / 3.) + dither(x, y) * 0.3;
                    match down {
                        0 | 1 => STONE,
                        2 => STONE + 3,
                        _ if joint => STONE + 2,
                        _ => STONE + 1 + (worn > 0.98) as u8,
                    }
                } else if y < kerb {
                    STONE + ((hash(xf, y as f64) > 0.7) as u8) + (y == foot) as u8 * 2
                } else if y < kerb + 2 {
                    STONE + (y == kerb + 1) as u8 * 3
                } else {
                    // Rows of cobbles, larger the nearer they are.
                    let deep = (y - kerb) as f64 / m;
                    let line = ((deep + 0.2).ln() * 7.5 + 20.).floor();
                    let size = (2.6 + deep * 2.6).max(3.);
                    let along = xf / size + (line % 2.) * 0.5;
                    let first = ((deep + 0.2 - 1.0 / m).max(0.05).ln() * 7.5 + 20.).floor() != line;
                    let joint = first || along.fract() * size < 1.;
                    let near = 1. - smooth(0.6, 1.8, deep) * 0.4;
                    if joint { COBBLE + 3 } else { COBBLE + (hash(along.floor(), line) * 2.6 * near + (1. - near) * 1.2) as u8 }
                };
                stage.set(x, y, cell);
            }
            // Two rails, 90 cm apart, and the near pavement, black and white in waves.
            for y in [rail - round(0.3 * m), rail] {
                stage.set(x, y, RAIL);
                stage.set(x, y + 1, COBBLE + 3);
            }
            let near = rail + round(1.25 * m);
            for y in near..h {
                let deep = (y - near) as f64 / m.max(15.);
                let wave = (deep * 8. + (xf / m.max(15.) * 2.2 + deep).sin() * 1.3).rem_euclid(3.6) < 1.2;
                stage.set(x, y, if y < near + 2 { STONE } else if y < near + 4 { STONE + 3 } else if wave { COBBLE + 1 } else { STONE + (hash(xf, y as f64) > 0.55) as u8 });
            }
        }

        // The near house on the left, and on a wide screen another on the right.
        let ground = |x: f64| street.at(x) - 0.68 * m;
        let across = (floor * 0.34).min(wide * 0.2);
        facade(&mut stage, &mut windows, &mut washing, (0, round(across)), ground, m, 3);
        let right = if wide > floor * 1.95 { wide - across * 0.8 } else { wide + 0.2 * m };
        if right < wide {
            facade(&mut stage, &mut windows, &mut washing, (round(right), w), ground, m, 2);
        }

        // Bougainvillea on the house's corner and over the wall.
        for i in 0..15 {
            let n = i as f64;
            let x = across - 0.1 * m + hash(n, 35.) * m * 1.9;
            let y = wall(x) + (hash(n, 36.) - 0.45) * m * 0.7 - (1. - smooth(0., 1.1, (x - across) / m)) * hash(n, 37.) * m * 1.9;
            let r = m * (0.22 + hash(n, 38.) * 0.16);
            crown(&mut stage, x, y, r * 1.3, r, if i % 4 == 0 { LEAF } else { BLOOM });
        }
        // A jacaranda in flower on the other side.
        let (tx, foot) = (right - 1.45 * m, ground(right - 1.45 * m));
        for j in 0..round(2.9 * m) {
            let up = j as f64 / m;
            let x = tx + (up * 1.3).sin() * 0.16 * m;
            let half = m * (0.13 - up * 0.02);
            for i in round(-half)..=round(half) {
                stage.set(round(x) + i, round(foot) - j, BARK + (i as f64 > -half * 0.2) as u8);
                if up > 1.4 {
                    let out = (up - 1.4) * 0.8 * m;
                    stage.set(round(x + out) + i / 2, round(foot) - j, BARK + 1);
                    stage.set(round(x - out) + i / 2, round(foot) - j, BARK);
                }
            }
        }
        for (x, y, r) in [(0.2, 3.5, 0.75), (-1., 2.8, 0.62), (1.1, 2.9, 0.7), (-0.5, 3.2, 0.72), (0.6, 2.75, 0.6), (1.7, 2.6, 0.5), (-1.5, 2.45, 0.42)] {
            crown(&mut stage, tx + x * m, foot - y * m, r * 1.25 * m, r * 0.72 * m, JACARANDA);
        }

        // The wire, held at the house and at a post, and a lantern on each.
        for x in 0..w {
            stage.set(x, round(street.at(x as f64) - WIRE * unit), IRON);
        }
        let mut places = vec![(round(across + 0.6 * m), round(ground(across) - 3.5 * m))];
        let post = round(cx + LONG * unit * 0.5 + (wide * 0.06).min(1.4 * m));
        // On a narrow screen the jacaranda stands there.
        if tx > post as f64 + 1.4 * m {
            let base = round(ground(post as f64));
            let thick = if m > 14. { 2 } else { 1 };
            let high = base - round(street.at(post as f64) - WIRE * unit) + round(0.35 * m);
            stage.rect(post, base - high, thick, high, IRON);
            stage.rect(post - 1, base - round(0.7 * m), thick + 2, round(0.7 * m), IRON);
            stage.rect(post - round(0.5 * m), base - high + 1, round(0.5 * m), 1, IRON);
            places.push((post + round(0.62 * m), base - round(2.7 * m)));
        }
        for (x, y) in places {
            // Four panes that widen upwards, under a cap.
            let (half, tall) = (round(0.14 * m).max(1), round(0.42 * m).max(3));
            for j in 0..tall {
                let half = if j * 2 < tall { half } else { (half - 1).max(1) };
                stage.rect(x - half, y + j, half * 2 + 1, 1, LAMP);
                if half > 1 {
                    stage.set(x - half, y + j, IRON);
                    stage.set(x + half, y + j, IRON);
                }
            }
            stage.rect(x - half - 1, y - 1, half * 2 + 3, 1, IRON);
            stage.rect(x - half + 1, y - 2, half * 2 - 1, 1, IRON);
            stage.rect(x - 1, y + tall, 3, 1, IRON);
            let arm = round(0.62 * m);
            stage.rect(x - arm, y + tall + 1, arm + 1, 1, IRON);
            lanterns.push((x, y + tall / 2));
        }

        windows.retain(|v| {
            let seen = |x: i32, y: i32| x >= 0 && x < w && y >= 0 && y < h && stage.back[(y * w + x) as usize] == v.cell;
            (v.x..v.x + v.w).all(|x| (v.y..v.y + v.h).all(|y| seen(x, y)))
        });
        lamps.retain(|(x, y)| *x >= 0 && *x < w && *y >= 0 && stage.back[(y * w + x) as usize] >= TOWN);
        let mut water = vec![];
        for y in horizon..horizon + round(50. * v) {
            for x in 0..w {
                let seed = hash(x as f64 + 7., y as f64);
                if seed > 0.8 && (WATER..WATER + 4).contains(&stage.back[(y * w + x) as usize]) {
                    water.push((x, y, hash(x as f64, y as f64 + 3.)));
                }
            }
        }

        // The tram, leaning with the street.
        let (sin, cos) = street.steep.atan().sin_cos();
        let (half, tall) = (round(LONG * unit / 2.) + 4, round(WIRE * unit) + 8);
        let trams = [-1., 1.].map(|side| {
            let mut cells = vec![];
            for j in -tall..=8 {
                for i in -half..=half {
                    let cell = most(i as f64, j as f64, 1., |x, y| tram((x * cos - y * sin) / unit * side + LONG / 2., -(x * sin + y * cos) / unit));
                    if cell != 0 {
                        cells.push((i, j, cell));
                    }
                }
            }
            cells
        });
        Lisbon {
            clouds: Bank::new(w, horizon, (58., 13.), 12.4, |v| 0.34 + 0.12 * smooth(0.4, 0.9, v)),
            stage, windows, washing, trams, unit, street, lanterns, lamps, water, bridge,
            castle: (on(412.), castle_top, k), christ,
        }
    }
}

/// How many are up and at home, from 0 to 1.
fn awake(h: f64) -> f64 {
    0.07 + 0.4 * smooth(5.6, 7., h) * (1. - smooth(7.4, 8.6, h)) + 0.62 * smooth(17.6, 20., h) - 0.56 * smooth(21.8, 24., h) + 0.06 * (1. - smooth(0., 2., h))
}

/// Where the tram is, from -1 through its stop at 0 to 1, and whether it goes up. Then one comes down.
fn way(now: f64) -> (f64, bool) {
    const TURN: f64 = 72.;
    let t = (now + 16.) % TURN;
    let part = -1. + (1. - (1. - clamp(t / 16.)).powi(2)) + clamp((t - 46.) / 17.).powi(2);
    (part, (now + 16.) % (TURN * 2.) < TURN)
}

impl Scene for Lisbon {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        self.stage.canvas.sun_and_moon(&self.stage.back, self.stage.horizon, 0.8, h, self.stage.night);
        self.stage.meteor();
        self.clouds.draw(&mut self.stage, 0.7);
        let Stage { canvas, back, lut, now, night, lamps, horizon, .. } = &mut self.stage;
        let (now, night, lamps, w, wide) = (*now, *night, *lamps, canvas.width, canvas.width as f64);
        let v = self.castle.2 / 0.37;

        // The river glitters under the sun, and by night under the lights of the bridge.
        let part = clamp((h - 6.2) / 14.);
        let sun = wide * mix(0.1, 0.9, part);
        let low = 1. - (part * std::f64::consts::PI).sin();
        let gold = mix3([90., 90., 70.], [190., 110., 40.], low);
        for (x, y, beat) in &self.water {
            let shine = clamp((now * (0.5 + beat * 0.5) + beat * 40.).sin() * 1.5 - 0.2);
            let near = 1. - clamp((*x as f64 - sun).abs() / (70. * v));
            let day = shine * (0.15 + near) * (1. - night) * (h > 6.2 && h < 20.2) as i32 as f64;
            let lit = shine * night * if *x % 9 < 2 { 0.8 } else { 0.12 };
            canvas.add((y * w + x) as usize, std::array::from_fn(|j| gold[j] * day + [150., 110., 60.][j] * lit));
        }
        // A ferry goes over to Cacilhas and back, and two sails.
        let river = |x: i32, y: i32| x >= 0 && x < w && (WATER..WATER + 4).contains(&back[(y * w + x) as usize]);
        let sea = *horizon + round(11. * v);
        let far = self.bridge.north - self.bridge.south;
        let turn = (now / 90. + 0.32) % 2.;
        let (ferry, right) = (self.bridge.south + far * (1.2 - 1.5 * (turn - 1.).abs()), turn < 1.);
        for (j, line) in ["...ww...", ".wwwwww.", "oooooooo", ".oooooo."].iter().enumerate() {
            for (i, c) in line.bytes().enumerate().filter(|(_, c)| *c != b'.') {
                let (x, y) = (round(ferry) + if right { i as i32 } else { 7 - i as i32 }, sea - 3 + j as i32);
                if river(x, y) {
                    canvas.pixels[(y * w + x) as usize] = lut[if c == b'w' { CLOTH } else { FERRY } as usize];
                }
            }
        }
        for (at, y, speed) in [(0.12, 13., 0.02), (0.62, 2., 0.016)] {
            let x = round(self.bridge.south + far * (at + 0.1 * (now * speed + at * 9.).sin()));
            for j in 0..5 {
                for i in 0..=j / 2 {
                    let (x, y) = (x + i, *horizon + round((y + 3.) * v) - 5 + j);
                    if river(x, y) {
                        canvas.pixels[(y * w + x) as usize] = lut[CLOTH as usize];
                    }
                }
            }
        }

        // Lights on the cables of the bridge, and cars over it.
        let Bridge { south, north, water, metre } = self.bridge;
        let (from, to) = self.bridge.ends();
        let deck = water - Bridge::DECK * metre - 1.;
        if lamps > 0.02 {
            for x in (round(from).max(0)..round(to).min(w)).step_by(3) {
                let y = round(water - self.bridge.cable(x as f64) * metre);
                canvas.add((y * w + x) as usize, [150., 170., 190.].map(|c| c * lamps));
            }
            for tower in [south, north] {
                canvas.glow(tower, water - 195. * metre, 4, [255., 60., 40.], lamps * (0.6 + 0.3 * (now * 1.2).sin()));
                canvas.glow(tower, water - 90. * metre, round(16. * v), [170., 70., 40.], 0.45 * lamps);
            }
        }
        let long = wide - from;
        for i in 0..7 {
            let n = i as f64;
            let part = (hash(n, 81.) * long + now * (3. + hash(n, 82.))) % long;
            let x = round(from + if i % 2 == 0 { part } else { long - part });
            if x >= 0 && x < w {
                let light = if i % 2 == 0 { [230., 60., 40.] } else { [250., 230., 170.] };
                canvas.add((round(deck) * w + x) as usize, light.map(|c| c * lamps));
            }
        }
        canvas.glow(self.christ.0, self.christ.1 + 5. * v, round(20. * v), [190., 160., 90.], 0.6 * lamps);
        // Two flags over the castle, and its floodlights.
        let (cx, top, k) = self.castle;
        for (x, colours) in [(-90., [LEAF + 1, CLOTH + 2, CLOTH + 2]), (3., [IRON, CLOTH, IRON])] {
            let (x, y) = (round(cx + x * k), round(top - 14. * k));
            for j in 0..round(28. * k) {
                canvas.put(x as f64, (y + j) as f64, lut[CASTLE as usize + 3]);
            }
            for (i, c) in colours.iter().enumerate() {
                let y = y + ((now * 2.2 - i as f64 * 1.1).sin() > 0.2 && i > 0) as i32;
                canvas.put((x + 1 + i as i32) as f64, y as f64, lut[*c as usize]);
                canvas.put((x + 1 + i as i32) as f64, (y + 1) as f64, lut[*c as usize]);
            }
        }
        canvas.glow(cx, top + 60. * k, round(170. * k), [120., 70., 24.], 0.55 * lamps);

        let up = awake(h);
        for window in &self.windows {
            // By day a light does not show; each goes on and off at a time of its own.
            let on = smooth(0., 0.03, up - window.who) * smooth(0.6, 0.8, lamps + window.who * 0.3);
            if on > 0. {
                let light = pack(mix3(hex(0x586078), hex(window.light), on));
                for y in window.y..window.y + window.h {
                    canvas.pixels[(y * w + window.x) as usize..][..window.w as usize].fill(light);
                }
            }
        }
        for (x, y) in &self.lamps {
            canvas.glow(*x as f64, *y as f64, round(10. * v).max(5), [190., 110., 44.], 0.42 * lamps);
        }

        // The washing in the wind: its foot goes further than its pegs.
        for (n, cloth) in self.washing.iter().enumerate() {
            for j in 0..cloth.h {
                let air = (now * 1.5 + n as f64 * 0.7 - j as f64 * 0.16).sin() + (noise(now * 0.4, 3.) - 0.3) * 1.6;
                let x = cloth.x as f64 + air * 1.5 * j as f64 / cloth.h as f64;
                for i in 0..cloth.w {
                    let fold = (i as f64 * 1.1 + now * 1.5 + n as f64 - j as f64 * 0.12).sin() > 0.75;
                    let c = lut[cloth.cell as usize];
                    let c = if fold { pack(c.to_le_bytes()[..3].try_into().map(|c: [u8; 3]| c.map(|c| c as f64 * 0.8)).unwrap()) } else { c };
                    canvas.put(x + i as f64, (cloth.y + j) as f64, c);
                }
            }
        }

        // Gulls glide, and beat their wings a little now and then. When it gets dark they go up and away.
        for i in 0..5 {
            let n = i as f64;
            let turn = now * (0.1 + hash(n, 91.) * 0.05) + n * 1.7;
            let x = wide * (0.52 + 0.1 * (n - 2.)) + turn.sin() * wide * 0.17;
            let y = *horizon as f64 * (0.42 + 0.09 * (n * 2. % 5.)) + (turn * 1.7).sin() * 11. * v - night * *horizon as f64;
            let beat = if (now * 0.5 + n).sin() > 0.3 { (now * 6. + n).sin() * 1.4 } else { 0.6 };
            let size: i32 = if i % 2 == 0 { round(6. * v) } else { round(4. * v) }.max(3);
            for d in -size..=size {
                let out = d.abs() as f64 / size as f64;
                let lift = (out * 3.1).sin() * 1.2 + out * beat;
                let tip = d.abs() == size;
                canvas.put(x + d as f64, y - lift, lut[if tip { COBBLE + 2 } else { CLOTH } as usize]);
            }
            canvas.put(x, y + 1., lut[STONE as usize + 1]);
        }

        for (i, (x, y)) in self.lanterns.iter().enumerate() {
            let r = round(self.unit * 119. * 2.3);
            canvas.glow(*x as f64, *y as f64, r, [230., 140., 50.], (0.5 + 0.02 * (now * 1.3 + i as f64).sin()) * lamps);
        }

        // The tram, its lamp and the light from its windows on the street.
        let (part, climbs) = way(now);
        let side = if climbs { 1. } else { -1. };
        let x = round(wide / 2. + part * side * (wide + LONG * self.unit + 16.) / 2.);
        let y = round(self.street.at(x as f64));
        if part.abs() < 1. {
            // Its shadow lies on the cobbles.
            let half = round(LONG * self.unit * 0.47);
            for i in x - half..=x + half {
                for j in -2..round(26. * self.unit) {
                    if dither(i, j) > j as f64 / (30. * self.unit) {
                        canvas.put(i as f64, self.street.at(i as f64) + j as f64, lut[COBBLE as usize + 3]);
                    }
                }
            }
            for (i, j, cell) in &self.trams[climbs as usize] {
                canvas.put((x + i) as f64, (y + j) as f64, lut[*cell as usize]);
            }
            let ahead = (HEADLIGHT.0 - LONG / 2.) * self.unit * side;
            let lamp = self.street.at(x as f64 + ahead) - HEADLIGHT.1 * self.unit;
            canvas.glow(x as f64 + ahead, lamp, round(150. * self.unit), [255., 220., 140.], 0.1 + 0.36 * lamps);
            canvas.glow(x as f64 + ahead * 1.7, lamp + 105. * self.unit, round(190. * self.unit), [200., 140., 70.], 0.42 * lamps);
            canvas.glow(x as f64 - 40. * self.unit * side, y as f64 - 200. * self.unit, round(420. * self.unit), [150., 90., 30.], 0.25 * lamps);
        }
    }
}
