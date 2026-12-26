use std::collections::BTreeSet;

use crate::models::article::Article;

pub fn unique_tags(articles: &[Article]) -> Vec<String> {
    let mut tags = BTreeSet::new();
    for article in articles {
        for tag in article.tags.iter().flatten() {
            tags.insert(tag.clone());
        }
    }
    tags.into_iter().collect()
}
