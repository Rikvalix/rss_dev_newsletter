use crate::domain::rss::errors::{FeedError, FeedItemError};
use crate::domain::rss::value_objects::{FeedId, FeedItemId};
use chrono::{DateTime, Utc};
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;
use std::fmt::Formatter;
use strum_macros::EnumString;

#[derive(Debug, Default, Clone)]
pub struct Feed {
    pub id: Option<FeedId>,
    pub title: String,
    pub url: String,
    pub feed_type: Type,
    pub is_active: bool,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl Feed {
    pub fn new(title: String, url: String, feed_type: Type) -> Result<Feed, FeedError> {
        if title.trim().is_empty() {
            return Err(FeedError::EmptyTitle);
        }
        if url.trim().is_empty() {
            return Err(FeedError::EmptyUrl);
        }
        Ok(Feed {
            id: None,
            title,
            url,
            feed_type,
            is_active: true,
            created_at: None,
            updated_at: None,
        })
    }

    pub fn activate(&mut self) {
        self.is_active = true;
    }

    pub fn deactivate(&mut self) {
        self.is_active = false;
    }

    pub fn is_active(&self) -> bool {
        self.is_active
    }
}

#[derive(Debug, Default, Clone)]
pub struct FeedItem {
    pub id: Option<FeedItemId>,
    pub feed_id: Option<FeedId>,
    pub guid: String,
    pub url: String,
    pub title: String,
    pub description: String,
    pub content: String,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl FeedItem {
    pub fn new(
        title: String,
        link: Option<String>,
        guid: Option<String>,
        description: Option<String>,
        content: Option<String>,
    ) -> Result<FeedItem, FeedItemError> {
        let title = title.trim().to_string();
        if title.is_empty() {
            return Err(FeedItemError::EmptyTitle);
        }

        let fallback_hash = hash_guid(&format!("{}{}", title, link.clone().unwrap_or_default()));

        let mut guid = guid.unwrap_or_else(|| fallback_hash.clone());
        let mut detected_url = String::new();

        if looks_like_url(&guid) {
            detected_url.push_str(&guid);
            guid = fallback_hash;
        }

        if guid.is_empty() {
            return Err(FeedItemError::EmptyGuid);
        }

        Ok(FeedItem {
            id: None,
            feed_id: None,
            guid,
            url: link.unwrap_or(detected_url),
            title,
            description: description.unwrap_or_default(),
            content: content.unwrap_or_default(),
            created_at: None,
            updated_at: None,
        })
    }
}

fn looks_like_url(value: &str) -> bool {
    let re_url = Regex::new(
        r"(https:\/\/www\.|http:\/\/www\.|https:\/\/|http:\/\/)?[a-zA-Z0-9]{2,}(\.[a-zA-Z0-9]{2,})(\.[a-zA-Z0-9]{2,})?",
    )
    .unwrap();
    re_url.is_match(value)
}

fn hash_guid(content: &str) -> String {
    let mut hasher = Sha256::new();
    Digest::update(&mut hasher, content.as_bytes());
    hex::encode(hasher.finalize())
}

#[derive(Debug, Clone, Copy, EnumString, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
#[derive(Default)]
pub enum Type {
    #[default]
    Tech,
    Data,
    DevOps,
    Ai,
    #[serde(other)]
    Unknown,
}
impl fmt::Display for Type {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Type::Tech => write!(f, "TECH"),
            Type::Data => write!(f, "DATA"),
            Type::DevOps => write!(f, "DEVOPS"),
            Type::Ai => write!(f, "AI"),
            Type::Unknown => write!(f, "UNKNOWN"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feed_new_rejects_empty_title() {
        // given / when
        let result = Feed::new(
            "   ".to_string(),
            "https://example.com/feed".to_string(),
            Type::Tech,
        );

        // then
        assert_eq!(result.unwrap_err(), FeedError::EmptyTitle);
    }

    #[test]
    fn feed_new_rejects_empty_url() {
        // given / when
        let result = Feed::new("TLDR".to_string(), "".to_string(), Type::Tech);

        // then
        assert_eq!(result.unwrap_err(), FeedError::EmptyUrl);
    }

    #[test]
    fn feed_new_creates_active_feed() {
        // given / when
        let feed = Feed::new(
            "TLDR".to_string(),
            "https://tldr.tech/rss".to_string(),
            Type::Ai,
        )
        .unwrap();

        // then
        assert!(feed.is_active());
        assert_eq!(feed.title, "TLDR");
    }

    #[test]
    fn feed_deactivate_then_activate() {
        // given
        let mut feed = Feed::new(
            "TLDR".to_string(),
            "https://tldr.tech/rss".to_string(),
            Type::Ai,
        )
        .unwrap();

        // when
        feed.deactivate();

        // then
        assert!(!feed.is_active());

        // when
        feed.activate();

        // then
        assert!(feed.is_active());
    }

    #[test]
    fn feed_item_new_hashes_guid_when_missing() {
        // given / when
        let item = FeedItem::new(
            "Rust 2024".to_string(),
            Some("https://blog.rust-lang.org/2024".to_string()),
            None,
            None,
            None,
        )
        .unwrap();

        // then
        assert!(!item.guid.is_empty());
        assert_eq!(item.url, "https://blog.rust-lang.org/2024");
        assert_eq!(item.title, "Rust 2024");
    }

    #[test]
    fn feed_item_new_detects_url_in_guid_and_replaces_it() {
        // given / when
        let item = FeedItem::new(
            "Article".to_string(),
            Some("https://example.com/article".to_string()),
            Some("https://example.com/article".to_string()),
            None,
            None,
        )
        .unwrap();

        // then
        assert_ne!(item.guid, "https://example.com/article");
        assert!(!item.guid.is_empty());
    }

    #[test]
    fn feed_item_new_rejects_empty_title() {
        // given / when
        let result = FeedItem::new("".to_string(), None, None, None, None);

        // then
        assert_eq!(result.unwrap_err(), FeedItemError::EmptyTitle);
    }
}
