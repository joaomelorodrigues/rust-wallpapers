#![cfg_attr(not(test), windows_subsystem = "windows")]

mod art;
mod autumn;
mod bonfire;
mod church;
mod city;
mod diamond;
mod dunes;
mod energy;
mod falls;
mod frost;
mod grove;
mod hill;
mod katana;
mod lagoon;
mod lake;
mod lavender;
mod lisbon;
mod nail;
mod newyork;
mod paris;
mod plain;
mod rio;
mod savanna;
mod scenes;
mod stage;
mod tokyo;
mod valley;
mod witcher;

#[cfg(target_os = "macos")]
mod mac;
#[cfg(windows)]
mod windows;

fn main() {
    #[cfg(target_os = "macos")]
    mac::run();
    #[cfg(windows)]
    windows::run();
}
