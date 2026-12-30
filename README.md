# Pixel Valley

A pixel-art valley behind your desktop icons, on your own clock: the sun crosses the sky, the lamps
come on, and someone goes through their day in it. The scene comes from
[myselfmanager.com](https://myselfmanager.com/).

It is drawn as it runs, fifteen times a second, with no images, video or browser. It uses no
network, and stops while windows cover it. For now it runs on macOS 13 or later; Windows is next.

The icon in the menu bar pauses it, starts it at login, or quits.

## Build

Needs Rust, through rustup.

```sh
cargo run --release     # run it
cargo test --release    # check the drawing
scripts/build-mac.sh    # the app and its .dmg, in dist/
```

- `src/valley.rs` draws the valley, the same on every system.
- `src/mac.rs` puts it behind the icons, on every screen, and has the menu.

MIT licence.
