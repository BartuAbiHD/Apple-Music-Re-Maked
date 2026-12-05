// src/blocklist.rs
//! Artists the user never wants to see. Anything whose artist field names one of them
//! (solo, duet, "feat." or "&" credits) is dropped from every list.
use crate::model::{
    AlbumSummary, PlaylistSummary, ArtistDetail, ArtistSummary, CollectionDetail, HomeItem, HomeSection,
    SearchResults, Track,
};

pub const BLOCKED_ARTISTS: &[&str] = &[
    "Ezhel", "Sezen Aksu", "Ahmet Kaya", "BLOK3", "Lvbel C5", "Lvbel", "Batuflex", "Uzi", "Ceza", "Sagopa Kajmer",
    "Killa Hakan", "Sansar Salvo", "Gazapizm", "Ben Fero", 
    "Murda", "Heijan", "Mero", "Reynmen", "Khontkar",
    "Anıl Piyancı", "Lil Zey", "Cakal", "Tepki",
];

/// Lower-cases, folds Turkish letters to ASCII and turns every separator into a space,
/// padded with spaces so whole names can be matched as words.
fn normalize(s: &str) -> String {
    let mut out = String::from(" ");
    for c in s.chars().flat_map(|c| c.to_lowercase()) {
        out.push(match c {
            'ı' | 'î' | 'í' => 'i',
            'ş' => 's',
            'ğ' => 'g',
            'ç' => 'c',
            'ö' | 'ô' => 'o',
            'ü' | 'û' => 'u',
            'â' | 'á' => 'a',
            'ê' | 'é' => 'e',
            c if c.is_alphanumeric() => c,
            _ => ' ',
        });
    }
    out.push(' ');
    // "BLOK 3" and "BLOK3" are the same artist.
    out.replace(" blok 3 ", " blok3 ")
}

pub fn is_blocked(artist: &str) -> bool {
    let hay = normalize(artist);
    BLOCKED_ARTISTS.iter().any(|name| {
        let needle = normalize(name);
        hay.contains(&needle)
    })
}

/// Names that are also ordinary Turkish words; they are only matched in the artist field,
/// never in titles, so "Ceza" (punishment) or "Tepki" (reaction) don't hide unrelated songs.
const COMMON_WORDS: &[&str] = &["Ceza", "Tepki", "Cakal", "Mero"];

/// Like `is_blocked`, but for free text (titles, album and playlist names) where a
/// featured artist can hide, e.g. "Pavyon (feat. Ezhel)" or "Ezhel - Ben".
fn text_blocked(text: &str) -> bool {
    let hay = normalize(text);
    BLOCKED_ARTISTS
        .iter()
        .filter(|n| !COMMON_WORDS.contains(n))
        .any(|name| hay.contains(&normalize(name)))
}

fn keep_track(t: &Track) -> bool {
    !(is_blocked(&t.artist) || text_blocked(&t.title) || text_blocked(&t.album))
}
fn keep_album(a: &AlbumSummary) -> bool {
    !(is_blocked(&a.artist) || text_blocked(&a.name))
}
fn keep_playlist(p: &PlaylistSummary) -> bool {
    !(text_blocked(&p.name) || is_blocked(&p.curator))
}
fn keep_artist(a: &ArtistSummary) -> bool {
    !is_blocked(&a.name)
}

pub fn tracks(v: &mut Vec<Track>) {
    v.retain(keep_track);
}
pub fn albums(v: &mut Vec<AlbumSummary>) {
    v.retain(keep_album);
}

pub fn home(sections: &mut Vec<HomeSection>) {
    for s in sections.iter_mut() {
        s.items.retain(|i| match i {
            HomeItem::Track(t) => keep_track(t),
            HomeItem::Album(a) => keep_album(a),
            HomeItem::Artist(a) => keep_artist(a),
            HomeItem::Playlist(p) => keep_playlist(p),
        });
    }
    sections.retain(|s| !s.items.is_empty());
}

pub fn search(r: &mut SearchResults) {
    tracks(&mut r.songs);
    albums(&mut r.albums);
    r.artists.retain(keep_artist);
    r.playlists.retain(keep_playlist);
}

pub fn playlists(v: &mut Vec<PlaylistSummary>) {
    v.retain(keep_playlist);
}

pub fn collection(c: &mut CollectionDetail) {
    if text_blocked(&c.title) || is_blocked(&c.subtitle) {
        c.tracks.clear();
    } else {
        tracks(&mut c.tracks);
    }
}

pub fn artist(a: &mut ArtistDetail) {
    if is_blocked(&a.name) {
        a.top_songs.clear();
        a.albums.clear();
    } else {
        tracks(&mut a.top_songs);
        albums(&mut a.albums);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_solo_duets_and_spelling_variants() {
        assert!(is_blocked("Ezhel"));
        assert!(is_blocked("EZHEL"));
        assert!(is_blocked("Sezen Aksu"));
        assert!(is_blocked("Mabel Matiz & Ahmet Kaya"));
        assert!(is_blocked("Artist feat. Lvbel C5"));
        assert!(is_blocked("BLOK 3"));
        assert!(is_blocked("Anil Piyanci"));
    }

    #[test]
    fn leaves_other_artists_alone() {
        assert!(!is_blocked("Tarkan"));
        assert!(!is_blocked("Muzik Grubu"));
        assert!(!is_blocked("Mabel Matiz"));
    }

    #[test]
    fn hides_featured_artists_in_titles() {
        assert!(text_blocked("Pavyon (feat. Ezhel)"));
        assert!(text_blocked("Devam (feat. Luciano & Ezhel) - Single"));
        assert!(text_blocked("Ezhel Essentials"));
        assert!(text_blocked("ILTIMAS X SUBMARINER (feat. Lvbel C5) - Single"));
        assert!(text_blocked("LVBEL - Single"));
        assert!(text_blocked("Kara Geceler (feat. Sezen Aksu) - Single"));
        assert!(is_blocked("Batuflex"));
        assert!(!text_blocked("Büyük Bir Ceza"));
    }
}
