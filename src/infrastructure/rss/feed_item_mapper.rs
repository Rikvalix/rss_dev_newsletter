use crate::domain::rss::model::FeedItem;
use regex::Regex;
use rss::Item;
use sha2::{Digest, Sha256};

/// Map current channel item to FeedItem model
/// Auto detect URL in guid to move it in to link field
///
/// # Arguments
///
/// * `item`: Item from the RSS channel
///
/// returns: FeedItem
pub fn map_channel_item(item: &Item) -> FeedItem {
    let mut guid: String = match &item.guid {
        Some(guid) => guid.value().to_string(),
        None => hash_guid(
            format!(
                "{}{}",
                &item.title.clone().unwrap_or_default(),
                &item.link.clone().unwrap_or_default()
            )
            .as_str(),
        ),
    };

    let mut link = String::new();
    if match_url(&guid) {
        link.push_str(&guid);
        guid = hash_guid(
            format!(
                "{}{}",
                &item.title.clone().unwrap_or_default(),
                &item.link.clone().unwrap_or_default()
            )
            .as_str(),
        );
    }

    FeedItem {
        guid,
        url: item.link.clone().unwrap_or_else(|| link.clone()),
        title: item.title.clone().unwrap_or_default(),
        description: item.description.clone().unwrap_or_default(),
        content: item.content.clone().unwrap_or_default(),
        ..Default::default()
    }
}

fn match_url(url: &str) -> bool {
    let re_url: Regex = Regex::new(r"(https:\/\/www\.|http:\/\/www\.|https:\/\/|http:\/\/)?[a-zA-Z0-9]{2,}(\.[a-zA-Z0-9]{2,})(\.[a-zA-Z0-9]{2,})?").unwrap();
    re_url.is_match(url)
}

fn hash_guid(content: &str) -> String {
    let mut hasher = Sha256::new();
    Digest::update(&mut hasher, content.as_bytes());
    hex::encode(hasher.finalize())
}

#[cfg(test)]
mod tests {

    use rss::Guid;

    use super::*;

    #[test]
    fn guid_present_not_url() {
        // given
        let item = fill_rss_item("Good article", "https://example.com", "abc124");

        let expected = FeedItem {
            feed_id: None,
            guid: String::from("abc124"),
            url: String::from("https://example.com"),
            title: String::from("Good article"),
            description: String::new(),
            content: String::new(),
        };

        // when
        let result = map_channel_item(&item);

        // then
        assert_eq!(expected, result)
    }

    #[test]
    fn guid_url_and_link_are_present() {
        // given
        let item = fill_rss_item(
            "Good article",
            "https://example.com",
            "https://tldr.pangolin/1242",
        );

        let expected = FeedItem {
            feed_id: None,
            guid: String::from("6754789adcaa66bd77d2192e04e2656e02007bb9a0f4e9c87b5f2d7472622f59"),
            url: String::from("https://example.com"),
            title: String::from("Good article"),
            description: String::new(),
            content: String::new(),
        };

        // when
        let result = map_channel_item(&item);

        // then
        assert_eq!(expected, result);
    }

    #[test]
    fn guid_url_present_and_link_missing() {
        // given
        let item = fill_rss_item("Good article", "", "https://tldr.pangolin/1242");

        let expected = FeedItem {
            feed_id: None,
            guid: String::from("4fdf747febd8d044fa5ae236d01cd6480ebc259c038e0432a99a65131e7d6a45"),
            url: String::from(""),
            title: String::from("Good article"),
            description: String::new(),
            content: String::new(),
        };

        // when
        let result = map_channel_item(&item);

        // then
        assert_eq!(expected, result);
    }

    #[test]
    fn guid_missing() {
        // given
        let mut item = fill_rss_item("Good article", "https://tldr.pangolin/1242", "");
        item.guid = None;

        let expected = FeedItem {
            feed_id: None,
            guid: String::from("b218aed5ce7baf8cbe615ae886c30f55c9d334f0e068e18501ca9ac388f283d0"),
            url: String::from("https://tldr.pangolin/1242"),
            title: String::from("Good article"),
            description: String::new(),
            content: String::new(),
        };

        // when
        let result = map_channel_item(&item);

        // then
        assert_eq!(expected, result);
    }

    #[test]
    fn guid_and_title_missings() {
        // given
        let mut item = fill_rss_item("", "https://tldr.pangolin/1242", "");
        item.guid = None;
        item.title = None;

        let expected = FeedItem {
            feed_id: None,
            guid: String::from("5f5e6fa38339d34877b253a97c349334e66294d0178a243edb209126535434bd"),
            url: String::from("https://tldr.pangolin/1242"),
            title: String::from(""),
            description: String::new(),
            content: String::new(),
        };

        // when
        let result = map_channel_item(&item);

        // then
        assert_eq!(expected, result);
    }

    #[test]
    fn url_is_found() {
        // given
        let urls: [&str; 5] = [
            "https://example.com/",
            "http://example.com",
            "example.com",
            "https://www.example.com",
            "12.34",
        ];

        // when
        for url in &urls {
            // then
            assert!(match_url(url), "expected {url} to be detected as URL");
        }
    }

    #[test]
    fn url_is_not_found() {
        // given
        let urls: [&str; 2] = ["example", "1.32.3"];

        // when
        for url in &urls {
            // then
            assert!(!match_url(url), "expected {url} not to be detected as URL");
        }
    }

    #[test]
    fn guid_url_moves_to_url_when_link_is_none() {
        // given
        let mut item = fill_rss_item(
            "Good article",
            "https://example.com",
            "https://tldr.pangolin/1242",
        );
        item.link = None;

        let expected = FeedItem {
            feed_id: None,
            guid: hash_guid("Good article"),
            url: String::from("https://tldr.pangolin/1242"),
            title: String::from("Good article"),
            description: String::new(),
            content: String::new(),
        };

        // when
        let result = map_channel_item(&item);

        // then
        assert_eq!(expected, result);
    }

    #[test]
    fn missing_optional_fields_become_empty_strings() {
        // given
        let mut item = fill_rss_item("", "https://example.com", "abc124");
        item.title = None;

        // when
        let result = map_channel_item(&item);

        // then
        assert!(result.title.is_empty());
        assert!(result.description.is_empty());
        assert!(result.content.is_empty());
    }

    #[test]
    fn hash_guid_is_deterministic() {
        // given
        let content = "contenu";

        // when
        let first = hash_guid(content);
        let second = hash_guid(content);

        // then
        assert_eq!(first, second);
    }

    #[test]
    fn hash_guid_empty_string_matches_known_sha256() {
        // given
        let empty = "";

        // when
        let result = hash_guid(empty);

        // then
        assert_eq!(
            result,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn hash_guid_produces_64_hex_chars() {
        // given
        let content = "contenu";

        // when
        let result = hash_guid(content);

        // then
        assert_eq!(result.len(), 64);
        assert!(result.chars().all(|c| c.is_ascii_hexdigit()));
    }

    fn fill_rss_item(title: &str, link: &str, guid_value: &str) -> Item {
        Item {
            title: Some(title.to_string()),
            link: Some(link.to_string()),
            guid: Some(Guid {
                value: guid_value.to_string(),
                permalink: true,
            }),
            ..Default::default()
        }
    }
}
