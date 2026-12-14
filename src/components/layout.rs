use chrono::Datelike;
use leptos::prelude::*;

use crate::{
    components::Header,
    meta::{Head, Html, OgMeta, ThemeColor},
};

fn get_year() -> i32 {
    chrono::Utc::now().year()
}

// This is a common Layout component that will be used by all pages.
#[component]
#[must_use]
pub fn Layout(
    #[prop(into, default=format!("Blog de Rust Lang en Español {}", get_year()))] title: String,
    #[prop(into, default="rustlanges_preview.webp".to_string())] slug: String,
    #[prop(into, default = false)] is_home: bool,
    #[prop(into, default="Somos una comunidad de Rust hispana, buscamos la promoción del lenguaje de programación Rust.".to_string())]
    description: String,
    children: Children,
) -> impl IntoView {
    view! {
        <Html
            attrs=vec![("lang", "es")]
            class="bg-[#fed7aac9] dark:bg-[#131313]/90 bg-center bg-fixed dark:bg-kaku dark:bri dark:bg-cover dark:bg-blend-darken dark:backdrop-blur-xl overflow-x-hidden dark:text-[#e2cea9]"
        />
        <Head>
            <meta charset="utf-8" />
            <title>{title.clone()}</title>
            <meta name="viewport" content="width=device-width, initial-scale=1" />
            <ThemeColor media="(prefers-color-scheme: light)" content="#fed7aa" />
            <ThemeColor media="(prefers-color-scheme: dark)" content="#181811" />
            <OgMeta property="og:title" content=title.clone() />
            <meta name="description" content=description.clone() />
            <OgMeta property="og:description" content=description.clone() />
            <OgMeta
                property="og:site_name"
                content=format!("Blog de Rust Lang en Español {}", get_year())
            />
            <OgMeta property="og:url" content="https://rustlang-es.org" />

            {if is_home {
                view! {
                    <>
                        <link rel="canonical" href="https://blog.rustlang-es.org" />
                        <OgMeta
                            property="og:image"
                            content=format!("https://rustlang-es.org/{slug}")
                        />
                        <OgMeta
                            property="twitter:image"
                            content=format!("https://rustlang-es.org/{slug}")
                        />
                    </>
                }
                    .into_any()
            } else {
                view! {
                    <>
                        <link rel="canonical" href=format!("https://blog.rustlang-es.org/{slug}") />
                        <OgMeta
                            property="og:image"
                            content=format!("https://blog.rustlang-es.org/{slug}.png")
                        />
                        <OgMeta
                            property="twitter:image"
                            content=format!("https://blog.rustlang-es.org/{slug}.png")
                        />
                    </>
                }
                    .into_any()
            }}

            <meta name="twitter:card" content="summary_large_image" />
            <meta name="twitter:site" content="@rustlang" />
            <link rel="icon" href="https://rustlang-es.org/favicon.ico" />
            {if cfg!(debug_assertions) {
                view! { <link rel="stylesheet" href="/output.css" /> }.into_any()
            } else {
                view! { <link rel="stylesheet" href="https://blog.rustlang-es.org/output.css" /> }
                    .into_any()
            }}

            <style>
                {"
                body {
                margin: 0 auto;
                min-height: 100vh;
                }
                "}
            </style>
            <script type="module">
                {"
                const API = 'https://rust-lang-en-espanol-api.shuttleapp.rs';
                const previous_domain = document.referrer || 'Undefined';
                if (previous_domain != 'Undefined') { previous_domain = new URL(previous_domain).host; }
                const urlParams = new URLSearchParams(window.location.search);
                const fromParam = urlParams.get('from');
                if (fromParam != null) previous_domain = fromParam;
                await fetch(API + '/track/count?reference=' + previous_domain, { method: 'POST' });
                "}
            </script>
            <script type="text/javascript">
                (function(c,l,a,r,i,t,y){
                    if ("localhost0.0.0.0::0192.168.0.1192.168.1.1".includes(document.location.hostname)) return;
                    c[a]=c[a]||function(){(c[a].q=c[a].q||[]).push(arguments)};
                    t=l.createElement(r);t.async=1;t.src="https://www.clarity.ms/tag/"+i;
                    y=l.getElementsByTagName(r)[0];y.parentNode.insertBefore(t,y);
                })(window, document, "clarity", "script", "n5t1gk7y5v");
            </script>
        </Head>

        // Async is a component from the async_component module.
        // It will wrap an async function that returns an IntoView.
        <section class="w-full flex flex-col">
            <Header />

            // <Async view=navigation_bar />
            <main class="container mx-auto py-5">{children()}</main>
        </section>
    }
}
