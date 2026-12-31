//! The scenes of the app as they are, for the page to draw on its canvases.

#[path = "../../../src/art.rs"]
mod art;
#[path = "../../../src/city.rs"]
mod city;
#[path = "../../../src/dunes.rs"]
mod dunes;
#[path = "../../../src/grove.rs"]
mod grove;
#[path = "../../../src/hill.rs"]
mod hill;
#[path = "../../../src/lake.rs"]
mod lake;
#[path = "../../../src/plain.rs"]
mod plain;
#[path = "../../../src/stage.rs"]
mod stage;
#[path = "../../../examples/new/starter.rs"]
mod starter;
#[path = "../../../src/valley.rs"]
mod valley;

use art::Scene;

/// A scene by its place in `KINDS` of scenes.js, which gives it back with `close`.
#[no_mangle]
pub extern "C" fn open(kind: u32, width: i32, height: i32) -> *mut Box<dyn Scene> {
    let scene: Box<dyn Scene> = match kind {
        0 => Box::new(valley::Valley::new(width, height)),
        1 => Box::new(plain::Plain::new(width, height)),
        2 => Box::new(grove::Grove::new(width, height)),
        3 => Box::new(lake::Lake::new(width, height)),
        4 => Box::new(dunes::Dunes::new(width, height)),
        5 => Box::new(city::City::new(width, height)),
        6 => Box::new(hill::Hill::new(width, height)),
        _ => Box::new(starter::Starter::new(width, height)),
    };
    Box::into_raw(Box::new(scene))
}

/// # Safety
/// Here and below, `scene` is one that `open` gave and `close` did not take yet.
#[no_mangle]
pub unsafe extern "C" fn settle(scene: *mut Box<dyn Scene>, hour: f64) {
    (*scene).settle(hour);
}

/// Draws a frame, and says where its pixels are: four bytes each, red, green, blue and 255.
#[no_mangle]
pub unsafe extern "C" fn tick(scene: *mut Box<dyn Scene>, hour: f64, dt: f64) -> *const u32 {
    (*scene).tick(hour, dt);
    (*scene).canvas().pixels.as_ptr()
}

#[no_mangle]
pub unsafe extern "C" fn close(scene: *mut Box<dyn Scene>) {
    drop(Box::from_raw(scene));
}
