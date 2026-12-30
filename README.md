# Pixel Valley

Pixel-art scenes behind your desktop icons, on your own clock: the sun crosses the sky, the lamps
come on, the stars come out.

- **Valley**: someone goes through their day in it. From [myselfmanager.com](https://myselfmanager.com/).
- **Sword Plain**: a red sword in the grass, whose lines light up at night. A fan's homage to
  Xenoblade Chronicles, drawn from scratch; not made or approved by Nintendo or Monolith Soft.
- **Deer Lake**: a deer that grazes above a mountain lake.
- **Dunes**: a caravan that goes over them.
- **City**: a clock tower that tells the time, and windows that go dark as people go to bed.
- **Wolf Hill**: a wolf that howls under a very big moon.

It is drawn as it runs, fifteen times a second, with no images, video or browser. It uses no
network, and stops while windows cover it. For now it runs on macOS 13 or later; Windows is next.

The icon in the menu bar changes the scene, pauses it, starts it at login, or quits.

## Build

Needs Rust, through rustup.

```sh
cargo run --release     # run it
cargo test --release    # check the drawing
scripts/build-mac.sh    # the app and its .dmg, in dist/
```

- `src/scenes.rs` lists the scenes, and each has a file of its own, the same on every system.
- `src/stage.rs` and `src/art.rs` are what they are drawn with.
- `cargo test --release pictures -- --ignored` draws them all at six hours, in `target/pictures`.
- `src/mac.rs` puts it behind the icons, on every screen, and has the menu.

MIT licence.
