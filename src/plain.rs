//! A red sword in a wide plain, under big clouds. After Xenoblade Chronicles; drawn from scratch.

use crate::art::*;
use crate::stage::*;

const NIGHT: Key = Key {
    hour: 0., sky: [0x030d1e, 0x071c3a, 0x0c2c52, 0x143e6a, 0x1f5078], far: 0x1c4668, near: 0x0a2630,
    cloud: [0x0b2242, 0x2c5a92], light: [0.28, 0.38, 0.56],
};
const KEYS: [Key; 9] = [
    NIGHT,
    Key { hour: 5.2, ..NIGHT },
    Key {
        hour: 7., sky: [0x1f3f86, 0x4468ae, 0x9a8cbc, 0xeaa890, 0xffdca4], far: 0xc8a0a4, near: 0x3c5a48,
        cloud: [0x6a6496, 0xffc4a0], light: [0.95, 0.76, 0.72],
    },
    Key {
        hour: 9.5, sky: [0x2358ac, 0x3a78cc, 0x6aa6e4, 0xaed4f2, 0xe0f0f8], far: 0xc4dce6, near: 0x5a8a3c,
        cloud: [0x84a8d2, 0xffffff], light: [1., 1., 1.],
    },
    Key {
        hour: 15.5, sky: [0x2358ac, 0x3a78cc, 0x6aa6e4, 0xaed4f2, 0xe0f0f8], far: 0xc4dce6, near: 0x5a8a3c,
        cloud: [0x84a8d2, 0xffffff], light: [1., 1., 1.],
    },
    Key {
        hour: 18.2, sky: [0x6a4a5e, 0xc0683e, 0xf4983c, 0xffcc4c, 0xfff27c], far: 0xb8805e, near: 0x4a4020,
        cloud: [0x7a4652, 0xffb468], light: [1.02, 0.74, 0.5],
    },
    Key {
        hour: 19.8, sky: [0x262650, 0x54386a, 0xa84e60, 0xe07850, 0xf8b068], far: 0x7a4a62, near: 0x26283a,
        cloud: [0x3a2a54, 0xd0706a], light: [0.62, 0.5, 0.56],
    },
    Key { hour: 21.8, ..NIGHT },
    Key { hour: 24., ..NIGHT },
];

const PAINTS: [Paint; 23] = [
    Paint::Depth(0.9), Paint::Depth(0.72),
    // Grass, from its tips to its roots.
    Paint::Lit(0xc4dc7c, 0.08), Paint::Lit(0x9cc458, 0.06), Paint::Lit(0x78a844, 0.04), Paint::Lit(0x568838, 0.02), Paint::Lit(0x3c6a34, 0.),
    // The sword: red in light, red, red in shade, copper and its shade, steel, and the lines that light up.
    Paint::Lit(0xff6a62, 0.), Paint::Lit(0xd8262c, 0.), Paint::Lit(0x8e1420, 0.), Paint::Lit(0xa8543a, 0.),
    Paint::Lit(0x5c2c26, 0.), Paint::Lit(0x40363e, 0.), Paint::Lamp(0xd4f4ee, 0x52f6ee),
    // The wrecks: light, plate, shade, brass, and the hollow of an eye.
    Paint::Lit(0xa4b4b4, 0.06), Paint::Lit(0x5e7076, 0.04), Paint::Lit(0x303e46, 0.03), Paint::Lit(0xb08c50, 0.04), Paint::Lit(0x181e24, 0.),
    // Flowers.
    Paint::Lit(0xfff4f0, 0.), Paint::Lit(0xe8c4d4, 0.), Paint::Lit(0x8a7060, 0.), Paint::Lit(0xffffff, 0.),
];
const HILL: u8 = PAINT;
const GRASS: u8 = PAINT + 2;
const RED: u8 = PAINT + 7;
const COPPER: u8 = PAINT + 10;
const STEEL: u8 = PAINT + 12;
const LINE: u8 = PAINT + 13;
const WRECK: u8 = PAINT + 14;
const FLOWER: u8 = PAINT + 19;

