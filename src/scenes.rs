//! The scenes there are, and how a screen gets one.

use crate::art::{Scene, LOWEST};
use crate::autumn::Autumn;
use crate::bonfire::Bonfire;
use crate::church::Church;
use crate::city::City;
use crate::diamond::Diamond;
use crate::dunes::Dunes;
use crate::energy::Energy;
use crate::falls::Falls;
use crate::frost::Frost;
use crate::grove::Grove;
use crate::hill::Hill;
use crate::katana::Katana;
use crate::lagoon::Lagoon;
use crate::lake::Lake;
use crate::lavender::Lavender;
use crate::lisbon::Lisbon;
use crate::nail::Nail;
use crate::newyork::NewYork;
use crate::paris::Paris;
use crate::plain::Plain;
use crate::rio::Rio;
use crate::savanna::Savanna;
use crate::tokyo::Tokyo;
use crate::valley::Valley;
use crate::witcher::Witcher;
use std::time::Instant;

/// Fifteen frames a second: the look of the thing, and kind to a battery.
pub const FRAME: f64 = 1. / 15.;
/// Standing still, one a minute, for the light.
const STILL: f64 = 60.;

pub struct Kind {
    /// What it is kept as. Never changes.
    pub id: &'static str,
    pub name: &'static str,
    /// One of `GROUPS`.
    pub group: &'static str,
    pub line: &'static str,
    /// What else it is looked for by, such as the game it comes from.
    words: &'static str,
    make: fn(i32, i32) -> Box<dyn Scene>,
}

impl Kind {
    /// Whether the picker has it: all of a group, or, once there is a text to look for, what that finds in any group.
    pub fn is_in(&self, group: usize, text: &str) -> bool {
        if text.trim().is_empty() {
            return group == 0 || self.group == GROUPS[group];
        }
        // Every word of the text begins one of the scene's.
        let own = [self.name, self.group, self.line, self.words].join(" ").to_lowercase();
        text.to_lowercase().split_whitespace().all(|part| own.split(' ').any(|word| word.starts_with(part)))
    }
}

/// The groups of the picker, in its order; the first has every scene.
pub const GROUPS: [&str; 5] = ["All", "Cities", "Games", "Landscapes", "Slow Life"];

