mod art;
mod city;
mod dunes;
mod hill;
mod lake;
mod plain;
mod scenes;
mod stage;
mod valley;

#[cfg(target_os = "macos")]
mod mac;

fn main() {
    #[cfg(target_os = "macos")]
    mac::run();
}
