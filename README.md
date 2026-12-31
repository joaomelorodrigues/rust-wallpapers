# Rust Wallpapers

Live pixel-art wallpapers for Mac and Windows, made in [Rust](https://www.rust-lang.org/). They move
behind your desktop icons, on your own clock: the sun crosses the sky, the lamps come on, the stars
come out.

- **Valley**: someone goes through their day in it.
- **Monado Plain**: a red sword in the grass, whose lines light up at night. A fan's homage to
  Xenoblade Chronicles, drawn from scratch; not made or approved by Nintendo or Monolith Soft.
- **Master Sword Pedestal**: the Master Sword in its forest, with Koroks, fairies and Silent
  Princesses, and a Blupee at night. A fan's homage to The Legend of Zelda: Breath of the Wild, drawn
  from scratch; not made or approved by Nintendo.
- **Buster Sword Church**: the Buster Sword among the lilies of a ruined church. A fan's homage to
  Final Fantasy VII, drawn from scratch; not made or approved by Square Enix.
- **Coiled Sword Bonfire**: the sword of a bonfire on a plain of ash, under a sun that goes dark. A
  fan's homage to Dark Souls III, drawn from scratch; not made or approved by FromSoftware or Bandai
  Namco.
- **Frostmourne**: the cursed sword in its ice, whose runes light up under the northern lights. A
  fan's homage to Warcraft, drawn from scratch; not made or approved by Blizzard Entertainment.
- **Deer Lake**: a deer that grazes above a mountain lake.
- **Dunes**: a caravan that goes over them.
- **City**: a clock tower that tells the time, and windows that go dark as people go to bed.
- **Wolf Hill**: a wolf that howls under a very big moon.

Every pixel is drawn as it runs, in Rust, fifteen times a second, with no images, video or browser.
It uses no network, and stops while windows cover it. It runs on macOS 13 or later, and on Windows
10 and 11.

The icon in the menu bar, or by the clock on Windows, opens the window to choose a scene in. Its
menu also pauses it, starts it at login, or quits. Under the pointer, a card goes through its day.
The slider puts all the cards at any hour, and leaves the desktop on yours. The search finds a scene
by its name, its group or the game it comes from.

## Create your own

`cargo run --example new "Foggy Harbour"` makes a scene that already works, for you to change.
[CONTRIBUTING.md](CONTRIBUTING.md) says how, and how to share it, or an idea for one.

## Build

Needs Rust, through rustup.

```sh
cargo run --release     # run it
cargo test --release    # check the drawing
scripts/build-mac.sh    # the Mac app and its .dmg, in dist/
```

On Windows, `cargo build --release --target x86_64-pc-windows-msvc`, and then `assets/installer.iss`
with Inno Setup. GitHub does both at every push, and keeps the installer with the run.

- `src/scenes.rs` lists the scenes, and each has a file of its own, the same on every system.
- `src/stage.rs` and `src/art.rs` are what they are drawn with.
- `cargo test --release pictures -- --ignored` draws them all at six hours, in `target/pictures`.
- `src/mac` and `src/windows` put them behind the icons, on every screen, and have the window.
- `website/build.sh` builds the scenes for the website in `website`, with `node website/test.mjs` to check them.

MIT licence. An independent project, not affiliated with the Rust Foundation.
