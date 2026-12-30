//! The scenes there are, and how a screen gets one.

use crate::art::{Scene, LOWEST};
use crate::city::City;
use crate::dunes::Dunes;
use crate::hill::Hill;
use crate::lake::Lake;
use crate::plain::Plain;
use crate::valley::Valley;

/// What a scene is kept as, what the menu calls it, and how it is made.
pub type Kind = (&'static str, &'static str, fn(i32, i32) -> Box<dyn Scene>);
pub const SCENES: [Kind; 6] = [
    ("valley", "Valley", |w, h| Box::new(Valley::new(w, h))),
    ("plain", "Sword Plain", |w, h| Box::new(Plain::new(w, h))),
    ("lake", "Deer Lake", |w, h| Box::new(Lake::new(w, h))),
    ("dunes", "Dunes", |w, h| Box::new(Dunes::new(w, h))),
    ("city", "City", |w, h| Box::new(City::new(w, h))),
    ("hill", "Wolf Hill", |w, h| Box::new(Hill::new(w, h))),
];

/// A scene for a screen of `width` by `height` points, and how many points each of its pixels takes.
pub fn open(kind: &Kind, width: f64, height: f64, dpr: f64) -> (Box<dyn Scene>, f64) {
    let scale = (((height / 300.).min(width / 190.).clamp(2., 8.) * dpr + 0.5).floor()).max(1.) / dpr;
    ((kind.2)((width / scale).ceil() as i32, ((height / scale).ceil() as i32).max(LOWEST)), scale)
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
            for screen in [(1728., 1117., 2.), (3440., 1440., 1.), (1080., 1920., 1.), (800., 600., 1.5), (640., 200., 1.)] {
                let (mut scene, _) = open(kind, screen.0, screen.1, screen.2);
                for half in 0..48 {
                    let hour = half as f64 / 2.;
                    scene.tick(hour, 3.7);
                    assert!(scene.canvas().pixels.iter().all(|p| p >> 24 == 255), "a hole in {} at {hour} on {screen:?}", kind.0);
                }
            }
        }
    }

    #[test]
    fn noon_is_brighter_than_night() {
        for kind in &SCENES {
            let light = |hour| at(kind, hour, (1728., 1117., 2.)).canvas().pixels.iter().map(|p| (p >> 8 & 255) as u64).sum::<u64>();
            assert!(light(12.5) > light(3.) * 2, "{}", kind.0);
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
                let mut file = format!("P6 {} {} 255\n", c.width, c.height).into_bytes();
                file.extend(c.pixels.iter().flat_map(|p| p.to_le_bytes().into_iter().take(3)));
                std::fs::write(format!("target/pictures/{}-{hour}.ppm", kind.0), file).unwrap();
            }
            println!("{}: {:.2} ms a frame", kind.0, spent / 360.);
        }
    }
}
