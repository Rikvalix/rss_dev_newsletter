use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum FeedError {
    EmptyTitle,
    EmptyUrl,
}

impl fmt::Display for FeedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FeedError::EmptyTitle => write!(f, "feed title must not be empty"),
            FeedError::EmptyUrl => write!(f, "feed url must not be empty"),
        }
    }
}

impl std::error::Error for FeedError {}

#[derive(Debug, Clone, PartialEq)]
pub enum FeedItemError {
    EmptyGuid,
    EmptyTitle,
}

impl fmt::Display for FeedItemError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FeedItemError::EmptyGuid => write!(f, "feed item guid must not be empty"),
            FeedItemError::EmptyTitle => write!(f, "feed item title must not be empty"),
        }
    }
}

impl std::error::Error for FeedItemError {}
