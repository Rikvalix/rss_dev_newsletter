use serde::{Deserialize, Serialize};
use std::fmt;
use std::fmt::Formatter;
use strum_macros::EnumString;

#[derive(Debug, Default)]
pub struct Feed {
    pub title: String,
    pub url: String,
    pub feed_type: Type,
    pub is_active: bool,
}

#[derive(Debug, Default, PartialEq)]
pub struct FeedItem {
    pub feed_id: Option<u32>,
    pub guid: String,
    pub url: String,
    pub title: String,
    pub description: String,
    pub content: String,
}

#[derive(Debug, Clone, Copy, EnumString, Eq, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "UPPERCASE")]
pub enum Type {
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

impl Default for Type {
    fn default() -> Self {
        Type::Tech
    }
}

#[cfg(test)]
mod tests {

    use std::str::FromStr;

    use super::*;

    #[test]
    fn feed_item_default() {
        // given
        let feed_item_default = FeedItem::default();

        // then
        assert_eq!(feed_item_default.feed_id, None);
        assert!(String::is_empty(&feed_item_default.guid));
        assert!(String::is_empty(&feed_item_default.url));
        assert!(String::is_empty(&feed_item_default.title));
        assert!(String::is_empty(&feed_item_default.content));
        assert!(String::is_empty(&feed_item_default.description));
    }

    #[test]
    fn feed_default() {
        // given
        let feed_default = Feed::default();

        // then
        assert!(String::is_empty(&feed_default.title));
        assert!(String::is_empty(&feed_default.url));
        assert_eq!(feed_default.feed_type, Type::Tech);
        assert_eq!(feed_default.is_active, false);
    }

    #[test]
    fn default_type_is_tech() {
        // given
        let default_type = Type::default();

        // then
        assert_eq!(default_type, Type::Tech);
    }

    #[test]
    fn invalid_from_lowercase_type() {
        // given
        let invalid_value: Result<Type, strum::ParseError> = Type::from_str("tech");

        // then
        assert!(invalid_value.is_err());
    }

    #[test]
    fn invalid_from_random_value() {
        // given
        let invalid_value: Result<Type, strum::ParseError> = Type::from_str("RANDOM");

        // then
        assert!(invalid_value.is_err());
    }

    #[test]
    fn extract_from_string() {
        // given
        let type_mapping: [(Type, &str); 5] = [
            (Type::Ai, "Ai"),
            (Type::Tech, "Tech"),
            (Type::Data, "Data"),
            (Type::DevOps, "DevOps"),
            (Type::Unknown, "Unknown"),
        ];

        // when
        for type_entry in &type_mapping {
            let type_result = Type::from_str(&type_entry.1.to_string());

            // then
            assert_eq!(type_entry.0.to_owned(), type_result.unwrap());
        }
    }

    #[test]
    fn display_all_variants() {
        // given
        let type_mapping: [(Type, &str); 5] = [
            (Type::Ai, "AI"),
            (Type::Tech, "TECH"),
            (Type::Data, "DATA"),
            (Type::DevOps, "DEVOPS"),
            (Type::Unknown, "UNKNOWN"),
        ];

        // when
        for type_entry in &type_mapping {
            // then
            assert_eq!(type_entry.1.to_owned(), type_entry.0.to_string())
        }
    }
}
