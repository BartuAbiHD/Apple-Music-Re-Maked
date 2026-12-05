//! Loads a Winamp 2 skin and prints the size of every sprite sheet it contains.
//!
//! ```powershell
//! cargo run --example skin_info -- "path\to\skin.wsz"
//! ```
//! Without an argument the built-in skin is inspected.
use apple_music_re_maked::skin::{Sheet, Skin};

fn main() {
    let skin = match std::env::args().nth(1) {
        Some(path) => std::sync::Arc::new(Skin::from_path(std::path::Path::new(&path)).unwrap_or_else(|e| {
            eprintln!("could not load {path}: {e}");
            std::process::exit(1);
        })),
        None => Skin::builtin(),
    };
    for sheet in Sheet::ALL {
        let b = skin.sheet(sheet);
        println!("{sheet:?}: {}x{}", b.width, b.height);
    }
}
