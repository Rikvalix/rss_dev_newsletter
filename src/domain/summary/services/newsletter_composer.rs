use crate::domain::ai::model::AiSummaryResponse;
use crate::domain::rss::model::FeedItem;
use crate::domain::summary::value_objects::NewsletterContent;
use regex::Regex;

pub struct NewsletterComposer;

impl NewsletterComposer {
    pub fn compose(summary: &AiSummaryResponse, feeds: &[FeedItem]) -> NewsletterContent {
        let mut out = String::new();

        out.push_str(&format!("# {}\n\n", summary.global_title));
        out.push_str(&summary.introduction);
        out.push_str("\n\n*Ce résumé a été généré via l'intelligence artificielle.*\n");

        let re_articles = Regex::new(r"\[(\d+)\]").unwrap();

        for section in &summary.sections {
            let new_content =
                re_articles.replace_all(section.content.as_str(), |caps: &regex::Captures| {
                    let id_str = &caps[1];
                    match id_str.parse::<i64>() {
                        Ok(id_num) => {
                            match feeds.iter().find(|f| f.id.map(|i| i.0) == Some(id_num)) {
                                Some(feed) => format!("[lien]({})", feed.url),
                                None => "*article indisponible*".to_string(),
                            }
                        }
                        Err(_) => "*article indisponible*".to_string(),
                    }
                });

            out.push_str(&format!("\n### {}\n\n{}\n", section.sub_title, new_content));

            for id in &section.source_ids {
                if let Some(item) = feeds.iter().find(|f| f.id.map(|i| i.0) == Some(*id)) {
                    out.push_str(&format!("\n- [{}]({})", item.title, item.url));
                }
            }
            out.push('\n');
        }

        NewsletterContent(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ai::model::{AiSummaryContentItems, AiSummaryResponse};
    use crate::domain::rss::value_objects::FeedItemId;

    fn feed_item(id: i64, title: &str, url: &str) -> FeedItem {
        FeedItem {
            id: Some(FeedItemId::new(id)),
            title: title.to_string(),
            url: url.to_string(),
            ..Default::default()
        }
    }

    fn summary() -> AiSummaryResponse {
        AiSummaryResponse {
            global_title: "Brief IA du jour".to_string(),
            introduction: "Voici les articles sélectionnés.".to_string(),
            sections: vec![AiSummaryContentItems {
                sub_title: "Rust".to_string(),
                source_ids: vec![1],
                content: "Un article sur Rust [1] et un autre [99].".to_string(),
            }],
        }
    }

    #[test]
    fn compose_includes_title_and_introduction() {
        // given
        let content = NewsletterComposer::compose(&summary(), &[]);

        // when / then
        assert!(content.0.contains("# Brief IA du jour"));
        assert!(content.0.contains("Voici les articles sélectionnés."));
    }

    #[test]
    fn compose_replaces_known_article_ref_with_link() {
        // given
        let items = vec![feed_item(1, "Rust 2024", "https://blog.rust-lang.org/2024")];

        // when
        let content = NewsletterComposer::compose(&summary(), &items);

        // then
        assert!(
            content
                .0
                .contains("[lien](https://blog.rust-lang.org/2024)")
        );
    }

    #[test]
    fn compose_marks_unknown_article_ref_unavailable() {
        // given
        let items = vec![feed_item(1, "Rust 2024", "https://example.com")];

        // when
        let content = NewsletterComposer::compose(&summary(), &items);

        // then
        assert!(content.0.contains("*article indisponible*"));
    }

    #[test]
    fn compose_lists_source_links() {
        // given
        let items = vec![feed_item(1, "Rust 2024", "https://blog.rust-lang.org/2024")];

        // when
        let content = NewsletterComposer::compose(&summary(), &items);

        // then
        assert!(
            content
                .0
                .contains("- [Rust 2024](https://blog.rust-lang.org/2024)")
        );
    }

    #[test]
    fn compose_includes_section_subtitle() {
        // given / when
        let content = NewsletterComposer::compose(&summary(), &[]);

        // then
        assert!(content.0.contains("### Rust"));
    }
}
