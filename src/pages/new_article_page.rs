use leptos::prelude::*;
use leptos_mdx::mdx::{Components, Mdx, MdxComponentProps};
use rustlanges_components::{
    button::{button_class, Variant},
    card::Card,
    chip::{Chip, Variant as ChipVariant},
    icons::{ArrowLeft, ArrowRight, Link, Linkedin, Telegram, Twitter},
    tag::Tag,
};

use crate::{
    components::{
        article_hero::ArticleHero,
        author_card::AuthorCard,
        author_socials::AuthorSocials,
        icons::comments::CommentIcon,
        mdx::{
            center::{Center, CenterProps},
            code_highlighter::CODE_HIGHLIGHTER,
            youtube::{Youtube, YoutubeProps},
        },
        new_layout::NewLayout,
    },
    data::{reading_time::reading_time, table_of_contents::table_of_contents},
    models::article::Article,
};

const ARTICLE_SCRIPT: &str = include_str!("../scripts/article.js");

fn mdx_components(article: &Article) -> Components {
    let mut components = Components::new();
    components.set_hard_breaks(article.number_of_week.is_none());
    components.set_highlighter(&CODE_HIGHLIGHTER);
    components.add_props(
        "youtube".to_string(),
        Youtube,
        |props: MdxComponentProps| {
            let video = props.attributes.get("video").cloned().flatten();
            YoutubeProps {
                video: video.unwrap_or_default(),
            }
        },
    );
    components.add_props("center".to_string(), Center, |props: MdxComponentProps| {
        CenterProps {
            children: props.children,
        }
    });
    components
}

