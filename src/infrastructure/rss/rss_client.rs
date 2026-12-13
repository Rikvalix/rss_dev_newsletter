use std::error::Error;

use reqwest::header::{ACCEPT, CONTENT_TYPE, HeaderMap, USER_AGENT};

const USER_AGENT_VALUE: &str =
    "Mozilla/5.0 (X11; Linux x86_64; rv:128.0) Gecko/20100101 Firefox/128.0 rss_dev_newsletter";

#[derive(Clone, Debug)]
pub struct RssAdapter {
    client: reqwest::Client,
}

impl Default for RssAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl RssAdapter {
    pub fn new() -> Self {
        let mut headers = HeaderMap::new();
        headers.insert(USER_AGENT, USER_AGENT_VALUE.parse().unwrap());
        headers.insert(
            ACCEPT,
            "application/rss+xml, application/atom+xml, application/feed+json, application/xml, text/xml, */*"
                .parse()
                .unwrap(),
        );
        let client = reqwest::Client::builder()
            .default_headers(headers)
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        RssAdapter { client }
    }
    pub async fn fetch(&self, url: &str) -> Result<rss::Channel, Box<dyn Error>> {
        let response = self.client.get(url).send().await?.error_for_status()?;
        let content_type = response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("unknown")
            .to_string();
        let body = response.bytes().await?;
        rss::Channel::read_from(&body[..]).map_err(|err| {
            format!(
                "invalid RSS/XML from {url} (content-type: {content_type}, {} bytes, starts with {:?}): {err}",
                body.len(),
                &body[..body.len().min(120)]
            )
            .into()
        })
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use flate2::{Compression, write::GzEncoder};
    use httpmock::MockServer;

    use super::*;

    const RSS_XML: &str = r#"<?xml version="1.0"?><rss version="2.0"><channel>
        <title>Test</title><link>https://example.com</link><description>d</description>
        <item><title>Item 1</title><link>https://example.com/1</link><guid>g1</guid></item>
    </channel></rss>"#;

    #[tokio::test]
    async fn fetch_parses_valid_rss_channel() {
        // given
        let server = MockServer::start();

        let rss_mock = server.mock(|when, then| {
            when.method("GET").path("/feed");
            then.status(200)
                .header("content-type", "application/xml")
                .body(RSS_XML);
        });

        // when
        let result = RssAdapter::new().fetch(&server.url("/feed")).await;

        // then
        let channel = result.unwrap();
        assert_eq!(channel.title, "Test");
        assert_eq!(channel.items.len(), 1);

        rss_mock.assert();
    }

    #[tokio::test]
    async fn fetch_sends_user_agent_and_accept() {
        // given
        let server = MockServer::start();

        let rss_mock = server.mock(|when, then| {
            when.header("user-agent", USER_AGENT_VALUE)
                .header_exists("accept");
            then.status(200).body(RSS_XML);
        });
        // when
        let result = RssAdapter::new().fetch(&server.url("/")).await;

        // then
        assert!(result.is_ok());

        rss_mock.assert();
    }

    #[tokio::test]
    async fn fetch_decompresses_gzip_encoded_body() {
        // given
        let server = MockServer::start();

        let rss_mock = server.mock(|when, then| {
            when.header_exists("user-agent");
            then.status(200)
                .header("content-type", "application/xml")
                .header("content-encoding", "gzip")
                .body(gzip(RSS_XML));
        });
        // when
        let result = RssAdapter::new().fetch(&server.url("/")).await;

        // then
        let channel = result.unwrap();
        assert_eq!(channel.title, "Test");
        assert_eq!(channel.items.len(), 1);

        rss_mock.assert();
    }

    #[tokio::test]
    async fn fetch_returns_other_body_than_xml() {
        // given
        let server = MockServer::start();

        let rss_mock = server.mock(|when, then| {
            when.method("GET").path("/feed");
            then.status(200)
                .header("content-type", "text/html")
                .body("<!doctype html>");
        });

        // when
        let result = RssAdapter::new().fetch(&server.url("/feed")).await;

        // then
        let err = result.unwrap_err().to_string();
        assert!(err.contains("invalid RSS/XML"), "unexpected error: {err}");
        assert!(err.contains("text/html"), "unexpected error: {err}");

        rss_mock.assert();
    }

    fn gzip(body: &str) -> Vec<u8> {
        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
        enc.write_all(body.as_bytes()).unwrap();
        enc.finish().unwrap()
    }
}
