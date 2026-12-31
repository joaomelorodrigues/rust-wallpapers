# Rust Wallpapers

![Six of the scenes from dawn to night: Lavender Fields, Master Sword Pedestal, Lisbon, Coiled Sword Bonfire, Tokyo and Frostmourne](assets/readme.png)

Live pixel-art wallpapers for Mac, Windows and Android, made in [Rust](https://www.rust-lang.org/).
They move behind your icons, on your own clock: the sun crosses the sky, the lamps come on, the stars
come out.

**Slow Life**

- **Valley**: someone goes through their day in it.

**Cities**

- **London**: Big Ben tells the time, and windows go dark as people go to bed.
- **Lisbon**: a yellow tram climbs the hill, over the roofs, the castle and the bridge.
- **Paris**: the Eiffel Tower over the Seine, in gold at night.
- **New York**: Manhattan behind the Brooklyn Bridge.
- **Tokyo**: Tokyo Tower among the cherry blossom, and Mount Fuji far behind.
- **Rio de Janeiro**: the Sugarloaf and its cable car, and Christ the Redeemer over the bay.

**Landscapes**

- **Deer Lake**: a deer that grazes above a mountain lake.
- **Dunes**: a caravan that goes over them.
- **Wolf Hill**: a wolf that howls under a very big moon.
- **Savanna**: elephants pass a great acacia, under Kilimanjaro.
- **Rainforest Falls**: a great waterfall, and macaws that fly by.
- **Lavender Fields**: rows of lavender that run to an old farmhouse in Provence.
- **Lagoon**: palms, a hut above the water, and a peak like that of Bora Bora.
- **Autumn River**: a red covered bridge among the maples.

**Games**, swords out of ten of them, each in a place of its own:

- **Monado Plain**: Xenoblade Chronicles, of Nintendo and Monolith Soft.
- **Master Sword Pedestal**: The Legend of Zelda: Breath of the Wild, of Nintendo.
- **Buster Sword Church**: Final Fantasy VII, of Square Enix.
- **Coiled Sword Bonfire**: Dark Souls III, of FromSoftware and Bandai Namco.
- **Frostmourne**: Warcraft, of Blizzard Entertainment.
- **Diamond Sword Hill**: Minecraft, of Mojang and Microsoft.
- **Energy Sword Ring**: Halo, of Microsoft.
- **Sakai Katana Field**: Ghost of Tsushima, of Sucker Punch and Sony Interactive Entertainment.
- **Nail in the City of Tears**: Hollow Knight, of Team Cherry.
- **Silver Sword of Geralt**: The Witcher 3: Wild Hunt, of CD Projekt Red.

These are a fan's homages, drawn from scratch. None is made or approved by the owners of the games, to
whom the swords, names and places belong.

Every pixel is drawn as it runs, in Rust, fifteen times a second, with no images, video or browser.
It uses no network, and stops while windows cover it. It runs on macOS 13 or later, on Windows 10 and
11, and, as a first version, on Android 8 or later with 64-bit ARM.

The icon in the menu bar, or by the clock on Windows, opens the window to choose a scene in. Its
menu also pauses it, starts it at login, or quits. Under the pointer, a card goes through its day.
The slider puts all the cards at any hour, and leaves the desktop on yours. The search finds a scene
by its name, its group or the game it comes from.

On Android, the app shows every scene as it is on your screen now. Tap one, and then *Set wallpaper*.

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
- `src/android` is a first try on Android, a live wallpaper and its window. `scripts/build-android.sh` builds the
  `.apk` on a Mac, in `dist/`, and says what it needs.
- `website/build.sh` builds the scenes for the website in `website`, with `node website/test.mjs` to check them.

MIT licence. An independent project, not affiliated with the Rust Foundation.
