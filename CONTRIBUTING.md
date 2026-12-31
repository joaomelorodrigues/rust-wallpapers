# Create your own scene

A scene is one Rust file that draws itself, by the hour of the day. You start from one that already
works, a lighthouse by the sea, and change it until it is yours.

No code? [Tell us your idea](https://github.com/joaomelorodrigues/rust-wallpapers/issues/new?template=scene.yml),
and somebody may draw it.

## 1. Start

You need [Rust](https://rustup.rs/). [Fork the repository](https://github.com/joaomelorodrigues/rust-wallpapers/fork), and then:

```sh
git clone https://github.com/YOUR-NAME/rust-wallpapers
cd rust-wallpapers
cargo run --example new "Foggy Harbour"
```

That makes `src/foggy_harbour.rs`, and puts it in the list of the app.

## 2. Look at it

```sh
cargo run --release
```

Quit Rust Wallpapers first, if it is running. Then *Choose a Scene…* in the menu bar, or by the clock
on Windows, and pick yours. The slider shows it at any hour. For six hours of it as pictures, in
`target/pictures`:

```sh
cargo test --release pictures -- --ignored
```

## 3. Make it yours

- **Colours:** `KEYS` has those of the sky and the light at some hours. In between they mix. Change
  these first: it is the quickest way to another place.
- **What stands still:** `new` paints it once: `land` for hills, `rect` and `set` for the rest,
  `pine` for trees. What things are painted with is in `PAINTS`.
- **What moves:** `tick` draws it fifteen times a second. `now` counts the seconds. `night` and `lamps`
  go from 0 to 1.
- **Small things** are drawn as text, where `#` is a pixel, like the boat.
- **Its name, group, line and words to search for** are in `src/scenes.rs`.

`src/lake.rs` and `src/dunes.rs` are short scenes to learn from. `src/art.rs` and `src/stage.rs` have
all there is to draw with.

## 4. Share it

```sh
cargo test --release
```

This checks every scene on five shapes of screen, at every half hour. When it passes, push it to your
fork and open a pull request with a picture of it by day and one by night. A scene fits here when it:

- is drawn by code, with no image files, video, network or new dependencies;
- is calm: a few quiet movements, and nothing that flashes;
- takes under 1.5 ms a frame, which `pictures` prints with `--nocapture` at its end;
- keeps what matters above the Dock, and in the middle, for tall and wide screens;
- is your own work, that you may share under the MIT licence. Do not trace or copy pictures.

If it comes from a game or a film, draw it from scratch and say so in the first line of the file. It
is a fan's homage, it belongs to its owners, and we may have to take it out.
