use leptos::prelude::*;
use rustlanges_components::{
    button::{button_class, Variant},
    icons::{ArrowLeft, ArrowRight},
    tag::Tag,
};

use crate::{
    components::{article_card::ArticleCard, article_hero::ArticleHero, new_layout::NewLayout},
    models::article::Article,
};

fn page_url(tag: &str, page: usize) -> String {
    if page == 1 {
        format!("/tags/{}.html", tag.to_lowercase().replace(' ', "-"))
    } else {
        format!(
            "/tags/{}/pages/{page}.html",
            tag.to_lowercase().replace(' ', "-")
        )
    }
}

#[component]
pub fn NewTagPage(
    tag: String,
    articles: Vec<Article>,
    tags: Vec<String>,
    page: usize,
) -> impl IntoView {
    let total = articles.len();
    let pages = total.div_ceil(10);
    let articles = articles
        .chunks(10)
        .nth(page - 1)
        .unwrap_or_default()
        .to_vec();

    let canonical = format!("https://blog.rustlang-es.org{}", page_url(&tag, page));
    let previous = if page > 1 {
        Some(page_url(&tag, page - 1))
    } else {
        None
    };
    let next = if page < pages {
        Some(page_url(&tag, page + 1))
    } else {
        None
    };

    let count = if total == 1 {
        "1 artículo".to_string()
    } else {
        format!("{total} artículos")
    };

    view! {
        <NewLayout
            title=format!("Artículos sobre {tag} | Blog de Rust Lang en Español")
            description=format!("Artículos de la comunidad de Rust Lang en Español sobre {tag}")
            canonical
            image="https://rustlang-es.org/rustlanges_preview.webp"
        >
            <ArticleHero />
            <div class="mx-auto flex max-w-[1040px] flex-col gap-10 px-4 py-8 lg:py-12">
                <header class="flex flex-col gap-4">
                    <a
                        href="/"
                        class="inline-flex items-center gap-1 self-start text-caption transition hover:text-primary-600 dark:hover:text-primary-300"
                    >
                        <ArrowLeft size=16 />
                        "Volver al blog"
                    </a>
                    <div class="flex flex-col gap-2">
                        <p class="text-caption text-neutral-600 dark:text-neutral-300">
                            "Etiqueta"
                        </p>
                        <h1 class="text-h2 first-letter:uppercase">{tag.clone()}</h1>
                    </div>
                    <nav>
                        <ul class="flex flex-wrap gap-2">
                            {tags
                                .into_iter()
                                .map(|other| {
                                    let selected = other == tag;
                                    let href = format!(
                                        "/tags/{}.html",
                                        other.to_lowercase().replace(' ', "-"),
                                    );
                                    view! {
                                        <li>
                                            <a href=href>
                                                <Tag label=other selected />
                                            </a>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    </nav>
                </header>

                <section class="flex flex-col gap-6">
                    <div class="flex justify-between gap-4">
                        <h2 class="text-paragraph-1">{count}</h2>
                        {(pages > 1)
                            .then(|| {
                                view! {
                                    <nav class="flex items-center gap-2">
                                        <a
                                            href=previous.clone()
                                            aria-disabled=previous.is_none().then_some("true")
                                            class=button_class(
                                                Variant::Icon,
                                                Some(
                                                    "size-8 aria-disabled:pointer-events-none aria-disabled:opacity-50"
                                                        .into(),
                                                ),
                                            )
                                        >
                                            <ArrowLeft />
                                        </a>
                                        <span class="text-paragraph-1 font-semibold">
                                            {format!("{page} / {pages}")}
                                        </span>
                                        <a
                                            href=next.clone()
                                            aria-disabled=next.is_none().then_some("true")
                                            class=button_class(
                                                Variant::Icon,
                                                Some(
                                                    "size-8 aria-disabled:pointer-events-none aria-disabled:opacity-50"
                                                        .into(),
                                                ),
                                            )
                                        >
                                            <ArrowRight />
                                        </a>
                                    </nav>
                                }
                            })}
                    </div>
                    <div class="grid gap-6 lg:grid-flow-row-dense lg:grid-cols-2">
                        {articles
                            .into_iter()
                            .enumerate()
                            .map(|(index, article)| {
                                let cover = index % 5 == 1;
                                view! { <ArticleCard article cover /> }
                            })
                            .collect_view()}
                    </div>
                </section>
            </div>
        </NewLayout>
    }
}
