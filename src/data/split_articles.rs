use crate::models::article::Article;

pub fn split_articles(
    articles: Vec<Article>,
) -> (Option<Article>, Option<Article>, Vec<Article>, Vec<Article>) {
    let mut announcement = None;
    let mut this_week = None;
    let mut featured = Vec::new();
    let mut latest = Vec::new();

    for article in articles {
        let is_announcement = article.has_tag("anuncio de la comunidad");
        let is_this_week = article.number_of_week.is_some();

        if is_announcement && announcement.is_none() {
            announcement = Some(article);
        } else if is_this_week && this_week.is_none() {
            this_week = Some(article);
        } else if !is_announcement && !is_this_week && featured.len() < 2 {
            featured.push(article);
        } else {
            latest.push(article);
        }
    }

    (announcement, this_week, featured, latest)
}
