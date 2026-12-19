use serde::Serialize;

use crate::{data::split_articles::split_articles, models::article::Article};

// TODO: Maybe I can reuse the Article model instead of create this struct
// I know but maybe it takes time, I need to iterate this later
#[derive(Serialize)]
struct ArticleJson {
    title: String,
    description: String,
    date: String,
    date_string: String,
    number: Option<u32>,
    slug: String,
    thumbnail: String,
    tags: Vec<String>,
    highlighted: bool,
}

pub fn articles_json(articles: &[Article]) -> Result<String, serde_json::Error> {
    let (announcement, this_week, featured, _) = split_articles(articles.to_vec());

    let mut highlighted = Vec::new();
    for article in announcement.iter().chain(&this_week).chain(&featured) {
        highlighted.push(article.slug.clone());
    }

    let mut articles_json = Vec::new();
    for article in articles {
        articles_json.push(ArticleJson {
            title: article.title.clone(),
            description: article.description.clone(),
            date: article.date.to_string(),
            date_string: article
                .date_string
                .clone()
                .unwrap_or_default()
                .trim()
                .to_string(),
            number: article.number_of_week,
            slug: article.slug.clone(),
            thumbnail: article.thumbnail_or_default(),
            tags: article.tags.clone().unwrap_or_default(),
            highlighted: highlighted.contains(&article.slug),
        });
    }

    serde_json::to_string(&articles_json)
}
