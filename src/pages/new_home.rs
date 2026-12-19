use leptos::prelude::*;

use crate::{
    components::{article_card::ArticleCard, hero::Hero, new_layout::NewLayout},
    models::article::Article,
};

#[component]
pub fn NewHomepage(articles: Vec<Article>) -> impl IntoView {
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
        } else if latest.len() < 5 {
            latest.push(article);
        }
    }

    view! {
        <NewLayout
            canonical="https://blog.rustlang-es.org"
            image="https://rustlang-es.org/rustlanges_preview.webp"
        >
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
                    })}
                <section class="flex flex-col gap-6">
                    <div class="flex flex-col gap-2">
                        <h2 class="text-center text-h2">"Artículos"</h2>
                        <p class="text-paragraph-1">"Destacados"</p>
                    </div>
                    <div class="grid gap-6 lg:grid-cols-2">
                        {this_week
                            .map(|article| {
                                view! {
                                    <ArticleCard
                                        article
                                        featured=true
                                        // This should be change maybe in the future
                                        cover="/assets/new/images/esta-semana-orange.png"
                                        class="lg:row-span-2"
                                    />
                                }
                            })}
                        {featured
                            .into_iter()
                            .map(|article| view! { <ArticleCard article featured=true /> })
                            .collect_view()}
                    </div>
                </section>
                <section class="flex flex-col gap-6">
                    <h2 class="text-paragraph-1">"Todos"</h2>
                    <div class="grid gap-6 lg:grid-flow-row-dense lg:grid-cols-2">
                        {latest
                            .into_iter()
                            .enumerate()
                            .map(|(index, article)| {
                                if index == 1 && article.number_of_week.is_some() {
                                    view! {
                                        <ArticleCard
                                            article
                                            // This should be change maybe in the future
                                            cover="/assets/new/images/esta-semana-light.png"
                                            class="lg:row-span-2"
                                        />
                                    }
                                        .into_any()
                                } else {
                                    view! { <ArticleCard article /> }.into_any()
                                }
                            })
                            .collect_view()}
                    </div>
                </section>
            </div>
        </NewLayout>
    }
}
