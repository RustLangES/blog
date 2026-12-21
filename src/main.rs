#![recursion_limit = "256"]

pub mod components;
pub mod data;
pub mod meta;
pub mod models;
pub mod pages;
pub mod render;
pub mod ssg;
pub mod utils;

use std::{
    fs::{self, ReadDir},
    path::Path,
    sync::LazyLock,
};

use futures::future::join_all;
use futures_concurrency::prelude::*;
use gray_matter::{engine::YAML, Matter};
use models::article::Article;

use ssg::Ssg;
use tokio::sync::RwLock;
use utils::generate_feed_rss;

use crate::data::{articles_json::articles_json, page_count::page_count, unique_tags::unique_tags};
use crate::pages::{
    new_article_page::{NewArticlePage, NewArticlePageProps},
    new_home::{NewHomepage, NewHomepageProps},
    new_tag_page::{NewTagPage, NewTagPageProps},
};

pub static ARTICLES: LazyLock<RwLock<Vec<Article>>> =
    LazyLock::new(|| RwLock::new(Vec::with_capacity(1010)));

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let articles = list_articles()?;
    ARTICLES.write().await.extend(articles.clone()); // Set the articles in the ARTICLES static variable
    let out = Path::new("./out/blog");
    if !out.exists() {
        std::fs::create_dir_all(out).expect("Cannot create 'out' directory");
    }

    copy_dir_all("./assets", "./out/blog/assets").expect("Cannot copy 'assets' folder");
    copy_dir_all("./src/scripts/articles", "./out/blog/scripts/articles")
        .expect("Cannot copy 'scripts/articles' folder");

    let ssg = Ssg::new(out);

    // generate the pages
    (
        generate_homepage(articles.clone(), &ssg),
        generate_pages(articles.clone(), &ssg),
        generate_articles_json(articles.clone()),
        generate_post_pages(articles.clone(), &ssg),
        generate_esta_semana_en_rust(articles.clone(), &ssg),
        generate_tag_pages(articles.clone(), &ssg),
    )
        .try_join()
        .await?;

    Ok(())
}

fn copy_dir_all(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> std::io::Result<()> {
    fs::create_dir_all(&dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_dir_all(entry.path(), dst.as_ref().join(entry.file_name()))?;
        } else {
            fs::copy(entry.path(), dst.as_ref().join(entry.file_name()))?;
        }
    }
    Ok(())
}

async fn generate_homepage(
    articles: Vec<Article>,
    ssg: &Ssg<'_>,
) -> Result<(), Box<dyn std::error::Error>> {
    ssg.gen("index.html".to_owned(), move || {
        NewHomepage(NewHomepageProps { articles, page: 1 })
    })
    .await?;

    Ok(())
}

async fn generate_articles_json(articles: Vec<Article>) -> Result<(), Box<dyn std::error::Error>> {
    tokio::fs::write("./out/blog/articles.json", articles_json(&articles)?).await?;

    Ok(())
}

async fn generate_esta_semana_en_rust(
    articles: Vec<Article>,
    ssg: &Ssg<'_>,
) -> Result<(), Box<dyn std::error::Error>> {
    let articles = articles
        .into_iter()
        .filter(|article| article.number_of_week.is_some())
        .collect::<Vec<Article>>();

    generate_feed_rss(
        &articles,
        "./out/blog/this_week_feed.xml",
        "Esta Semana en Rust",
        "Revisa que esta pasando en la comunidad de Rust Lang en Español",
        Some("tags/esta-semana-en-rust.html"),
    );

    generate_article_pages(articles, ssg).await
}

async fn generate_post_pages(
    articles: Vec<Article>,
    ssg: &Ssg<'_>,
) -> Result<(), Box<dyn std::error::Error>> {
    let articles = articles
        .clone()
        .into_iter()
        .filter(|a| a.number_of_week.is_none())
        .collect::<Vec<Article>>();

    generate_feed_rss(
        &articles,
        "./out/blog/feed.xml",
        "Blog de RustLangES",
        "Enterate del mejor contenido en Español sobre Rust",
        None,
    );

    generate_article_pages(articles, ssg).await
}

