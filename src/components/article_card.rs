use leptos::prelude::*;
use rustlanges_components::{
    card::Card,
    chip::{Chip, Variant as ChipVariant},
    tag::Tag,
};

use crate::models::article::Article;

#[component]
pub fn ArticleCard(
    article: Article,
    #[prop(optional)] featured: bool,
    #[prop(optional)] cover: Option<&'static str>,
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    let href = format!("/articles/{}.html", article.slug);
    let date = article.date_string.unwrap_or_default();
    let tags = article.tags.unwrap_or_default();

    let title = match article.number_of_week {
        Some(number) => article.title.replace(&format!(" #{number}"), ""),
        // TODO: change in the future idk Rust Analyzer for some reason says
        // that it should be none instead of just None
        Option::None => article.title,
    };

    view! {
        <Card clickable=true class=format!("relative flex flex-col overflow-clip p-0 {class}")>
            {cover
                .map(|src| {
                    view! {
                        <img
                            src=src
                            alt="Portada de Esta semana en RustLang ES"
                            width="510"
                            height="230"
                            class="h-auto w-full border-b border-black"
                        />
                    }
                })}

            <div class="flex flex-1 flex-col gap-4 p-4">
                {featured
                    .then(|| view! { <Chip label="Destacado" variant=ChipVariant::Featured /> })}
                <div class="flex items-start justify-between gap-4">
                    <div class="flex flex-col gap-1">
                        <h3 class="text-h4">
                            <a href=href class="after:absolute after:inset-0">
                                {title}
                            </a>
                        </h3>
                        <time datetime=article.date.to_string() class="text-caption">
                            {date.trim().to_string()}
                        </time>
                    </div>
                    {article
                        .number_of_week
                        .map(|number| {
                            view! {
                                <Chip
                                    label=number.to_string()
                                    variant=ChipVariant::Numeric
                                    class="shrink-0"
                                />
                            }
                        })}
                </div>
                <p class="line-clamp-3 text-paragraph-1">{article.description}</p>
                <ul class="relative z-10 mt-auto flex flex-wrap gap-2">
                    {tags
                        .into_iter()
                        .map(|tag| {
                            let href = format!(
                                "/tags/{}.html",
                                tag.to_lowercase().replace(' ', "-"),
                            );
                            view! {
                                <li>
                                    <a href=href>
                                        <Tag label=tag />
                                    </a>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </div>
        </Card>
    }
}
