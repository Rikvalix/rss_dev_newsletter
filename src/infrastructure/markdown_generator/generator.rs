use crate::domain::ai::model::AiSummaryResponse;
use crate::domain::rss::model::FeedItem;
use markdown_gen::markdown::{AsMarkdown, Link, Markdown};
use regex::Regex;

pub fn summary_generator(summary: &AiSummaryResponse, feeds: &[FeedItem]) -> String {
    let mut buffer = Vec::new();
    let mut md = Markdown::new(&mut buffer);

    // Header
    md.write(summary.global_title.heading(1)).unwrap();
    md.write(summary.introduction.as_str()).unwrap();

    md.write("Ce résumé a été généré via l'intelligence artificielle.".italic())
        .unwrap();

    // Content
    let re_articles = Regex::new(r"\[\d+\]").unwrap();
    for section in &summary.sections {
        // Replace article number by link
        let new_content =
            re_articles.replace_all(section.content.as_str(), |caps: &regex::Captures| {
                let article_id_str = &caps[1];

                let is_match = |f: &&FeedItem| match article_id_str.parse::<i64>() {
                    Ok(id_num) => f.id.map(|id| id.0) == Some(id_num),
                    Err(_) => false,
                };

                if let Some(feed) = feeds.iter().find(|f| is_match(f)) {
                    format!("[lien]({})", feed.url)
                } else {
                    "*article indisponible*".to_string()
                }
            });

        md.write(section.sub_title.heading(3)).unwrap();
        md.write(new_content.into_owned().as_str()).unwrap();

        section.source_ids.iter().for_each(|id| {
            let link = feeds.iter().find(|f| f.id.map(|i| i.0) == Some(*id));
            if let Some(item) = link {
                md.write(Link::new(item.url.as_str()).append(item.title.as_str()))
                    .unwrap();
                md.write("\n").unwrap();
            }
        })
    }
    String::from_utf8(buffer).unwrap()
}
