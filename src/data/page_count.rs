use crate::{data::split_articles::split_articles, models::article::Article};

pub fn page_count(articles: &[Article]) -> usize {
    let (_, _, _, latest) = split_articles(articles.to_vec());
    latest.len().div_ceil(5)
}
