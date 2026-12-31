#![cfg_attr(not(test), windows_subsystem = "windows")]

mod art;
mod bonfire;
mod church;
mod city;
mod dunes;
mod frost;
mod grove;
mod hill;
mod lake;
mod plain;
mod scenes;
mod stage;
mod valley;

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
