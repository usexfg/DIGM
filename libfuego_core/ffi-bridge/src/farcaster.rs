//! Read-only Farcaster cast retrieval for externally hosted station media.
//! URLs returned here are references; this module never downloads or scores audio.

use std::time::Duration;

use serde::{Deserialize, Serialize};

const MAX_CAST_RESPONSE_BYTES: usize = 256 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum CastLookupError {
    InvalidId,
    NotFound,
    Upstream,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct CastReference {
    pub fid: u64,
    pub hash: String,
    pub text: String,
    pub embed_urls: Vec<String>,
}

#[derive(Deserialize)]
struct CastMessage {
    data: CastData,
    hash: String,
}

#[derive(Deserialize)]
struct CastData {
    fid: u64,
    #[serde(rename = "type")]
    message_type: String,
    #[serde(rename = "castAddBody")]
    body: CastBody,
}

#[derive(Deserialize)]
struct CastBody {
    text: String,
    #[serde(default)]
    embeds: Vec<CastEmbed>,
}

#[derive(Deserialize)]
struct CastEmbed {
    url: Option<String>,
}

fn valid_hash(hash: &str) -> bool {
    hash.len() == 42 && hash.starts_with("0x") && hash[2..].bytes().all(|c| c.is_ascii_hexdigit())
}

fn parse_cast(bytes: &[u8], fid: u64, hash: &str) -> Result<CastReference, CastLookupError> {
    let message: CastMessage =
        serde_json::from_slice(bytes).map_err(|_| CastLookupError::Upstream)?;
    if message.data.fid != fid
        || !message.hash.eq_ignore_ascii_case(hash)
        || message.data.message_type != "MESSAGE_TYPE_CAST_ADD"
    {
        return Err(CastLookupError::Upstream);
    }
    let embed_urls = message
        .data
        .body
        .embeds
        .into_iter()
        .filter_map(|embed| embed.url)
        .collect();
    Ok(CastReference {
        fid,
        hash: message.hash,
        text: message.data.body.text,
        embed_urls,
    })
}

pub struct SnapchainClient {
    base_url: String,
    http: reqwest::Client,
}

impl SnapchainClient {
    pub fn new(base_url: String) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .expect("HTTP client configuration is valid");
        Self {
            base_url: base_url.trim_end_matches('/').to_owned(),
            http,
        }
    }

    pub async fn cast_by_id(&self, fid: u64, hash: &str) -> Result<CastReference, CastLookupError> {
        if fid == 0 || !valid_hash(hash) {
            return Err(CastLookupError::InvalidId);
        }
        let url = format!("{}/v1/castById", self.base_url);
        let mut response = self
            .http
            .get(url)
            .query(&[("fid", fid.to_string()), ("hash", hash.to_owned())])
            .send()
            .await
            .map_err(|_| CastLookupError::Upstream)?;
        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Err(CastLookupError::NotFound);
        }
        if !response.status().is_success() {
            return Err(CastLookupError::Upstream);
        }
        let mut body = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| CastLookupError::Upstream)?
        {
            if chunk.len() > MAX_CAST_RESPONSE_BYTES - body.len() {
                return Err(CastLookupError::Upstream);
            }
            body.extend_from_slice(&chunk);
        }
        parse_cast(&body, fid, hash)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "0xd2b1ddc6c88e865a33cb1a565e0058d757042974";

    #[test]
    fn extracts_url_embeds_without_treating_cast_author_as_artist() {
        let body = format!(
            r#"{{"data":{{"type":"MESSAGE_TYPE_CAST_ADD","fid":2,"castAddBody":{{"text":"New track","embeds":[{{"url":"https://artist.example/song.mp3"}},{{"castId":{{"fid":3,"hash":"0x01"}}}}]}}}},"hash":"{HASH}"}}"#
        );
        let cast = parse_cast(body.as_bytes(), 2, HASH).unwrap();
        assert_eq!(cast.embed_urls, vec!["https://artist.example/song.mp3"]);
        assert_eq!(cast.fid, 2);
    }

    #[test]
    fn rejects_unmatched_cast_and_invalid_identifiers() {
        let body = format!(
            r#"{{"data":{{"type":"MESSAGE_TYPE_CAST_ADD","fid":2,"castAddBody":{{"text":"","embeds":[]}}}},"hash":"{HASH}"}}"#
        );
        assert_eq!(
            parse_cast(body.as_bytes(), 3, HASH),
            Err(CastLookupError::Upstream)
        );
        assert!(!valid_hash("0xzz"));
        assert!(!valid_hash("0x1234"));
        assert!(valid_hash(HASH));
    }
}