/// A Nopon, round as they are, hopping to the right.
const NOPON: [&[&str]; 2] = [
    &["..oooo..", ".o#yy#o.", "oy####yo", "oy#yy#yo", ".oooooo.", "..o..o.."],
    &["..oooo..", ".o#yy#o.", "oy####yo", "oy#yy#yo", ".oooooo.", ".o....o."],
];

/// The sword in 460 by 840, painted in this order: what comes later covers what came before.
const PARTS: [(u8, Shape); 15] = [
    // The copper back, its shade first.
    (COPPER + 1, &[(76., 336.), (52., 372.), (44., 430.), (58., 490.), (98., 536.), (166., 578.), (198., 616.), (232., 706.), (258., 780.), (290., 830.), (330., 840.), (270., 660.), (190., 540.), (110., 480.), (86., 420.), (102., 352.)]),
    (COPPER, &[(76., 336.), (62., 380.), (58., 430.), (72., 480.), (112., 522.), (178., 562.), (214., 612.), (270., 780.), (300., 835.), (330., 840.), (270., 660.), (190., 540.), (110., 480.), (86., 420.), (102., 352.)]),
    // The handle, its back in the shade.
    (RED + 2, &[(66., 34.), (52., 60.), (66., 88.), (102., 92.), (124., 124.), (150., 186.), (172., 240.), (150., 246.), (182., 262.), (210., 262.), (130., 60.)]),
    (RED + 1, &[(74., 28.), (62., 50.), (120., 76.), (196., 262.), (240., 264.), (152., 72.), (140., 42.), (110., 32.)]),
    // From the guard round the ring.
    (RED + 2, &[(178., 258.), (160., 290.), (118., 326.), (128., 350.), (240., 330.), (236., 262.)]),
    (RED + 1, &[(206., 260.), (176., 304.), (150., 330.), (262., 330.), (264., 306.), (246., 280.), (236., 260.)]),
    // The front edge.
    (RED + 1, &[(236., 296.), (272., 322.), (290., 372.), (296., 410.), (290., 470.), (308., 560.), (340., 632.), (336., 656.), (352., 670.), (408., 836.), (372., 838.), (344., 760.), (306., 662.), (298., 610.), (264., 500.), (250., 420.)]),
    (RED, &[(262., 316.), (276., 330.), (292., 380.), (296., 420.), (290., 470.), (308., 560.), (338., 630.), (322., 630.), (292., 560.), (274., 470.), (278., 400.)]),
    // The blade: its inside in the shade, then the long edge.
    (RED + 2, &[(120., 480.), (264., 470.), (300., 612.), (312., 664.), (356., 790.), (350., 838.), (318., 838.), (250., 640.), (190., 540.)]),
    (RED + 1, &[(104., 474.), (150., 490.), (208., 520.), (246., 572.), (276., 650.), (336., 838.), (296., 834.), (228., 640.), (190., 566.), (120., 500.)]),
    // Two windows through the blade.
    (0, &[(224., 532.), (246., 540.), (274., 594.), (270., 622.), (252., 616.), (242., 584.)]),
    (0, &[(306., 738.), (334., 742.), (344., 784.), (322., 788.)]),
    (STEEL, &[(262., 476.), (274., 476.), (302., 606.), (326., 664.), (314., 668.), (292., 612.)]),
    // Where the light catches it.
    (RED, &[(128., 484.), (150., 488.), (196., 520.), (190., 530.), (140., 500.)]),
    (RED, &[(128., 44.), (140., 50.), (216., 250.), (206., 250.)]),
];
/// The lines that shine at night, and how wide they are.
const LINES: [(f64, Shape); 4] = [
    (11., &[(104., 40.), (130., 52.), (184., 186.), (236., 326.)]),
    (12., &[(118., 486.), (180., 524.), (224., 578.), (258., 660.), (322., 838.)]),
    (9., &[(264., 482.), (286., 556.), (304., 612.)]),
    (9., &[(308., 656.), (316., 694.), (336., 742.)]),
];

