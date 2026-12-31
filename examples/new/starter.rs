//! A lighthouse by the sea.

use crate::art::*;
use crate::stage::*;

// The colours of an hour. Between two hours they mix, so a few are enough for a whole day.
const NIGHT: Key = Key {
    hour: 0.,
    // The sky in five colours, from the top to the horizon.
    sky: [0x080c26, 0x101a42, 0x1c2e5e, 0x2c4678, 0x3e5e8e],
    // The colour of what is farthest, and of what is nearest.
    far: 0x34507e, near: 0x0a1230,
    // Clouds: under them, and where the light falls.
    cloud: [0x1e2c58, 0x3c5488],
    // How much red, green and blue there is in the light.
    light: [0.36, 0.44, 0.7],
};
const DAY: Key = Key {
    hour: 9.5, sky: [0x2c7cc8, 0x4c9cdc, 0x7cc0e8, 0xb4dff0, 0xe8f4e8], far: 0x8cc4dc, near: 0x14506e,
    cloud: [0xc0d8e8, 0xffffff], light: [1., 1., 1.],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5., ..NIGHT },
    Key { hour: 7., sky: [0x34508e, 0x7078aa, 0xc890a8, 0xf8b090, 0xffe0a4], far: 0xc89ca8, near: 0x263a5c, cloud: [0xb8809c, 0xffd0a8], light: [1., 0.82, 0.76] },
    DAY,
    Key { hour: 15.5, ..DAY },
    Key { hour: 18.2, sky: [0x3c4684, 0x84568c, 0xd86a68, 0xf89450, 0xffcc60], far: 0xd08060, near: 0x342448, cloud: [0xa05870, 0xffb068], light: [1.04, 0.76, 0.58] },
    Key { hour: 19.8, sky: [0x1c1c4c, 0x40306c, 0x84446e, 0xc45c64, 0xf08c5c], far: 0x7c4a70, near: 0x1a1638, cloud: [0x54305e, 0xc4646c], light: [0.66, 0.52, 0.66] },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];

// What things are painted with. `Depth` is a place between near, 0, and far, 1. `Lit` is a colour of
// its own, and how much haze lies over it. `Lamp` is one colour by day, and another with the lamps on.
const PAINTS: [Paint; 10] = [
    Paint::Depth(0.75), Paint::Depth(0.45), Paint::Depth(0.25), Paint::Depth(0.), Paint::Depth(-0.35),
    Paint::Lit(0xf4f0e4, 0.), Paint::Lit(0xb8b4b8, 0.), Paint::Lit(0xd8483c, 0.), Paint::Lamp(0x8cb4c4, 0xffe8a0), Paint::Lit(0xe8f8ff, 0.2),
];
const HILLS: u8 = PAINT;
const SEA: u8 = PAINT + 1;
const ROCK: u8 = PAINT + 4;
const WHITE: u8 = PAINT + 5;
const SHADE: u8 = PAINT + 6;
const RED: u8 = PAINT + 7;
const LAMP: u8 = PAINT + 8;
const GLINT: u8 = PAINT + 9;

// Small things can be drawn as text: `#` is a pixel.
const BOAT: [&str; 9] = [
    "....#......",
    "....##.....",
    "...###.....",
    "...####....",
    "..#####....",
    ".######....",
    "....#......",
    "##########.",
    ".########..",
];

pub struct Starter {
    stage: Stage,
    clouds: Streaks,
    /// Where the lamp of the lighthouse is.
    lamp: (f64, f64),
}

