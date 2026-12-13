use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FeedId(pub i64);

impl FeedId {
    pub fn new(value: i64) -> Self {
        FeedId(value)
    }
}

impl fmt::Display for FeedId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FeedItemId(pub i64);

impl FeedItemId {
    pub fn new(value: i64) -> Self {
        FeedItemId(value)
    }
}

impl fmt::Display for FeedItemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Guid(pub String);

impl Guid {
    pub fn new(value: String) -> Result<Self, EmptyGuidError> {
        if value.trim().is_empty() {
            return Err(EmptyGuidError);
        }
        Ok(Guid(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Guid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for Guid {
    type Err = EmptyGuidError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Guid::new(s.to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FeedUrl(pub String);

impl FeedUrl {
    pub fn new(value: String) -> Result<Self, InvalidUrlError> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(InvalidUrlError::Empty);
        }
        if !trimmed.starts_with("http://") && !trimmed.starts_with("https://") {
            return Err(InvalidUrlError::NotHttp);
        }
        Ok(FeedUrl(trimmed.to_string()))
    }
}

impl fmt::Display for FeedUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EmptyGuidError;

impl fmt::Display for EmptyGuidError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "guid must not be empty")
    }
}

impl std::error::Error for EmptyGuidError {}

#[derive(Debug, Clone, PartialEq)]
pub enum InvalidUrlError {
    Empty,
    NotHttp,
}

impl fmt::Display for InvalidUrlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InvalidUrlError::Empty => write!(f, "url must not be empty"),
            InvalidUrlError::NotHttp => write!(f, "url must start with http:// or https://"),
        }
    }
}

impl std::error::Error for InvalidUrlError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feed_id_wraps_db_value() {
        // given / when / then
        assert_eq!(FeedId::new(42).0, 42);
    }

    #[test]
    fn guid_rejects_empty() {
        // given / when / then
        assert!(Guid::new("  ".to_string()).is_err());
        assert_eq!(Guid::new("abc".to_string()).unwrap().0, "abc");
    }

    #[test]
    fn feed_url_validates_scheme() {
        // given / when / then
        assert!(FeedUrl::new("ftp://x".to_string()).is_err());
        assert!(FeedUrl::new("".to_string()).is_err());
        assert!(FeedUrl::new("https://tldr.tech/rss".to_string()).is_ok());
    }
}