pub const SCENES: [Kind; 25] = [
    Kind {
        id: "valley", name: "Valley", group: "Slow Life", line: "Someone's whole day by a lake",
        words: "house camp fire walk", make: |w, h| Box::new(Valley::new(w, h)),
    },
    Kind {
        id: "plain", name: "Monado Plain", group: "Games", line: "A red sword in the wind",
        words: "xenoblade chronicles shulk gaur nintendo", make: |w, h| Box::new(Plain::new(w, h)),
    },
    Kind {
        id: "grove", name: "Master Sword Pedestal", group: "Games", line: "An old sword in a ray of light",
        words: "the legend of zelda botw breath of the wild link korok forest nintendo", make: |w, h| Box::new(Grove::new(w, h)),
    },
    Kind {
        id: "church", name: "Buster Sword Church", group: "Games", line: "A great blade among the lilies",
        words: "final fantasy vii 7 ff7 ffvii cloud aerith flowers square enix", make: |w, h| Box::new(Church::new(w, h)),
    },
    Kind {
        id: "bonfire", name: "Coiled Sword Bonfire", group: "Games", line: "A twisted sword in the ash",
        words: "dark souls iii 3 ds3 fire eclipse fromsoftware", make: |w, h| Box::new(Bonfire::new(w, h)),
    },
    Kind {
        id: "frost", name: "Frostmourne", group: "Games", line: "A cursed sword in the ice",
        words: "warcraft wow world of arthas lich king sword snow aurora blizzard", make: |w, h| Box::new(Frost::new(w, h)),
    },
    Kind {
        id: "diamond", name: "Diamond Sword Hill", group: "Games", line: "A diamond sword on blocky hills",
        words: "minecraft mojang steve blocks cubes voxel survival crafting microsoft", make: |w, h| Box::new(Diamond::new(w, h)),
    },
    Kind {
        id: "energy", name: "Energy Sword Ring", group: "Games", line: "Two blades of light under the ring",
        words: "halo combat evolved infinite master chief arbiter elite covenant forerunner ringworld plasma xbox", make: |w, h| Box::new(Energy::new(w, h)),
    },
    Kind {
        id: "katana", name: "Sakai Katana Field", group: "Games", line: "A katana in the autumn wind",
        words: "ghost of tsushima jin samurai sword japan pampas maple torii sucker punch playstation", make: |w, h| Box::new(Katana::new(w, h)),
    },
    Kind {
        id: "nail", name: "Nail in the City of Tears", group: "Games", line: "A nail in the rain",
        words: "hollow knight sword hallownest team cherry silksong underground", make: |w, h| Box::new(Nail::new(w, h)),
    },
    Kind {
        id: "witcher", name: "Silver Sword of Geralt", group: "Games", line: "A silver sword on a windy hill",
        words: "the witcher 3 iii wild hunt rivia wolf medallion velen cd projekt red tw3", make: |w, h| Box::new(Witcher::new(w, h)),
    },
    Kind {
        id: "lake", name: "Deer Lake", group: "Landscapes", line: "A deer above the water",
        words: "mountains forest animal", make: |w, h| Box::new(Lake::new(w, h)),
    },
    Kind {
        id: "dunes", name: "Dunes", group: "Landscapes", line: "A caravan on the sand",
        words: "desert camels", make: |w, h| Box::new(Dunes::new(w, h)),
    },
    Kind {
        id: "city", name: "London", group: "Cities", line: "The clock tells the time",
        words: "england uk big ben westminster parliament thames eye shard st pauls bus taxi city", make: |w, h| Box::new(City::new(w, h)),
    },
    Kind {
        id: "lisbon", name: "Lisbon", group: "Cities", line: "A yellow tram climbs the hill",
        words: "lisboa portugal castle bridge tagus tejo alfama city", make: |w, h| Box::new(Lisbon::new(w, h)),
    },
    Kind {
        id: "paris", name: "Paris", group: "Cities", line: "A tower of gold above the Seine",
        words: "eiffel france french river bridge haussmann boats city", make: |w, h| Box::new(Paris::new(w, h)),
    },
    Kind {
        id: "newyork", name: "New York", group: "Cities", line: "The lights beyond Brooklyn Bridge",
        words: "nyc ny manhattan usa america empire state chrysler skyline river taxi city", make: |w, h| Box::new(NewYork::new(w, h)),
    },
    Kind {
        id: "tokyo", name: "Tokyo", group: "Cities", line: "An orange tower among the blossom",
        words: "japan fuji sakura cherry train neon canal city", make: |w, h| Box::new(Tokyo::new(w, h)),
    },
    Kind {
        id: "rio", name: "Rio de Janeiro", group: "Cities", line: "A cable car over the bay",
        words: "brazil brasil sugarloaf corcovado christ redeemer guanabara copacabana beach city", make: |w, h| Box::new(Rio::new(w, h)),
    },
    Kind {
        id: "hill", name: "Wolf Hill", group: "Landscapes", line: "A wolf under a big moon",
        words: "howl animal", make: |w, h| Box::new(Hill::new(w, h)),
    },
    Kind {
        id: "savanna", name: "Savanna", group: "Landscapes", line: "Elephants pass a great acacia",
        words: "africa kilimanjaro giraffe safari serengeti kenya tanzania sunset", make: |w, h| Box::new(Savanna::new(w, h)),
    },
    Kind {
        id: "falls", name: "Rainforest Falls", group: "Landscapes", line: "A great fall in the jungle",
        words: "waterfall water rainbow parrot macaw toucan tropical", make: |w, h| Box::new(Falls::new(w, h)),
    },
    Kind {
        id: "lavender", name: "Lavender Fields", group: "Landscapes", line: "Purple rows to an old farmhouse",
        words: "provence france ventoux flowers summer", make: |w, h| Box::new(Lavender::new(w, h)),
    },
    Kind {
        id: "lagoon", name: "Lagoon", group: "Landscapes", line: "Palms and a hut above the water",
        words: "tropical island bora beach sea ocean turtle canoe", make: |w, h| Box::new(Lagoon::new(w, h)),
    },
    Kind {
        id: "autumn", name: "Autumn River", group: "Landscapes", line: "A red bridge among the maples",
        words: "fall forest covered heron leaves", make: |w, h| Box::new(Autumn::new(w, h)),
    },
];

/// A scene for a screen of `width` by `height` points, and how many points each of its pixels takes.
pub fn open(kind: &Kind, width: f64, height: f64, dpr: f64) -> (Box<dyn Scene>, f64) {
    let scale = (((height / 300.).min(width / 190.).clamp(2., 8.) * dpr + 0.5).floor()).max(1.) / dpr;
    ((kind.make)((width / scale).ceil() as i32, ((height / scale).ceil() as i32).max(LOWEST)), scale)
}

