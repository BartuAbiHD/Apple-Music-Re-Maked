// src/api/lyrics.rs
use anyhow::Result;
use serde::Deserialize;

use crate::api::AppleMusicClient;
use crate::credentials::Credentials;
use crate::model::{LyricLine, Lyrics, Track};

#[derive(Deserialize)]
struct LrcLibResponse {
    #[serde(rename = "syncedLyrics")]
    synced_lyrics: Option<String>,
    #[serde(rename = "plainLyrics")]
    plain_lyrics: Option<String>,
}

pub async fn fetch_lyrics(
    client: &AppleMusicClient,
    creds: &Credentials,
    track: &Track,
) -> Result<Lyrics> {
    // 1. Prefer Apple Music native TTML synced lyrics when signed in.
    if let Some(song_id) = track.musickit_play_id()
        && let Ok(Some(ttml)) = client.fetch_apple_ttml_lyrics(creds, song_id).await
    {
        let lines = parse_ttml_lines(&ttml);
        if !lines.is_empty() {
            return Ok(Lyrics {
                track_id: track.id.clone(),
                synced: true,
                source: "Apple Music".to_string(),
                lines,
            });
        }
    }

    // 2. Fallback to LRCLIB (works for both catalog and local files).
    let url = format!(
        "https://lrclib.net/api/get?track_name={}&artist_name={}&album_name={}&duration={}",
        urlencoding::encode(&track.title),
        urlencoding::encode(&track.artist),
        urlencoding::encode(&track.album),
        track.duration_ms / 1000
    );

    if let Ok(resp) = client.http().get(&url).send().await
        && resp.status().is_success()
        && let Ok(body) = resp.json::<LrcLibResponse>().await
    {
        if let Some(synced) = body.synced_lyrics {
            let lines = parse_lrc(&synced);
            if !lines.is_empty() {
                return Ok(Lyrics {
                    track_id: track.id.clone(),
                    synced: true,
                    source: "LRCLIB".to_string(),
                    lines,
                });
            }
        }
        if let Some(plain) = body.plain_lyrics {
            let lines: Vec<LyricLine> = plain
                .lines()
                .map(|l| LyricLine {
                    start_ms: 0,
                    end_ms: None,
                    text: l.trim().to_string(),
                })
                .filter(|l| !l.text.is_empty())
                .collect();
            if !lines.is_empty() {
                return Ok(Lyrics {
                    track_id: track.id.clone(),
                    synced: false,
                    source: "LRCLIB".to_string(),
                    lines,
                });
            }
        }
    }

    Ok(Lyrics {
        track_id: track.id.clone(),
        synced: false,
        source: String::new(),
        lines: Vec::new(),
    })
}

pub fn parse_lrc(input: &str) -> Vec<LyricLine> {
    let mut lines = Vec::new();
    for raw in input.lines() {
        let raw = raw.trim();
        if !raw.starts_with('[') {
            continue;
        }
        let Some(close) = raw.find(']') else {
            continue;
        };
        let ts = &raw[1..close];
        let text = raw[close + 1..].trim();
        if let Some(ms) = parse_timestamp_ms(ts) {
            lines.push(LyricLine {
                start_ms: ms,
                end_ms: None,
                text: text.to_string(),
            });
        }
    }
    lines.sort_by_key(|l| l.start_ms);
    lines
}

pub fn parse_ttml_lines(ttml: &str) -> Vec<LyricLine> {
    let mut lines = Vec::new();
    let mut cursor = ttml;
    while let Some(p_start) = cursor.find("<p ") {
        let after_p = &cursor[p_start..];
        let Some(tag_end) = after_p.find('>') else {
            break;
        };
        let header = &after_p[..tag_end];
        let after_header = &after_p[tag_end + 1..];
        let Some(p_close) = after_header.find("</p>") else {
            break;
        };
        let inner = &after_header[..p_close];
        let start_ms = extract_xml_attr(header, "begin")
            .and_then(|v| parse_timestamp_ms(&v))
            .unwrap_or(0);
        let end_ms = extract_xml_attr(header, "end").and_then(|v| parse_timestamp_ms(&v));
        let text = strip_xml_tags(inner).trim().to_string();
        if !text.is_empty() {
            lines.push(LyricLine {
                start_ms,
                end_ms,
                text,
            });
        }
        cursor = &after_header[p_close + 4..];
    }
    lines.sort_by_key(|l| l.start_ms);
    lines
}

fn extract_xml_attr(tag: &str, name: &str) -> Option<String> {
    let pat = format!("{name}=\"");
    let idx = tag.find(&pat)? + pat.len();
    let rest = &tag[idx..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn strip_xml_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.replace("&amp;", "&")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

pub fn parse_timestamp_ms(ts: &str) -> Option<u64> {
    let ts = ts.trim().trim_end_matches('s');
    let parts: Vec<&str> = ts.split(':').collect();
    match parts.len() {
        1 => {
            let secs: f64 = parts[0].parse().ok()?;
            Some((secs * 1000.0).round() as u64)
        }
        2 => {
            let mins: u64 = parts[0].parse().ok()?;
            let secs: f64 = parts[1].parse().ok()?;
            Some(mins * 60_000 + (secs * 1000.0).round() as u64)
        }
        3 => {
            let hours: u64 = parts[0].parse().ok()?;
            let mins: u64 = parts[1].parse().ok()?;
            let secs: f64 = parts[2].parse().ok()?;
            Some(hours * 3_600_000 + mins * 60_000 + (secs * 1000.0).round() as u64)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lrc_timestamps() {
        let lines = parse_lrc("[00:12.50]Hello world\n[01:02.00]Second line");
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].start_ms, 12_500);
        assert_eq!(lines[0].text, "Hello world");
        assert_eq!(lines[1].start_ms, 62_000);
    }

    #[test]
    fn parses_apple_ttml_lines() {
        let xml = r#"<p begin="00:05.250" end="00:09.000"><span>First</span> <span>line</span></p>"#;
        let lines = parse_ttml_lines(xml);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].start_ms, 5250);
        assert_eq!(lines[0].end_ms, Some(9000));
        assert_eq!(lines[0].text, "First line");
    }
}