#[component]
pub fn NewArticlePage(
    article: Article,
    previous: Option<Article>,
    next: Option<Article>,
) -> impl IntoView {
    let url = format!(
        "https://blog.rustlang-es.org/articles/{}.html",
        article.slug
    );
    let image = format!("https://blog.rustlang-es.org/articles/{}.png", article.slug);
    let minutes = reading_time(&article.content);
    let date = article.date_string.clone().unwrap_or_default();
    let tags = article.tags.clone().unwrap_or_default();
    let social = article.social.clone().unwrap_or_default();

    let heading = match article.number_of_week {
        Some(number) => article.title.replace(&format!(" #{number}"), ""),
        Option::None => article.title.clone(),
    };

    let author = article
        .author
        .clone()
        .filter(|author| !author.is_empty())
        .or(article.github_user.clone());

    let toc = if article.devto {
        None
    } else {
        table_of_contents(&article.content)
    };

    let description = format!(
        "{} - By @{}",
        article.description,
        author.clone().unwrap_or_default()
    );

    let content = if article.devto {
        view! { <div inner_html=article.content.clone()></div> }.into_any()
    } else {
        view! { <Mdx source=article.content.clone() components=mdx_components(&article) /> }
            .into_any()
    };

    view! {
        <NewLayout title=article.title.clone() description=description canonical=url.clone() image>
            <ArticleHero />
            <div class="mx-auto max-w-[1040px] px-4 py-8 lg:py-12">
                <a
                    href="/"
                    class="inline-flex items-center gap-1 text-caption transition hover:text-primary-600 dark:hover:text-primary-300"
                >
                    <ArrowLeft size=16 />
                    "Volver al blog"
                </a>

                <header class="mt-4 flex flex-col gap-4">
                    <div class="flex items-start justify-between gap-4">
                        <h1 class="text-h3">{heading}</h1>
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
                    <p class="text-caption text-neutral-600 dark:text-neutral-300">
                        <time datetime=article.date.to_string()>{date.trim().to_string()}</time>
                        {format!(" - {minutes} min de lectura")}
                    </p>
                    {author
                        .clone()
                        .map(|author| {
                            let github_user = article.github_user.clone();
                            view! {
                                <div class="flex flex-wrap items-center gap-4">
                                    <div class="flex items-center gap-3">
                                        {github_user
                                            .clone()
                                            .map(|user| {
                                                view! {
                                                    <img
                                                        src=format!("https://avatars.githubusercontent.com/{user}")
                                                        alt=user
                                                        width="40"
                                                        height="40"
                                                        class="size-10 rounded-full border border-black"
                                                    />
                                                }
                                            })} <div class="flex flex-col">
                                            <span class="text-paragraph-2 font-semibold">{author}</span>
                                            {github_user
                                                .map(|user| {
                                                    view! {
                                                        <span class="text-caption text-neutral-600 dark:text-neutral-300">
                                                            {format!("@{user}")}
                                                        </span>
                                                    }
                                                })}
                                        </div>
                                    </div>
                                    <AuthorSocials social=social.clone() />
                                </div>
                            }
                        })}
                    <ul class="flex flex-wrap gap-2">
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
                                            <Tag label=tag selected=true />
                                        </a>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                </header>

                <div class="mt-8 grid gap-10 lg:grid-cols-[minmax(0,1fr)_16rem]">
                    <article class="flex min-w-0 flex-col gap-10">
                        <div class="article-content text-paragraph-1">{content}</div>

                        <div class="flex flex-wrap items-center justify-between gap-4 border-t-2 border-dashed border-neutral-400 pt-6">
                            <p class="text-subtitle-2 font-semibold">
                                "¿Te gustó? ¡Compártelo con la comunidad!"
                            </p>
                            <div class="flex items-center gap-2">
                                <button
                                    type="button"
                                    data-copy-link=""
                                    class=button_class(Variant::Icon, None)
                                >
                                    <Link />
                                </button>
                            </div>
                        </div>

                        {author
                            .map(|name| {
                                view! {
                                    <AuthorCard
                                        name
                                        github_user=article.github_user.clone()
                                        social=social.clone()
                                    />
                                }
                            })}

                        <nav class="grid gap-4 sm:grid-cols-2">
                            {previous
                                .map(|previous| {
                                    let href = format!("/articles/{}.html", previous.slug);
                                    view! {
                                        <a href=href class="sm:col-start-1">
                                            <Card clickable=true class="flex h-full flex-col gap-1">
                                                <span class="flex items-center gap-1 text-caption">
                                                    <ArrowLeft size=16 />
                                                    "Anterior"
                                                </span>
                                                <span class="text-h6">{previous.title}</span>
                                            </Card>
                                        </a>
                                    }
                                })}
                            {next
                                .map(|next| {
                                    let href = format!("/articles/{}.html", next.slug);
                                    view! {
                                        <a href=href class="sm:col-start-2">
                                            <Card
                                                clickable=true
                                                class="flex h-full flex-col items-end gap-1 text-right"
                                            >
                                                <span class="flex items-center gap-1 text-caption">
                                                    "Siguiente" <ArrowRight size=16 />
                                                </span>
                                                <span class="text-h6">{next.title}</span>
                                            </Card>
                                        </a>
                                    }
                                })}
                        </nav>

                        <section id="comments" class="flex scroll-mt-4 flex-col gap-6">
                            <h2 class="text-h2">"Comentarios"</h2>
                            <Card>
                                <div data-giscus="" class="giscus"></div>
                            </Card>
                        </section>
                    </article>

                    <aside class="hidden lg:block">
                        <div class="sticky top-6 flex max-h-[calc(100vh-3rem)] flex-col gap-8 overflow-y-auto pr-1 pb-1">
                            {toc
                                .map(|toc| {
                                    view! {
                                        <div class="flex flex-col gap-3">
                                            <p class="text-subtitle-2">"En este artículo"</p>
                                            <nav inner_html=toc></nav>
                                        </div>
                                    }
                                })} <div class="flex flex-col gap-3">
                                <p class="text-subtitle-2">"Compartir"</p>
                                <div class="flex items-center gap-2">
                                    <a
                                        href=format!("https://twitter.com/intent/tweet?url={url}")
                                        target="_blank"
                                        rel="noopener"
                                        class=button_class(Variant::Icon, None)
                                    >
                                        <Twitter />
                                    </a>
                                    <a
                                        href=format!(
                                            "https://www.linkedin.com/sharing/share-offsite/?url={url}",
                                        )
                                        target="_blank"
                                        rel="noopener"
                                        class=button_class(Variant::Icon, None)
                                    >
                                        <Linkedin />
                                    </a>
                                    <a
                                        href=format!("https://t.me/share/url?url={url}")
                                        target="_blank"
                                        rel="noopener"
                                        class=button_class(Variant::Icon, None)
                                    >
                                        <Telegram />
                                    </a>
                                    <button
                                        type="button"
                                        data-copy-link=""
                                        class=button_class(Variant::Icon, None)
                                    >
                                        <Link />
                                    </button>
                                </div>
                            </div>
                            <a
                                href="#comments"
                                class=button_class(Variant::Secondary, Some("w-full".into()))
                            >
                                <CommentIcon size=24 class="fill-current" />
                                "Comentarios"
                            </a>
                        </div>
                    </aside>
                </div>
            </div>
            <script inner_html=ARTICLE_SCRIPT></script>
        </NewLayout>
    }
}