fn near(line: Shape, x: f64, y: f64) -> f64 {
    let to = |p: &[(f64, f64)]| {
        let ((ax, ay), (bx, by)) = (p[0], p[1]);
        let k = clamp(((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / ((bx - ax).powi(2) + (by - ay).powi(2)));
        (x - mix(ax, bx, k)).hypot(y - mix(ay, by, k))
    };
    line.windows(2).map(to).fold(f64::MAX, f64::min)
}

/// The colour number at a point of the sword; 0 is none.
fn sword(x: f64, y: f64, pixel: f64) -> u8 {
    let (ring, end) = ((x - 183.).hypot(y - 407.), (x - 90.).hypot(y - 55.));
    if ring < 62. || end < 9. {
        return 0;
    }
    if LINES.iter().any(|(wide, line)| near(line, x, y) < wide.max(pixel) / 2.) || (78. ..92.).contains(&ring) || (12. ..23.).contains(&end) {
        return LINE;
    }
    if ring < 104. {
        return if ring < 78. || x + y < 560. { RED + 1 } else { RED + 2 };
    }
    if end < 36. {
        return RED + 2;
    }
    PARTS.iter().rev().find(|(_, shape)| inside(shape, x, y)).map_or(0, |part| part.0)
}

struct Blade {
    x: f64,
    foot: i32,
    tall: f64,
    shade: u8,
}

pub struct Plain {
    stage: Stage,
    high: Bank,
    low: Bank,
    nebula: Vec<(usize, Rgb)>,
    blades: Vec<Blade>,
    sword: Vec<(i32, i32, u8)>,
    /// The middle of its ring, where it stands, and how big it is.
    ring: (i32, i32),
    foot: (i32, i32),
    size: f64,
}

impl Plain {
    pub fn new(w: i32, h: i32) -> Self {
        let horizon = h - LIFT - 40;
        let (wide, deep) = (w as f64, horizon as f64);
        let mut stage = Stage::new(w, h, horizon, &KEYS, &PAINTS);
        stage.land(|x| deep - 4. - fractal(x / 90., 3.) * 14. * smooth(0., 0.6, (x / wide - 0.4).abs() * 2.) - 2., HILL);
        stage.land(|x| deep - 1. - fractal(x / 60. + 40., 8.) * 5., HILL + 1);
        for y in horizon..h {
            for x in 0..w {
                let depth = (y - horizon) as f64 / (h - horizon) as f64;
                let n = noise(x as f64 / 2.2, y as f64 / 3.) * 2. + noise(x as f64 / 40., y as f64 / 9.) * 1.6;
                stage.set(x, y, GRASS + (depth * 2.4 + n - 0.6 + dither(x, y) * 0.8).floor().clamp(0., 4.) as u8);
            }
        }
        for (x, big) in [(0.215, 0.8), (0.3, 1.25)] {
            wreck(&mut stage, round(wide * x), horizon + 7, h as f64 / 320. * big);
        }

        let foot = (round(wide * 0.53), horizon + 17);
        let size = h as f64 * 0.39 / 840.;
        let place = |x: f64, y: f64| (foot.0 + round((x - 350.) * size), foot.1 + round((y - 830.) * size));
        let mut cells = vec![];
        let (left, top) = place(0., 0.);
        for y in top..=foot.1 {
            for x in left..left + round(460. * size) {
                let at = |v: i32, o: i32, zero: f64| (v - o) as f64 / size + zero;
                let cell = sword(at(x, foot.0, 350.), at(y, foot.1, 830.), 1. / size);
                if cell != 0 {
                    cells.push((x, y, cell));
                }
            }
        }

        let mut blades: Vec<Blade> = (0..w * 4)
            .map(|i| i as f64)
            .map(|i| {
                let near = hash(i, 21.).powf(0.8);
                Blade {
                    x: hash(i, 20.) * wide,
                    foot: horizon + 2 + round(near * (h - horizon) as f64),
                    tall: 3. + near * 9. + hash(i, 22.) * 5.,
                    shade: if hash(i, 24.) > 0.992 { FLOWER } else { GRASS + (hash(i, 23.) * 4.) as u8 },
                }
            })
            .collect();
        blades.sort_by_key(|b| b.foot);

        // Far gas in two colours, as only this sky has.
        let mut nebula = vec![];
        for (x, y, r, colour) in [(0.12, 0.1, 0.2, [60., 26., 130.]), (0.2, 0.6, 0.16, [84., 14., 44.]), (0.72, 0.28, 0.2, [30., 30., 84.])] {
            for py in 0..horizon {
                for px in 0..w {
                    let d = ((px as f64 - wide * x) / wide).hypot((py as f64 - deep * y) / wide) / r;
                    let v = (1. - d) * (fractal(px as f64 / 22., py as f64 / 18.) * 2.2 - 0.4);
                    if v > dither(px, py) * 0.3 {
                        nebula.push(((py * w + px) as usize, colour.map(|c| c * v)));
                    }
                }
            }
        }
        Plain {
            high: Bank::new(w, horizon, (74., 26.), 5.3, |v| 0.58 - 0.34 * smooth(0.3, 0.68, v)),
            low: Bank::new(w, horizon, (58., 24.), 11.7, |v| 0.2 + 0.44 * smooth(0.45, 0.74, v) - 0.1 * smooth(0.86, 1., v)),
            nebula,
            blades,
            sword: cells,
            ring: place(183., 407.),
            foot,
            size,
            stage,
        }
    }

    fn sword(&mut self) {
        let Stage { canvas, lut, now, lamps, .. } = &mut self.stage;
        // A gleam runs down it every nine seconds.
        let gleam = *now % 9. * 260. - 200.;
        let pulse = 0.82 + 0.18 * (*now * 1.3).sin();
        let light = [60., 235., 225.];
        canvas.glow(self.ring.0 as f64, self.ring.1 as f64, round(210. * self.size), light, 0.42 * *lamps * pulse);
        for (x, y, cell) in &self.sword {
            canvas.put(*x as f64, *y as f64, lut[*cell as usize]);
            let along = ((y - self.foot.1) as f64 + (x - self.foot.0) as f64 * 0.5) / self.size + 830. - gleam;
            let inside = *x >= 0 && *x < canvas.width && *y >= 0;
            if inside && along.abs() < 34. && *cell != STEEL {
                canvas.add((y * canvas.width + x) as usize, [70.; 3]);
            }
        }
        canvas.glow(self.ring.0 as f64, self.ring.1 as f64, round(130. * self.size), light, 0.14 * *lamps * pulse);
    }
}

fn wreck(stage: &mut Stage, x: i32, foot: i32, big: f64) {
    let r = 15. * big;
    for j in -round(r * 1.1)..=0 {
        for i in -round(r * 1.5)..=round(r * 1.6) {
            let (px, py) = (i as f64 / r, j as f64 / r);
            // A hull, and a snout that hangs over to the right.
            let hull = (px / 1.05).powi(2) + (py / 0.8).powi(2) < 0.95 + noise(px * 4. + big, py * 4.) * 0.2;
            let snout = ((px - 0.65) / 0.75).powi(2) + ((py + 0.72) / 0.3).powi(2) < 0.9;
            if !hull && !snout {
                continue;
            }
            let eye = (px - 0.08).hypot(py + 0.52);
            let shade = 1.4 + py * 1.3 - px * 0.5 + noise(px * 5., py * 5. + big) * 0.9 + dither(x + i, foot + j) * 0.7;
            let cell = if eye < 0.17 { 4 } else if eye < 0.29 { 3 } else { shade.floor().clamp(0., 2.) as u8 };
            stage.set(x + i, foot + j, WRECK + cell);
        }
    }
}

impl Scene for Plain {
    fn canvas(&self) -> &Canvas {
        &self.stage.canvas
    }

    fn tick(&mut self, h: f64, dt: f64) {
        self.stage.begin(h, dt);
        let (now, night, lamps, horizon) = (self.stage.now, self.stage.night, self.stage.lamps, self.stage.horizon);
        let (wide, tall) = (self.stage.canvas.width as f64, self.stage.canvas.height as f64);
        if night > 0. {
            for (i, c) in &self.nebula {
                if is_sky(&self.stage.back, *i) {
                    self.stage.canvas.add(*i, c.map(|c| c * night));
                }
            }
        }
        self.stage.canvas.sun(&self.stage.back, horizon, 0.74, h, None);
        self.stage.meteor();
        self.high.draw(&mut self.stage, 1.1);
        self.low.draw(&mut self.stage, 0.6);

        let mut stands = false;
        for i in 0..self.blades.len() {
            if !stands && self.blades[i].foot >= self.foot.1 {
                stands = true;
                self.sword();
            }
            let Blade { x, foot, tall, shade } = self.blades[i];
            // The wind goes over the plain in gusts.
            let gust = noise(x / 46. - now * 0.9, foot as f64 / 30.) * 1.5 - 0.3;
            let lean = (gust + (now * 2.2 + x).sin() * 0.16) * tall * 0.42;
            for j in 0..round(tall) {
                let k = j as f64 / tall;
                let cell = match shade {
                    FLOWER => if k > 0.7 { FLOWER + (j & 1) as u8 } else { FLOWER + 2 },
                    _ => (shade + 2 - round(k * 2.) as u8).min(GRASS + 4),
                };
                self.stage.canvas.put(x + lean * k * k, (foot - j) as f64, self.stage.lut[cell as usize]);
            }
        }
        // The light of the sword on the grass about it.
        let r = round(230. * self.size);
        self.stage.canvas.glow((self.foot.0 - 6) as f64, self.foot.1 as f64, r, [40., 190., 130.], 0.34 * lamps);

        // Seeds by day; by night, sparks that rise from the grass.
        for i in 0..22 {
            let i = i as f64;
            let life = (now * (0.05 + hash(i, 31.) * 0.05) + hash(i, 30.)) % 1.;
            let sway = (now * 0.8 + i).sin() * 5.;
            if lamps < 0.5 {
                let (x, y) = ((hash(i, 32.) + life) % 1. * wide, tall - 30. - hash(i, 33.) * 80. + sway);
                self.stage.canvas.put(x, y, self.stage.lut[(FLOWER + 3) as usize]);
            } else {
                let (x, y) = (hash(i, 32.) * wide + sway, tall - 16. - hash(i, 33.) * 40. - life * 70.);
                let power = (life * std::f64::consts::PI).sin() * lamps;
                self.stage.canvas.glow(x, y, 3, [70., 230., 190.], power);
            }
        }

        // A Nopon hops across the plain, now and then, the way they do.
        let t = now % 36.;
        if t < 14. {
            let k = (self.stage.canvas.height as f64 / 180.).clamp(1.5, 2.6);
            let x = -16. + t / 14. * (wide + 32.);
            let hop = (t * 7.).sin().abs() * 7. * k;
            let y = horizon as f64 + 18. - hop;
            let rows = NOPON[(t * 7.) as usize & 1];
            let fur = pack(mix3([240., 176., 64.], [140., 96., 44.], night));
            let eye = pack([36., 24., 16.]);
            for (j, row) in rows.iter().enumerate() {
                for (i, c) in row.bytes().enumerate() {
                    if c == b'.' {
                        continue;
                    }
                    let colour = if c == b'#' { eye } else { fur };
                    for a in 0..round(k) {
                        for b in 0..round(k) {
                            self.stage.canvas.put(x + i as f64 * k + a as f64, y + j as f64 * k + b as f64, colour);
                        }
                    }
                }
            }
        }
    }
}