async fn generate_article_pages(
    articles: Vec<Article>,
    ssg: &Ssg<'_>,
) -> Result<(), Box<dyn std::error::Error>> {
    tokio::fs::create_dir_all("./out/blog/articles").await?;

    let mut generate_articles = Vec::new();
    for (index, article) in articles.iter().enumerate() {
        let article = article.clone();
        let previous = articles.get(index + 1).cloned();
        let next = if index > 0 {
            articles.get(index - 1).cloned()
        } else {
            None
        };

        generate_articles.push(ssg.gen(format!("articles/{}.html", article.slug), move || {
            NewArticlePage(NewArticlePageProps {
                article,
                previous,
                next,
            })
        }));
    }

    join_all(generate_articles).await;

    Ok(())
}

async fn generate_tag_pages(
    articles: Vec<Article>,
    ssg: &Ssg<'_>,
) -> Result<(), Box<dyn std::error::Error>> {
    let tags = unique_tags(&articles);

    let mut generate_tags = Vec::new();
    for tag in &tags {
        let slug = tag.to_lowercase().replace(' ', "-");

        let mut tag_articles: Vec<Article> = Vec::new();
        for article in &articles {
            if article.has_tag(tag) {
                tag_articles.push(article.clone());
            }
        }

        // This is for the pagination, the first page is the base but if we interact
        // with the next page button we need to fetch the json and show that
        // statically for the crawlers
        let pages = tag_articles.len().div_ceil(10);
        if pages > 1 {
            tokio::fs::create_dir_all(format!("./out/blog/tags/{slug}/pages")).await?;
        }

        for page in 1..=pages {
            let path = if page == 1 {
                format!("tags/{slug}.html")
            } else {
                format!("tags/{slug}/pages/{page}.html")
            };
            let tag = tag.clone();
            let articles = tag_articles.clone();
            let tags = tags.clone();
            generate_tags.push(ssg.gen(path, move || {
                NewTagPage(NewTagPageProps {
                    tag,
                    articles,
                    tags,
                    page,
                })
            }));
        }
    }

    for result in join_all(generate_tags).await {
        result?;
    }

    Ok(())
}

fn list_articles() -> Result<Vec<Article>, Box<dyn std::error::Error>> {
    let mut articles = Vec::with_capacity(10);
    let article_folder = fs::read_dir("./articles")?;
    articles.append(&mut posts_from_folder(article_folder)?);

    let esta_semana_en_rust_folder = fs::read_dir("./esta_semana_en_rust")?;
    articles.append(&mut posts_from_folder(esta_semana_en_rust_folder)?);

    articles.sort_by_key(|b| std::cmp::Reverse(b.date));

    Ok(articles)
}

fn posts_from_folder(paths: ReadDir) -> Result<Vec<Article>, Box<dyn std::error::Error>> {
    let mut articles = Vec::with_capacity(10);

    for path in paths {
        let file = path?.path();
        let algo = fs::read_to_string(file.clone())?;
        let matter = Matter::<YAML>::new();
        let Some(parsed_entity) = matter.parse_with_struct(&algo) else {
            println!("Error parsing file: {}", file.display());
            continue;
        };
        let content = parsed_entity.content.clone();
        let mut article: Article = parsed_entity.data;
        article.content = content;
        if article.slug.is_empty() {
            // path without extension
            let filename_without_extension = file.file_stem().unwrap().to_str().unwrap();
            article.slug = filename_without_extension.to_string();
        }
        if article.date_string.is_none() {
            article.date_string = Some(
                article
                    .date
                    .format_localized("%e de %B del %Y", chrono::Locale::es_ES)
                    .to_string(),
            );
        }
        articles.push(article);
    }
    Ok(articles)
}
async fn generate_pages(
    articles: Vec<Article>,
    ssg: &Ssg<'_>,
) -> Result<(), Box<dyn std::error::Error>> {
    tokio::fs::create_dir_all("./out/blog/pages").await?;

    // The first page is the homepage, generated by generate_homepage
    let mut generate_pages = Vec::new();
    for page in 2..=page_count(&articles) {
        let articles = articles.clone();
        generate_pages.push(ssg.gen(format!("pages/{page}.html"), move || {
            NewHomepage(NewHomepageProps { articles, page })
        }));
    }

    for result in join_all(generate_pages).await {
        result?;
    }

    Ok(())
}