/// The scene on one screen, and when it is time to draw it.
pub struct Player {
    pub scene: Box<dyn Scene>,
    /// When it was last drawn; never, or not since it was covered, is `None`.
    drawn: Option<Instant>,
}

impl Player {
    pub fn new(scene: Box<dyn Scene>) -> Self {
        Player { scene, drawn: None }
    }

    /// Draws the next frame, and says whether there is one. A `calm` scene only follows the light.
    pub fn step(&mut self, visible: bool, calm: bool, hour: impl Fn() -> f64) -> bool {
        // Nothing at all while windows cover the screen.
        if !visible {
            self.drawn = None;
            return false;
        }
        let since = self.drawn.map(|t| t.elapsed().as_secs_f64());
        if calm && since.is_some_and(|s| s < STILL) {
            return false;
        }
        let hour = hour();
        if since.is_none() {
            self.scene.settle(hour);
        }
        self.scene.tick(hour, if calm { 0. } else { since.unwrap_or(0.).min(0.2) });
        self.drawn = Some(Instant::now());
        true
    }
}

/// A scene on its card in the picker, at the hour of the slider. Under the pointer its day goes by.
pub struct Preview {
    pub scene: Box<dyn Scene>,
    hour: f64,
    ahead: f64,
}

/// How big a card's picture is, in points and in pixels of the scene.
pub const CARD: (i32, i32) = (256, 160);

impl Preview {
    pub fn new(kind: &Kind, hour: f64) -> Self {
        let mut scene = (kind.make)(CARD.0, CARD.1);
        scene.settle(hour);
        // There is a picture from the start: where nothing is to move, it is the only one.
        scene.tick(hour, 0.);
        Preview { scene, hour, ahead: 0. }
    }

    pub fn step(&mut self, hour: f64, dt: f64, pointed: bool) {
        let back = !pointed && self.ahead > 0.;
        self.ahead = if pointed { self.ahead + dt * 2. } else { 0. };
        // Back from its day, or put at another hour.
        if back || hour != self.hour {
            self.hour = hour;
            self.scene.settle(hour % 24.);
        }
        self.scene.tick((hour + self.ahead) % 24., dt);
    }
}

/// An hour as people read it: 19.5 is 19:30.
pub fn clock(hour: f64) -> String {
    // A sum of floats can end just under its minute.
    let minutes = (hour * 60. + 1e-6) as i32;
    format!("{}:{:02}", minutes / 60 % 24, minutes % 60)
}

