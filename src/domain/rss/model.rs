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

#[derive(Debug, Default)]
pub struct FeedItem {
    pub feed_id: Option<u32>,
    pub guid: String,
    pub url: String,
    pub title: String,
    pub description: String,
    pub content: String,
}

#[derive(Debug, Clone, Copy, EnumString, Serialize, Deserialize, PartialEq)]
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

    use super::*;

    #[test]
    fn default_type_is_tech() {
        // given
        let default_type = Type::default();

        // then
        assert_eq!(default_type, Type::Tech);
    }

    #[test]
    fn tech_from_str() {
        // given
        let tech = Type::from_str("Tech");

        // then
        assert!(tech.is_ok());
        assert_eq!(Type::Tech, tech.unwrap());
    }

    #[test]
    fn invalid_from_lowercase_type() {
        // given
        let invalid_value = Type::from_str("tech");

        // then
        assert!(invalid_value.is_err());
    }

    #[test]
    fn invalid_from_random_value() {
        // given
        let invalid_value = Type::from_str("RANDOM");

        // then
        assert!(invalid_value.is_err());
    }

    #[test]
    fn ai_display() {
        // given
        let ai_type = Type::Ai.to_string();

        // then
        assert_eq!("AI", ai_type);
    }

    #[test]
    fn tech_display() {
        // given
        let tech_type = Type::Tech.to_string();

        // then
        assert_eq!("TECH", tech_type);
    }

    #[test]
    fn data_display() {
        // given
        let data_type = Type::Data.to_string();

        // then
        assert_eq!("DATA", data_type);
    }

    #[test]
    fn dev_ops_display() {
        // given
        let dev_ops_type = Type::DevOps.to_string();

        // then
        assert_eq!("DEVOPS", dev_ops_type);
    }

    #[test]
    fn unknown_display() {
        // given
        let unknown_display = Type::Unknown.to_string();

        // then
        assert_eq!("UNKNOWN", unknown_display);
    }
}
