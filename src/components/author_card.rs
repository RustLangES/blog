use std::collections::HashMap;

use leptos::prelude::*;
use rustlanges_components::card::Card;

use crate::components::author_socials::AuthorSocials;

#[component]
pub fn AuthorCard(
    name: String,
    github_user: Option<String>,
    social: HashMap<String, String>,
) -> impl IntoView {
    view! {
        <Card class="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
            <div class="flex items-centerr gap-4">
                {github_user
                    .clone()
                    .map(|user| {
                        view! {
                            <img
                                src=format!("https://avatars.githubusercontent.com/{user}")
                                alt=""
                                width="72"
                                height="72"
                                class="size-18 shrink-0 rounded-full border border-black"
                            />
                        }
                    })}
                <div class="flex flex-col">
                    <span class="text-paragraph-2">"Escrito por"</span>
                    <span class="text-h4">{name}</span>
                    {github_user
                        .map(|user| {
                            view! {
                                <a
                                    href=format!("https://github.com/{user}")
                                    target="_blank"
                                    rel="noopener"
                                    class="text-paragraph-2 text-secondary-600 hover:underline dark:text-primary-400"
                                >
                                    {format!("@{user}")}
                                </a>
                            }
                        })}
                </div>
            </div>
            <AuthorSocials social />
        </Card>
    }
}
