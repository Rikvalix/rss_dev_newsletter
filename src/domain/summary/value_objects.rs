use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewsletterContent(pub String);

impl fmt::Display for NewsletterContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
