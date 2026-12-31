//! What Scenes.java calls. The window and the picker are Android's own, in Java beside this.

use crate::scenes::{self, Player, SCENES};
use std::ffi::{c_char, c_int, c_void, CString};
use std::ptr::{copy_nonoverlapping, null_mut};

/// JNI's table of functions, by their place in it.
type Env = *mut *const [*const c_void; 233];
type Object = *mut c_void;

const NEW_STRING_UTF: usize = 167;

#[repr(C)]
#[derive(Default)]
struct BitmapInfo {
    width: u32,
    height: u32,
    stride: u32,
    format: i32,
    flags: u32,
}
const RGBA_8888: i32 = 1;

#[link(name = "jnigraphics")]
extern "C" {
    fn AndroidBitmap_getInfo(env: Env, bitmap: Object, info: *mut BitmapInfo) -> c_int;
    fn AndroidBitmap_lockPixels(env: Env, bitmap: Object, pixels: *mut *mut c_void) -> c_int;
    fn AndroidBitmap_unlockPixels(env: Env, bitmap: Object) -> c_int;
}

/// The id, name and line of a scene, a row each; null after the last scene.
///
/// # Safety
/// Here and below, only Java calls this, with what JNI gives it, and `player` is one that `open`
/// gave and `close` did not take yet, used by one thread at a time.
#[no_mangle]
unsafe extern "system" fn Java_com_joaomelorodrigues_rustwallpapers_Scenes_about(env: Env, _: Object, scene: c_int) -> Object {
    let Some(kind) = SCENES.get(scene as usize) else { return null_mut() };
    let text = CString::new([kind.id, kind.name, kind.line].join("\n")).unwrap_or_default();
    let new: extern "system" fn(Env, *const c_char) -> Object = std::mem::transmute((**env)[NEW_STRING_UTF]);
    new(env, text.as_ptr())
}

/// A scene for a surface of `width` by `height` of its pixels, `density` of them to a point.
#[no_mangle]
extern "system" fn Java_com_joaomelorodrigues_rustwallpapers_Scenes_open(_: Env, _: Object, scene: c_int, width: c_int, height: c_int, density: f32) -> i64 {
    let (kind, dpr) = (SCENES.get(scene as usize).unwrap_or(&SCENES[0]), density as f64);
    let (scene, _) = scenes::open(kind, width as f64 / dpr, height as f64 / dpr, dpr);
    Box::into_raw(Box::new(Player::new(scene))) as i64
}

#[no_mangle]
unsafe extern "system" fn Java_com_joaomelorodrigues_rustwallpapers_Scenes_width(_: Env, _: Object, player: i64) -> c_int {
    (*(player as *mut Player)).scene.canvas().width
}

#[no_mangle]
unsafe extern "system" fn Java_com_joaomelorodrigues_rustwallpapers_Scenes_height(_: Env, _: Object, player: i64) -> c_int {
    (*(player as *mut Player)).scene.canvas().height
}

/// Draws the next frame on `bitmap`, and says whether there is one: see `Player::step`.
#[no_mangle]
unsafe extern "system" fn Java_com_joaomelorodrigues_rustwallpapers_Scenes_step(
    env: Env, _: Object, player: i64, bitmap: Object, hour: f64, visible: bool, calm: bool,
) -> bool {
    let player = &mut *(player as *mut Player);
    if !player.step(visible, calm, || hour) {
        return false;
    }
    let canvas = player.scene.canvas();
    let (mut info, mut to) = (BitmapInfo::default(), null_mut());
    let fits = AndroidBitmap_getInfo(env, bitmap, &mut info) == 0
        && (info.width, info.height, info.stride, info.format) == (canvas.width as u32, canvas.height as u32, canvas.width as u32 * 4, RGBA_8888);
    if !fits || AndroidBitmap_lockPixels(env, bitmap, &mut to) != 0 {
        return false;
    }
    copy_nonoverlapping(canvas.pixels.as_ptr(), to.cast(), canvas.pixels.len());
    AndroidBitmap_unlockPixels(env, bitmap) == 0
}

#[no_mangle]
unsafe extern "system" fn Java_com_joaomelorodrigues_rustwallpapers_Scenes_close(_: Env, _: Object, player: i64) {
    drop(Box::from_raw(player as *mut Player));
}
