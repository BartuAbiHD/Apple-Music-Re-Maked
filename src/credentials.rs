// src/credentials.rs
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use serde::{Deserialize, Serialize};

use crate::paths::{AppDirs, write_atomic};

const SERVICE_NAME: &str = "app.apple-music-re-maked.AppleMusic";
/// The keychain service name used before the rename; secrets found there move over.
const LEGACY_SERVICE_NAME: &str = "app.amfast.AppleMusic";
const SLOT_DEV_TOKEN: &str = "developer-token";
const SLOT_USER_TOKEN: &str = "media-user-token";
const SLOT_P8_KEY: &str = "musickit-p8-pem";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AuthSource {
    #[default]
    None,
    WebSession,
    DeveloperKey,
}

/// Non-secret session metadata persisted on disk.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SessionMeta {
    pub source: AuthSource,
    pub storefront: String,
    pub account_label: Option<String>,
    pub updated_at_epoch: u64,
}

/// Live credentials held in memory. Intentionally does not implement Debug
/// so tokens never leak into logs.
#[derive(Clone, Default)]
pub struct Credentials {
    pub developer_token: Option<String>,
    pub media_user_token: Option<String>,
    pub storefront: String,
    pub source: AuthSource,
    pub account_label: Option<String>,
}

impl Credentials {
    pub fn has_developer_token(&self) -> bool {
        self.developer_token
            .as_deref()
            .is_some_and(|t| t.len() > 20)
    }

    pub fn is_signed_in(&self) -> bool {
        self.has_developer_token()
            && self
                .media_user_token
                .as_deref()
                .is_some_and(|t| t.len() > 20)
    }

    pub fn load(dirs: &AppDirs, fallback_storefront: &str) -> Self {
        let meta = std::fs::read_to_string(dirs.session_meta_path())
            .ok()
            .and_then(|s| serde_json::from_str::<SessionMeta>(&s).ok())
            .unwrap_or_default();

        let dev_token = read_secret(SLOT_DEV_TOKEN).ok().flatten();
        let user_token = read_secret(SLOT_USER_TOKEN).ok().flatten();

        let storefront = if meta.storefront.is_empty() {
            fallback_storefront.to_string()
        } else {
            meta.storefront
        };

        let source = if dev_token.is_some() && user_token.is_some() {
            if meta.source == AuthSource::None {
                AuthSource::WebSession
            } else {
                meta.source
            }
        } else {
            AuthSource::None
        };

        Self {
            developer_token: dev_token,
            media_user_token: user_token,
            storefront,
            source,
            account_label: meta.account_label,
        }
    }

    pub fn save(&self, dirs: &AppDirs) -> Result<()> {
        if let Some(dev) = &self.developer_token {
            write_secret(SLOT_DEV_TOKEN, dev)?;
        }
        if let Some(user) = &self.media_user_token {
            write_secret(SLOT_USER_TOKEN, user)?;
        }
        let meta = SessionMeta {
            source: self.source,
            storefront: self.storefront.clone(),
            account_label: self.account_label.clone(),
            updated_at_epoch: now_epoch(),
        };
        write_atomic(&dirs.session_meta_path(), &serde_json::to_vec_pretty(&meta)?)
    }

    pub fn clear(dirs: &AppDirs) -> Result<()> {
        let _ = delete_secret(SLOT_DEV_TOKEN);
        let _ = delete_secret(SLOT_USER_TOKEN);
        let _ = delete_secret(SLOT_P8_KEY);
        let meta = SessionMeta::default();
        write_atomic(&dirs.session_meta_path(), &serde_json::to_vec_pretty(&meta)?)
    }
}

#[derive(Serialize)]
struct MusicKitJwtClaims<'a> {
    iss: &'a str,
    iat: u64,
    exp: u64,
}

/// Generates an official Apple MusicKit Developer JWT signed with ES256 (.p8 private key).
pub fn generate_developer_jwt(
    team_id: &str,
    key_id: &str,
    p8_pem: &str,
    ttl_days: u64,
) -> Result<String> {
    let team_id = team_id.trim();
    let key_id = key_id.trim();
    if team_id.len() != 10 {
        bail!("Apple Team ID must be 10 characters");
    }
    if key_id.len() != 10 {
        bail!("MusicKit Key ID must be 10 characters");
    }
    let now = now_epoch();
    let days = ttl_days.clamp(1, 180);
    let claims = MusicKitJwtClaims {
        iss: team_id,
        iat: now,
        exp: now + days * 86_400,
    };
    let mut header = Header::new(Algorithm::ES256);
    header.kid = Some(key_id.to_string());
    let key = EncodingKey::from_ec_pem(p8_pem.as_bytes())
        .context("invalid ECDSA P-256 (.p8) private key PEM")?;
    let token = encode(&header, &claims, &key).context("failed to sign MusicKit JWT")?;
    Ok(token)
}

pub fn save_p8_pem(pem: &str) -> Result<()> {
    write_secret(SLOT_P8_KEY, pem)
}

pub fn load_p8_pem() -> Option<String> {
    read_secret(SLOT_P8_KEY).ok().flatten()
}

fn read_secret(slot: &str) -> Result<Option<String>> {
    let entry = keyring::Entry::new(SERVICE_NAME, slot)?;
    match entry.get_password() {
        Ok(val) if !val.is_empty() => Ok(Some(val)),
        Ok(_) | Err(keyring::Error::NoEntry) => migrate_legacy_secret(slot),
        Err(err) => Err(err.into()),
    }
}

/// Copies a secret stored under the pre-rename service name to the new one.
fn migrate_legacy_secret(slot: &str) -> Result<Option<String>> {
    let old = keyring::Entry::new(LEGACY_SERVICE_NAME, slot)?;
    match old.get_password() {
        Ok(val) if !val.is_empty() => {
            let _ = write_secret(slot, &val);
            Ok(Some(val))
        }
        Ok(_) | Err(keyring::Error::NoEntry) => Ok(None),
        Err(err) => Err(err.into()),
    }
}

fn write_secret(slot: &str, value: &str) -> Result<()> {
    let entry = keyring::Entry::new(SERVICE_NAME, slot)?;
    entry.set_password(value)?;
    Ok(())
}

fn delete_secret(slot: &str) -> Result<()> {
    let entry = keyring::Entry::new(SERVICE_NAME, slot)?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(err) => Err(err.into()),
    }
}

fn now_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_team_id_length() {
        let res = generate_developer_jwt("SHORT", "1234567890", "not-a-key", 30);
        assert!(res.is_err());
    }
}
