// src/skin/mod.rs
//! Classic Winamp 2 skins (`.wsz`): sprite sheets decoded to RGBA bitmaps.
//! The sprite/layout tables come from Webamp's measurements of Winamp itself.
pub mod colors;
pub mod font;
pub mod layout;
pub mod sprites;

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};

pub use colors::{DEFAULT_VIS_COLORS, Rgb, VisColors};
pub use sprites::{Sheet, Sprite};

const BUILTIN_ARCHIVE: &[u8] = include_bytes!("../../assets/skins/builtin.wsz");
static BUILTIN: LazyLock<Arc<Skin>> = LazyLock::new(|| {
    Arc::new(Skin::from_archive("Built-in", BUILTIN_ARCHIVE).expect("built-in skin is valid"))
});

pub const MAX_BITMAP_SIDE: u32 = 8192;

#[derive(Clone, Debug)]
pub struct Bitmap {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Bitmap {
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
            .with_guessed_format()
            .ok()?;
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(MAX_BITMAP_SIDE);
        limits.max_image_height = Some(MAX_BITMAP_SIDE);
        reader.limits(limits);
        let img = reader.decode().ok()?.into_rgba8();
        Some(Self {
            width: img.width(),
            height: img.height(),
            rgba: img.into_raw(),
        })
    }
}

#[derive(Debug)]
pub struct Skin {
    pub name: String,
    sheets: HashMap<Sheet, Bitmap>,
    pub vis_colors: VisColors,
}

type Files = HashMap<String, Vec<u8>>;

impl Skin {
    pub fn builtin() -> Arc<Skin> {
        BUILTIN.clone()
    }

    pub fn from_archive(name: impl Into<String>, bytes: &[u8]) -> Result<Self, String> {
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes))
            .map_err(|_| "not a zip archive; a classic skin is a .wsz file".to_string())?;
        let mut files: Files = HashMap::new();
        for i in 0..zip.len() {
            let Ok(mut f) = zip.by_index(i) else { continue };
            if f.is_dir() || f.size() > 16 * 1024 * 1024 {
                continue;
            }
            // Skins nest files in folders: match on the lower-cased file name only.
            let full = f.name().map(|n| n.into_owned()).unwrap_or_default();
            let key = full
                .rsplit(['/', '\\'])
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            let mut buf = Vec::new();
            if f.read_to_end(&mut buf).is_ok() {
                files.entry(key).or_insert(buf);
            }
        }
        Self::from_files(name.into(), files)
    }

    pub fn from_path(path: &Path) -> Result<Self, String> {
        let name = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "skin".into());
        if path.is_dir() {
            let mut files: Files = HashMap::new();
            collect_dir(path, 0, &mut files);
            return Self::from_files(name, files);
        }
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        Self::from_archive(name, &bytes)
    }

    fn from_files(name: String, files: Files) -> Result<Self, String> {
        let mut sheets = HashMap::new();
        for sheet in Sheet::ALL {
            let stem = sheet.file_stem();
            let bytes = files
                .get(&format!("{stem}.bmp"))
                .or_else(|| files.get(&format!("{stem}.png")));
            if let Some(bm) = bytes.and_then(|b| Bitmap::decode(b)) {
                sheets.insert(sheet, bm);
            }
        }
        if sheets.is_empty() {
            return Err(if files.contains_key("skin.xml") {
                "this is a modern Winamp skin; a classic one is needed".into()
            } else {
                "no skin bitmaps were found inside".into()
            });
        }
        let vis_colors = files
            .get("viscolor.txt")
            .map(|b| parse_vis_colors(&String::from_utf8_lossy(b)))
            .unwrap_or(DEFAULT_VIS_COLORS);
        Ok(Self { name, sheets, vis_colors })
    }

    /// The skin's own bitmap, or what stands in for a missing one.
    pub fn sheet(&self, sheet: Sheet) -> &Bitmap {
        if let Some(b) = self.sheets.get(&sheet) {
            return b;
        }
        let alt = match sheet {
            Sheet::Balance => Some(Sheet::Volume),
            Sheet::NumsEx => Some(Sheet::Numbers),
            _ => None,
        };
        if let Some(b) = alt.and_then(|a| self.sheets.get(&a)) {
            return b;
        }
        if std::ptr::eq(self, &**BUILTIN) {
            // Cannot happen: the built-in skin has every sheet.
            return self.sheets.values().next().expect("non-empty");
        }
        BUILTIN.sheet(sheet)
    }
}