impl Starter {
    /// All that stands still is painted here, once, for a screen of `w` by `h` pixels.
    pub fn new(w: i32, h: i32) -> Self {
        // The Dock or the taskbar covers the last rows: what matters stays above `floor`.
        let (wide, floor) = (w as f64, (h - LIFT) as f64);
        let horizon = round(floor * 0.68);
        let mut stage = Stage::new(w, h, horizon, &KEYS, &PAINTS);

        // Hills far off, lower to the right. `noise` makes them uneven.
        let hills = |x: f64| noise(x / 40., 1.) * smooth(0.7, 0.1, x / wide);
        // `land` fills from there down.
        stage.land(|x| floor * (0.66 - hills(x) * 0.09), HILLS);
        // The sea, darker towards us, in steps with a dither between them.
        for y in horizon..h {
            for x in 0..w {
                let near = (y - horizon) as f64 / (h - horizon) as f64;
                stage.set(x, y, SEA + (near * 2. + dither(x, y)) as u8);
            }
        }

        // The rock, and the lighthouse on it. All is measured by `floor`, so it fits every screen.
        let (x, top) = (wide * 0.5 + floor * 0.12, floor * 0.3);
        let rock = |at: f64| floor * 0.72 + ((at - x).abs() / floor).powf(1.5) * floor * 0.75 + noise(at / 6., 4.) * floor * 0.03;
        for px in 0..w {
            let y = round(rock(px as f64));
            stage.rect(px, y, 1, round(floor * 0.88) - y, ROCK);
        }
        for y in round(top)..round(floor * 0.74) {
            let down = (y as f64 - top) / (floor * 0.44);
            let half = round(floor * (0.026 + down * 0.018));
            let band = (down * 5.) as i32 % 2 == 1;
            for i in -half..=half {
                let shade = i > half / 3;
                stage.set(round(x) + i, y, if band { RED } else if shade { SHADE } else { WHITE });
            }
        }
        // The room of the lamp, its roof, and the gallery under it.
        let unit = floor / 100.;
        stage.rect(round(x - unit * 2.), round(top - unit * 6.), round(unit * 4.) + 1, round(unit * 6.), LAMP);
        for j in 0..round(unit * 4.) {
            stage.rect(round(x) - j, round(top - unit * 10.) + j, j * 2 + 1, 1, RED);
        }
        stage.rect(round(x - unit * 4.), round(top), round(unit * 8.) + 1, round(unit * 1.4), ROCK);

        Starter { stage, clouds: streaks(), lamp: (x, top - unit * 3.) }
    }
}

impl Scene for Starter {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    /// All that moves is drawn here, fifteen times a second. `h` is the hour: 19.5 is half past seven.
    fn tick(&mut self, h: f64, dt: f64) {
        // The still picture, in the colours of the hour, and the stars.
        self.stage.begin(h, dt);
        let Stage { canvas, back, lut, now, night, lamps, horizon, .. } = &mut self.stage;
        // `now` counts seconds. `night` and `lamps` go from 0 to 1.
        let (now, night, lamps, horizon) = (*now, *night, *lamps, *horizon);
        let (wide, floor) = (canvas.width as f64, (canvas.height - LIFT) as f64);
        canvas.sun_and_moon(back, horizon, 0.8, h, night);
        canvas.drift(&self.clouds, back, horizon - 20, now, [lut[CLOUD as usize + 4], lut[CLOUD as usize + 1]]);
        if night < 0.1 {
            canvas.birds(back, horizon, now, lut[ROCK as usize]);
        }

        // Light on the water. `hash` gives each its own place, always the same.
        for i in 0..round(wide / 4.) {
            let n = i as f64;
            let y = horizon as f64 + 2. + hash(n, 2.).powi(2) * (canvas.height - horizon) as f64;
            let x = (hash(n, 1.) * wide + now * 1.5) % wide;
            let at = y as usize * canvas.width as usize + x as usize;
            if (now * 1.1 + n).sin() > 0.3 && back.get(at).is_some_and(|cell| (SEA..ROCK).contains(cell)) {
                (0..3).for_each(|j| canvas.put(x + j as f64, y, lut[GLINT as usize]));
            }
        }

        // The lamp turns: its beam goes over the sea, long and then short.
        let (x, y) = self.lamp;
        let turn = (now * 0.5).cos();
        for i in 0..round(floor * 0.9 * lamps) {
            let far = i as f64;
            for j in -round(far * 0.06)..=round(far * 0.06) {
                let (px, py) = (round(x + far * turn), round(y) + j);
                let light = lamps * (1. - far / floor) * 0.5;
                if px >= 0 && px < canvas.width && light > dither(px, py) * 0.5 {
                    canvas.add((py * canvas.width + px) as usize, [70., 62., 34.]);
                }
            }
        }
        canvas.glow(x, y, round(floor * 0.16), [255., 210., 120.], lamps * 0.6);

        // A boat goes by.
        let sail = (now * 2.5 + wide * 0.2) % (wide + 40.) - 20.;
        let bob = (now * 1.3).sin() * 0.8;
        self.stage.draw(&BOAT, sail, floor * 0.93 + bob, WHITE);
    }
}