/// The scene kept under this name; the first, if there is none.
pub fn named(id: Option<&str>) -> &'static Kind {
    SCENES.iter().find(|kind| Some(kind.id) == id).unwrap_or(&SCENES[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(kind: &Kind, hour: f64, screen: (f64, f64, f64)) -> Box<dyn Scene> {
        let (mut scene, _) = open(kind, screen.0, screen.1, screen.2);
        scene.settle(hour);
        scene.tick(hour, 0.);
        scene
    }

    #[test]
    fn every_scene_fills_every_screen_at_every_hour() {
        for kind in &SCENES {
            for screen in [(1728., 1117., 2.), (3440., 1440., 1.), (1080., 1920., 1.), (800., 600., 1.5), (640., 200., 1.), (360., 780., 3.)] {
                let (mut scene, _) = open(kind, screen.0, screen.1, screen.2);
                for half in 0..48 {
                    let hour = half as f64 / 2.;
                    scene.tick(hour, 3.7);
                    assert!(scene.canvas().pixels.iter().all(|p| p >> 24 == 255), "a hole in {} at {hour} on {screen:?}", kind.id);
                }
            }
        }
    }

    #[test]
    fn every_scene_is_in_a_group_and_no_group_is_empty() {
        for kind in &SCENES {
            assert!(GROUPS[1..].contains(&kind.group), "{}", kind.id);
        }
        assert!(GROUPS[1..].iter().all(|group| SCENES.iter().any(|kind| kind.group == *group)));
    }

    #[test]
    fn every_scene_has_an_id_and_a_name_of_its_own() {
        for (i, one) in SCENES.iter().enumerate() {
            assert!(SCENES[..i].iter().all(|other| other.id != one.id && other.name.to_lowercase() != one.name.to_lowercase()), "{}", one.name);
        }
    }

    #[test]
    fn a_text_finds_scenes_by_name_game_and_group() {
        let found = |text| SCENES.iter().filter(|kind| kind.is_in(3, text)).map(|kind| kind.id).collect::<Vec<_>>();
        for (text, id) in [
            ("zelda", "grove"), ("The Legend of Zelda", "grove"), ("Final Fantasy VII", "church"), ("ff7", "church"), (" DARK  souls ", "bonfire"),
            ("warcraft", "frost"), ("xeno", "plain"), ("wolf", "hill"), ("sword", "church"), ("games", "frost"),
            ("minecraft", "diamond"), ("The Witcher 3", "witcher"), ("halo", "energy"), ("ghost of tsushima", "katana"), ("hollow knight", "nail"), ("london", "city"), ("lisboa", "lisbon"), ("new york", "newyork"),
        ] {
            assert!(found(text).contains(&id), "{text}");
        }
        assert!(!found("zelda").contains(&"church"));
        assert!(found("zelda wolf").is_empty());
        // Nothing to look for: the group.
        assert!(SCENES.iter().all(|kind| found("  ").contains(&kind.id) == (kind.group == GROUPS[3])));
    }

    #[test]
    fn a_card_goes_through_the_day_and_comes_back() {
        for kind in &SCENES {
            let mut card = Preview::new(kind, 23.);
            (0..300).for_each(|_| card.step(23., FRAME, true));
            card.step(23., FRAME, false);
            assert_eq!(card.ahead, 0.);
            assert!(card.scene.canvas().pixels.iter().all(|p| p >> 24 == 255), "a hole in {}", kind.id);
        }
    }

    #[test]
    fn a_card_shows_the_hour_it_is_put_at() {
        for kind in &SCENES {
            let mut card = Preview::new(kind, 3.);
            card.step(24., 0., false);
            assert!(card.scene.canvas().pixels == Preview::new(kind, 0.).scene.canvas().pixels, "{} at 24:00", kind.id);
            card.step(12.5, 0., false);
            assert!(card.scene.canvas().pixels == Preview::new(kind, 12.5).scene.canvas().pixels, "{} at noon", kind.id);
        }
    }

    #[test]
    fn the_clock_reads_as_people_do() {
        assert_eq!([0., 9.05, 19.5, 24.].map(clock), ["0:00", "9:03", "19:30", "0:00"]);
    }

    #[test]
    fn noon_is_brighter_than_night() {
        for kind in &SCENES {
            let light = |hour| at(kind, hour, (1728., 1117., 2.)).canvas().pixels.iter().map(|p| (p >> 8 & 255) as u64).sum::<u64>();
            assert!(light(12.5) > light(3.) * 2, "{}", kind.id);
        }
    }

    /// The sum of a frame that was compared, pixel by pixel, with the JavaScript the valley comes from.
    #[test]
    #[cfg(target_os = "macos")]
    fn the_valley_is_still_the_same_picture() {
        let valley = at(&SCENES[0], 12.6, (1728., 1117., 2.));
        let sum = valley.canvas().pixels.iter().fold(0u32, |sum, p| sum.wrapping_mul(31).wrapping_add(*p));
        assert_eq!(sum, 516115157);
    }

    /// Every scene at six hours, in target/pictures, to look at: cargo test --release pictures -- --ignored --nocapture
    #[test]
    #[ignore]
    fn pictures() {
        std::fs::create_dir_all("target/pictures").unwrap();
        for kind in &SCENES {
            let mut spent = 0.;
            for hour in [3., 7.2, 12.6, 18.2, 19.8, 22.] {
                let mut scene = at(kind, hour, (1728., 1117., 2.));
                let started = std::time::Instant::now();
                (0..60).for_each(|_| scene.tick(hour, 1. / 15.));
                spent += started.elapsed().as_secs_f64() * 1000.;
                let c = scene.canvas();
                // A bitmap, which every system opens: what it is, its size, and then blue, green, red and nothing.
                let size = 54 + c.pixels.len() as u32 * 4;
                let mut file = b"BM".to_vec();
                file.extend([size, 0, 54, 40, c.width as u32, -c.height as u32, 32 << 16 | 1, 0, 0, 0, 0, 0, 0].iter().flat_map(|n| n.to_le_bytes()));
                file.extend(c.pixels.iter().flat_map(|p| (p.swap_bytes() >> 8).to_le_bytes()));
                std::fs::write(format!("target/pictures/{}-{hour}.bmp", kind.id), file).unwrap();
            }
            println!("{}: {:.2} ms a frame", kind.id, spent / 360.);
        }
    }
}
