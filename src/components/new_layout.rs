use chrono::Datelike;
use leptos::prelude::*;

use crate::{
    components::{new_footer::NewFooter, new_header::NewHeader},
    meta::{Head, Html, OgMeta, ThemeColor},
};

const THEME_SCRIPT: &str = include_str!("../scripts/theme.js");
const HEADER_SCRIPT: &str = include_str!("../scripts/header.js");
const CLARITY_SCRIPT: &str = include_str!("../scripts/clarity.js");

// idk
fn site_name() -> String {
    format!("Blog de Rust Lang en Español {}", chrono::Utc::now().year())
}

#[component]
pub fn NewLayout(
    #[prop(into, default = site_name())] title: String,
    #[prop(into, default = "Somos una comunidad de Rust hispana, buscamos la promoción del lenguaje de programación Rust.".to_string())]
    description: String,
    #[prop(into)] canonical: String,
    #[prop(into)] image: String,
    children: Children,
) -> impl IntoView {
    view! {
        <Html
            attrs=vec![("lang", "es")]
            class="flex min-h-screen flex-col bg-light font-inter text-neutral-950 dark:bg-dark dark:text-light"
        />
        <Head>
            <meta charset="utf-8" />
            <meta name="viewport" content="width=device-width, initial-scale=1" />
            <title>{title.clone()}</title>
            <script inner_html=THEME_SCRIPT></script>

            <ThemeColor media="(prefers-color-scheme: light)" content="#fafafa" />
            <ThemeColor media="(prefers-color-scheme: dark)" content="#2e2e2e" />
            <meta name="description" content=description.clone() />
            <OgMeta property="og:title" content=title />
            <OgMeta property="og:description" content=description />
            <OgMeta property="og:site_name" content=site_name() />
            <OgMeta property="og:url" content="https://rustlang-es.org" />
            <OgMeta property="og:image" content=image.clone() />
            <OgMeta property="twitter:image" content=image />

            <meta name="twitter:card" content="summary_large_image" />
            <meta name="twitter:site" content="@rust_lang_es" />
            <link rel="canonical" href=canonical />
            <link rel="icon" href="https://rustlang-es.org/favicon.ico" />
            <link rel="preconnect" href="https://fonts.googleapis.com" />
            <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin="" />
            <link
                rel="stylesheet"
                href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&display=swap"
            />
            {if cfg!(debug_assertions) {
                view! { <link rel="stylesheet" href="/output.css" /> }
            } else {
                view! { <link rel="stylesheet" href="https://blog.rustlang-es.org/output.css" /> }
            }}
            <script type="text/javascript" inner_html=CLARITY_SCRIPT></script>
        </Head>

        <NewHeader />
        <main class="flex-1">{children()}</main>
        <NewFooter />
        <script inner_html=HEADER_SCRIPT></script>
    }
}