fn collect_dir(dir: &Path, depth: u32, out: &mut Files) {
    if depth > 8 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect_dir(&p, depth + 1, out);
        } else if let Some(n) = p.file_name() {
            let key = n.to_string_lossy().to_ascii_lowercase();
            if !out.contains_key(&key)
                && std::fs::metadata(&p).map(|m| m.len() < 16 * 1024 * 1024).unwrap_or(false)
                && let Ok(b) = std::fs::read(&p)
            {
                out.insert(key, b);
            }
        }
    }
}

fn parse_vis_colors(text: &str) -> VisColors {
    let mut colors = DEFAULT_VIS_COLORS;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let parsed = text.lines().filter_map(|line| {
        let mut ch = line.split(',').map(|f| {
            f.trim()
                .split(|c: char| !c.is_ascii_digit())
                .next()
                .unwrap_or("")
                .parse::<u32>()
                .ok()
                .map(|v| v.min(255) as u8)
        });
        Some([ch.next()??, ch.next()??, ch.next()??])
    });
    for (slot, c) in colors.iter_mut().zip(parsed) {
        *slot = c;
    }
    colors
}

/// Installed skins: `.wsz`/`.zip` files and unpacked folders in `dir`.
pub fn list_skins(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_dir()
                || p.extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("wsz") || x.eq_ignore_ascii_case("zip"))
        })
        .collect();
    v.sort();
    v
}

/// Extra skins shipped inside the binary, copied into the skins folder on first run.
const BUNDLED: &[(&str, &[u8])] = &[
    ("Apple Music Blue.wsz", include_bytes!("../../assets/skins/Apple Music Blue.wsz")),
    ("Apple Music Violet.wsz", include_bytes!("../../assets/skins/Apple Music Violet.wsz")),
    ("Apple Music Amber.wsz", include_bytes!("../../assets/skins/Apple Music Amber.wsz")),
    ("Apple Music Mint.wsz", include_bytes!("../../assets/skins/Apple Music Mint.wsz")),
];

/// Writes the bundled skins into `dir`, never overwriting a file the user already has.
pub fn install_bundled(dir: &Path) {
    let _ = std::fs::create_dir_all(dir);
    for (name, bytes) in BUNDLED {
        let path = dir.join(name);
        if !path.exists() {
            let _ = std::fs::write(path, bytes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_skin_has_every_sheet() {
        let skin = Skin::builtin();
        for sheet in Sheet::ALL {
            let b = skin.sheet(sheet);
            assert!(b.width > 0 && b.height > 0, "{sheet:?}");
        }
        assert_eq!(skin.sheet(Sheet::Main).width, 275);
    }

    #[test]
    fn bundled_skins_parse() {
        for (name, bytes) in BUNDLED {
            let dir = std::env::temp_dir().join(format!("apple-music-skin-test-{}", std::process::id()));
            let _ = std::fs::create_dir_all(&dir);
            let path = dir.join(name);
            std::fs::write(&path, bytes).unwrap();
            Skin::from_path(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
            let _ = std::fs::remove_file(path);
        }
    }

    #[test]
    fn install_bundled_keeps_existing_files() {
        let dir = std::env::temp_dir().join(format!("apple-music-install-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Apple Music Blue.wsz"), b"mine").unwrap();
        install_bundled(&dir);
        assert_eq!(std::fs::read(dir.join("Apple Music Blue.wsz")).unwrap(), b"mine");
        assert_eq!(list_skins(&dir).len(), BUNDLED.len());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
