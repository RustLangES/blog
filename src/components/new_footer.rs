use leptos::prelude::*;
use rustlanges_components::{
    button::{button_class, Variant},
    icons::{Discord, Github, Linkedin, Telegram},
};

#[component]
pub fn NewFooter() -> impl IntoView {
    view! {
        <footer class="flex w-full flex-col items-center gap-4 bg-primary-500 px-4 py-6 dark:bg-primary-600">
            <p class="text-paragraph-2 font-semibold">"Comunidad - Rust Lang en Español"</p>

            <div class="flex flex-wrap items-center justify-center gap-4">

                <a
                    href="https://discord.rustlang-es.org/"
                    target="_blank"
                    rel="noopener"
                    class=button_class(Variant::Icon, None)
                >
                    <Discord />
                </a>

                <a
                    href="https://github.com/RustLangES"
                    target="_blank"
                    rel="noopener"
                    class=button_class(Variant::Icon, None)
                >
                    <Github />
                </a>

                <a
                    href="https://www.linkedin.com/company/rustlanges"
                    target="_blank"
                    rel="noopener"
                    class=button_class(Variant::Icon, None)
                >
                    <Linkedin />
                </a>

                <a
                    href="https://t.me/rust_es"
                    target="_blank"
                    rel="noopener"
                    class=button_class(Variant::Icon, None)
                >
                    <Telegram />
                </a>
            </div>
        </footer>
    }
}
