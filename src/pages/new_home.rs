use leptos::prelude::*;
use rustlanges_components::{
    button::{button_class, Variant},
    icons::{ArrowLeft, ArrowRight},
    input::{Filter, InputSearch},
};

use crate::{
    components::{article_card::ArticleCard, hero::Hero, new_layout::NewLayout},
    data::{split_articles::split_articles, unique_tags::unique_tags},
    models::article::Article,
};

fn page_url(page: usize) -> String {
    if page == 1 {
        "/".to_string()
    } else {
        format!("/pages/{page}.html")
    }
}

#[component]
pub fn NewHomepage(articles: Vec<Article>, page: usize) -> impl IntoView {
    let tags = unique_tags(&articles);
    let (announcement, this_week, featured, latest) = split_articles(articles);
    let pages = latest.len().div_ceil(5);
    let latest = latest.chunks(5).nth(page - 1).unwrap_or_default().to_vec();

    let canonical = format!("https://blog.rustlang-es.org{}", page_url(page));
    let previous = if page > 1 {
        Some(page_url(page - 1))
    } else {
        None
    };
    let next = if page < pages {
        Some(page_url(page + 1))
    } else {
        None
    };

    let template_article = Article {
        number_of_week: Some(0),
        tags: Some(vec![String::new()]),
        ..Default::default()
    };

    let mut filters: Vec<Filter> = vec![];
    for tag in tags {
        filters.push(Filter {
            label: tag.clone(),
            value: tag,
        });
    }

    view! {
        <NewLayout canonical image="https://rustlang-es.org/rustlanges_preview.webp">
            <Hero />
            <div class="mx-auto flex max-w-[1040px] flex-col gap-10 px-4 py-6 lg:pb-10">
                {announcement
                    .map(|article| {
                        view! {
                            <ArticleCard
                                article
                                featured=true
                                class="bg-secondary-100 dark:bg-secondary-300 dark:text-black"
                            />
                        }
                    })} <section class="flex flex-col gap-6">
                    <div class="flex flex-col gap-2">
                        <h2 class="text-center text-h2">"Artículos"</h2>
                        <p class="text-paragraph-1">"Destacados"</p>
                    </div>
                    <div class="grid gap-6 lg:grid-cols-2">
                        {this_week
                            .map(|article| {
                                view! { <ArticleCard article featured=true cover=true /> }
                            })}
                        {featured
                            .into_iter()
                            .map(|article| view! { <ArticleCard article featured=true /> })
                            .collect_view()}
                    </div>
                </section>
                <section
                    id="todos"
                    data-articles=""
                    data-page=page
                    class="flex scroll-mt-4 flex-col gap-6"
                >
                    <div class="flex items-center justify-between gap-4">
                        <h2 class="text-paragraph-1">"Todos"</h2>
                        <nav aria-label="Paginación" class="flex items-center gap-2">
                            <a
                                href=previous.clone()
                                aria-disabled=previous.is_none().then_some("true")
                                data-page-previous=""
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
                            <span data-page-current="" class="text-paragraph-1 font-semibold">
                                {page}
                            </span>
                            <a
                                href=next.clone()
                                aria-disabled=next.is_none().then_some("true")
                                aria-label="Página siguiente"
                                data-page-next=""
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
                    </div>
                    <InputSearch filters />
                    <div
                        data-articles-grid=""
                        class="grid gap-2 gap-6 lg:grid-flow-row-dense lg:grid-cols-2"
                    >
                        {latest
                            .into_iter()
                            .enumerate()
                            .map(|(index, article)| {
                                let cover = index == 1;
                                view! { <ArticleCard article cover /> }
                            })
                            .collect_view()}
                    </div>
                    <p data-articles-empty="" class="hidden text-center text-paragraph-1">
                        "No se encontraron artículos"
                    </p>
                    <template data-article-template="">
                        <ArticleCard article=template_article cover=true />
                    </template>
                </section>
            </div>
            <script type="module" src="/scripts/articles/main.js"></script>
        </NewLayout>
    }
}
