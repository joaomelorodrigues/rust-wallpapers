//! A city by the hour: its tower tells the time, and its windows who is still up.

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
const PAINTS: [Paint; 25] = [
    Paint::Depth(0.74), Paint::Depth(0.48), Paint::Depth(0.24),
    // Walls, each with its shade.
    Paint::Lit(0xc86a5c, 0.06), Paint::Lit(0x94463e, 0.06), Paint::Lit(0x5c7c9c, 0.06), Paint::Lit(0x40587a, 0.06),
    Paint::Lit(0xe0b48c, 0.06), Paint::Lit(0xa87c60, 0.06), Paint::Lit(0x8c6c94, 0.06), Paint::Lit(0x624a6c, 0.06),
    // Glass by day, stone and its shade, a roof, and the face of the clock.
    Paint::Lit(0xa8d0e0, 0.1), Paint::Lit(0xe8d8bc, 0.02), Paint::Lit(0xb49c80, 0.02), Paint::Lit(0x3c7494, 0.02), Paint::Lamp(0xfcf8ec, 0xfff0b8),
    Paint::Lit(0x2a2430, 0.), Paint::Lit(0x4c4a58, 0.), Paint::Lit(0x9a98a4, 0.), Paint::Lamp(0xe8e4d8, 0xffe8a0),
    // Trees and grass.
    Paint::Lit(0x5c9450, 0.), Paint::Lit(0x3e7444, 0.), Paint::Lit(0x28543a, 0.),
    // Roofs of the houses.
    Paint::Lit(0x9c3c3c, 0.), Paint::Lit(0x4c5878, 0.),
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
        // Three rows of towers behind, lowest under the evening sun.
        for (row, high, narrow) in [(0u8, 0.5, 13.), (1, 0.42, 16.), (2, 0.33, 18.)] {
            let mut x = -(row as i32) * 7;
            while x < w {
                n += 1.;
                let across = round(narrow + hash(n, 100.) * 15.);
                let place = (x as f64 + across as f64 / 2.) / wide;
                let town = 0.5 + 0.5 * (1. - smooth(0.3, 0.75, place)) + 0.26 * smooth(0.82, 1., place);
                let tall = round(floor * high * town * (0.42 + hash(n, 101.) * 0.6));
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
        let tower = round(wide * 0.31);
        let mut x = -5;
        while x < w {
            n += 1.;
            let across = 22 + (hash(n, 110.) * 5.) as i32 * 4;
            let storeys = 2 + (hash(n, 111.) * 4.) as i32;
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
        for window in windows.iter().filter(|w| w.cell == GLASS) {
            stage.rect(window.x, window.y, window.w, window.h, GLASS);
        }

        // The tower.
        let tall = round((floor * 0.6).min(wide * 0.95));
        let top = road - tall;
        masts.retain(|m| (m.0 - tower).abs() > 12);
        stage.rect(tower - 9, top + 22, 19, tall - 22, STONE);
        stage.rect(tower + 5, top + 22, 5, tall - 22, STONE + 1);
        for y in (top + 34..road - 14).step_by(16) {
            for x in [tower - 5, tower - 1, tower + 3] {
                stage.rect(x, y, 2, 10, STONE + 1);
            }
            stage.rect(tower - 10, y + 12, 21, 1, STONE + 1);
        }
        stage.rect(tower - 11, top, 23, 23, STONE);
        stage.rect(tower + 9, top, 3, 23, STONE + 1);
        stage.rect(tower - 12, top - 2, 25, 2, STONE + 1);
        stage.rect(tower - 12, top + 23, 25, 2, STONE + 1);
        for d in 0..26 {
            let half = 11 - round(d as f64 * 0.42);
            stage.rect(tower - half, top - 3 - d, half * 2 + 1, 1, ROOF);
        }
        stage.rect(tower, top - 34, 1, 6, ROOF);
        stage.rect(tower - 4, road - 12, 9, 12, INK);
        for y in -9i32..=9 {
            for x in -9i32..=9 {
                let d = (x as f64).hypot(y as f64);
                if d < 9.4 {
                    let mark = (7.0..8.2).contains(&d) && (x == 0 || y == 0);
                    stage.set(tower + x, top + 11 + y, if d > 8.2 || mark { INK } else { FACE });
                }
            }
        }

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
        City { clouds: Bank::new(w, road, (66., 17.), 31.2, |v| 0.42 - 0.3 * smooth(0.2, 0.7, v)), stage, windows, clock: (tower, top + 11), masts, road }
    }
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

        // Cars both ways: fewer by night.
        let traffic = if (1. ..6.).contains(&h) { 3 } else { 9 };
        for i in 0..traffic {
            let n = i as f64;
            let right = i % 2 == 0;
            let speed = 13. + hash(n, 130.) * 9.;
            let way = (hash(n, 131.) * (wide + 60.) + now * speed) % (wide + 60.) - 30.;
            let (x, y) = (round(if right { way } else { wide - way }), self.road + if right { 10 } else { 5 });
            let body = [0xd84a3cu32, 0xe8e0d0, 0x3c6c9c, 0xe8b040, 0x4c8c6c][i % 5];
            let shade = hex(body).map(|c| c * mix(1., 0.4, lamps));
            for (dx, dy, w, cell) in [(0, -3, 12, None), (0, -2, 12, None), (3, -5, 6, Some(GLASS)), (2, -4, 8, None), (2, -1, 2, Some(INK)), (8, -1, 2, Some(INK))] {
                for px in 0..w {
                    let colour = cell.map_or(pack(shade), |c: u8| lut[c as usize]);
                    canvas.put((x + dx + px) as f64, (y + dy) as f64, colour);
                }
            }
            let (front, rear) = if right { (x + 12, x) } else { (x - 1, x + 11) };
            canvas.glow(front as f64 + if right { 5. } else { -5. }, (y - 2) as f64, 8, [255., 230., 160.], 0.5 * lamps);
            canvas.glow(rear as f64, (y - 2) as f64, 3, [255., 40., 30.], 0.8 * lamps);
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
