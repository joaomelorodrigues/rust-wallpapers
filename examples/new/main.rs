//! Starts a scene of your own: cargo run --example new "Foggy Harbour"
//! It copies `starter.rs`, which is a whole scene, and puts it in the list of the app.

use std::fs;
use std::path::Path;

const STARTER: &str = include_str!("starter.rs");
/// Names that a file cannot have, in Rust or, the last two lines, on Windows.
const TAKEN: &str = "as async await box break const continue core crate do dyn else enum extern false final fn for gen if impl in let loop macro \
    match mod move mut override priv pub ref return self static std struct super test trait true try type typeof unsafe unsized use virtual where while yield \
    con prn aux nul com1 com2 com3 com4 com5 com6 com7 com8 com9 \
    lpt1 lpt2 lpt3 lpt4 lpt5 lpt6 lpt7 lpt8 lpt9";

fn main() {
    let name = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    match make(Path::new(env!("CARGO_MANIFEST_DIR")), &name) {
        Ok(file) => println!(
            "{name} is in {file}, and in the list in src/scenes.rs, where its group and its line are.\n\n\
             cargo run --release                              see it: choose it in the window\n\
             cargo test --release pictures -- --ignored       six hours of it, in target/pictures\n\n\
             CONTRIBUTING.md says how to go on, and how to share it."
        ),
        Err(why) => {
            eprintln!("{why}");
            std::process::exit(1);
        }
    }
}

/// Everything is checked before anything is written.
fn make(root: &Path, name: &str) -> Result<String, String> {
    let words: Vec<String> = name.split_whitespace().map(str::to_string).collect();
    let plain = words.iter().all(|word| word.chars().all(|c| c.is_ascii_alphanumeric()));
    if !plain || !name.trim_start().starts_with(|c: char| c.is_ascii_alphabetic()) {
        return Err("Give it a name of plain letters and numbers: cargo run --example new \"Foggy Harbour\"".into());
    }
    let id = words.join("_").to_lowercase();
    let kind: String = words.iter().map(|word| word[..1].to_uppercase() + &word[1..]).collect();
    let name = words.join(" ");

    let read = |file: &str| fs::read_to_string(root.join(file)).map(|text| text.replace("\r\n", "\n")).map_err(|error| format!("{file}: {error}"));
    let (main, scenes) = (read("src/main.rs")?, read("src/scenes.rs")?);
    let used = [read("src/art.rs")?, read("src/stage.rs")?, STARTER.to_string()].concat();
    let hides = used.split(|c: char| !c.is_alphanumeric()).any(|word| word == kind);
    let file = format!("src/{id}.rs");
    let there = scenes.to_lowercase().contains(&format!("name: \"{}\"", name.to_lowercase()));
    if hides || there || TAKEN.split_whitespace().any(|word| word == id) || root.join(&file).exists() || root.join("src").join(&id).exists() {
        return Err(format!("{name} is taken. Try another name, or two words."));
    }

    let odd = || "src/main.rs or src/scenes.rs is not as this program knows it: put the scene in by hand, like the others.".to_string();
    let main = main.replacen("mod art;\n", &format!("mod art;\nmod {id};\n"), 1);
    // The list, and how many there are.
    let (before, rest) = scenes.split_once("pub const SCENES: [Kind; ").ok_or_else(odd)?;
    let (count, rest) = rest.split_once("] = [\n").ok_or_else(odd)?;
    let (list, after) = rest.split_once("\n];\n").ok_or_else(odd)?;
    let count = count.parse::<usize>().map_err(|_| odd())? + 1;
    if !main.contains(&format!("mod {id};")) {
        return Err(odd());
    }
    let entry = format!(
        "    Kind {{\n        id: \"{id}\", name: \"{name}\", group: \"Landscapes\", line: \"A few words about it\",\n        \
         words: \"\", make: |w, h| Box::new(crate::{id}::{kind}::new(w, h)),\n    }},"
    );
    let scenes = format!("{before}pub const SCENES: [Kind; {count}] = [\n{list}\n{entry}\n];\n{after}");

    for (file, text) in [(file.as_str(), STARTER.replace("Starter", &kind)), ("src/main.rs", main), ("src/scenes.rs", scenes)] {
        fs::write(root.join(file), text).map_err(|error| format!("{file}: {error}"))?;
    }
    Ok(file)
}
