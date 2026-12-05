//! Sanity checks for the files shipped in `assets/`.
use std::path::Path;

fn assets() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets"))
}

#[test]
fn svg_icons_are_white_so_they_can_be_tinted() {
    let mut count = 0;
    for entry in std::fs::read_dir(assets().join("icons")).unwrap().flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "svg") {
            let text = std::fs::read_to_string(&path).unwrap();
            assert!(text.contains("<svg") && text.contains("#ffffff"), "{}", path.display());
            assert!(!text.contains("currentColor"), "{}", path.display());
            count += 1;
        }
    }
    assert!(count >= 10);
    assert!(assets().join("icons/LICENSE.txt").exists());
}

#[test]
fn emoji_font_ships_with_its_license() {
    let font = std::fs::metadata(assets().join("fonts/NotoEmoji.ttf")).unwrap();
    assert!(font.len() > 100_000);
    assert!(assets().join("fonts/NotoEmoji-LICENSE.txt").exists());
}

#[test]
fn every_bundled_skin_is_a_zip() {
    for entry in std::fs::read_dir(assets().join("skins")).unwrap().flatten() {
        let bytes = std::fs::read(entry.path()).unwrap();
        assert_eq!(&bytes[..2], b"PK", "{}", entry.path().display());
    }
}
