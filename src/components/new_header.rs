use leptos::prelude::*;
use rustlanges_components::{
    button::{button_class, Button, Variant},
    icons::{Close, Menu},
};

use crate::components::{logo::Logo, theme_button::ThemeButton};

#[component]
pub fn NewHeader() -> impl IntoView {
    view! {
        <header data-header="" class="group relative z-40 w-full">
            <div
                data-menu-close=""
                class="fixed inset-0 hidden bg-black/50 group-data-[menu-open]:block lg:hidden!"
            ></div>
            <div class="relative z-10 flex items-center justify-between gap-2 bg-light px-4 py-2 lg:px-6 dark:bg-dark">
                <div class="flex items-center gap-2">
                    <Button
                        variant=Variant::Text
                        class="w-auto px-0 lg:hidden"
                        on_click=|_| {}
                        icon=view! {
                            <Menu size=20 class="group-data-[menu-open]:hidden" />
                            <Close size=20 class="hidden group-data-[menu-open]:block" />
                        }
                            .into_any()
                        {..}
                        type="button"
                        aria-label="Menú de navegación"
                        aria-expanded="false"
                        data-menu-toggle=""
                    />
                    <Logo />
                </div>

                <div class="flex items-center gap-6">
                    <nav class="hidden items-center gap-8 lg:flex">
                        <a
                            href="https://rustlang-es.org"
                            class="font-semibold transition hover:text-primaary-600 dark:hover:text-primary-300"
                        >
                            "Inicio"
                        </a>
                        <a
                            href="https://rustlang-es.org/aprende"
                            class="font-semibold transition hover:text-primary-600 dark:hover:text-primary-300"
                        >
                            "Aprende Rust"
                        </a>
                        <a
                            href="https://rustlang-es.org/comunidad"
                            class="font-semibold transition hover:text-primary-600 dark:hover:text-primary-300"
                        >
                            "Comunidad"
                        </a>
                        <a
                            href="https://rustlang-es.org/eventos"
                            class="font-semibold transition hover:text-primary-600 dark:hover:text-primary-300"
                        >
                            "Eventos"
                        </a>
                        <a href="/" class="font-semibold text-primary-600 dark:text-primary-500">
                            "Blog"
                        </a>
                    </nav>
                    <div class="flex items-center gap-4">
                        <a
                            href="https://book.rustlang-es.org/"
                            target="_blank"
                            rel="noopener"
                            class=button_class(Variant::Secondary, Some("hidden lg:flex".into()))
                        >
                            "El Libro"
                        </a>
                        <a
                            href="https://discord.rustlang-es.org/"
                            target="_blank"
                            rel="noopener"
                            class=button_class(Variant::Primary, None)
                        >
                            "¡Únete!"
                        </a>
                        <ThemeButton class="hidden lg:flex" />
                    </div>
                </div>
            </div>

            <div class="absolute top-full left-0 z-10 hidden w-full flex-col gap-8 bg-light p-4 group-data-[menu-open]:flex lg:hidden! dark:bg-dark">
                <nav class="flex flex-col gap-8">
                    <a
                        href="https://rustlang-es.org"
                        class="font-semibold transition hover:text-primarry-600 dark:hover:text-primary-300"
                    >
                        "Inicio"
                    </a>
                    <a
                        href="https://rustlang-es.org/aprende"
                        class="font-semibold transition hover:text-primary-600 dark:hover:text-primary-300"
                    >
                        "Aprende Rust"
                    </a>
                    <a
                        href="https://rustlang-es.org/comunidad"
                        class="font-semibold transition hover:text-primary-600 dark:hover:text-primary-300"
                    >
                        "Comunidad"
                    </a>
                    <a
                        href="https://rustlang-es.org/eventos"
                        class="font-semibold transition hover:text-primary-600 dark:hover:text-primary-300"
                    >
                        "Eventos"
                    </a>
                    <a href="/" class="font-semibold text-primary-600 dark:text-primary-500">
                        "Blog"
                    </a>
                </nav>
                <ThemeButton />
                <div class="grid w-full grid-cols-2 gap-2">
                    <a
                        href="https://book.rustlang-es.org/"
                        target="_blank"
                        rel="noopener"
                        class=button_class(Variant::Secondary, Some("w-full".into()))
                    >
                        "El Libro"
                    </a>

                    <a
                        href="https://discord.rustlang-es.org/"
                        target="_blank"
                        rel="noopener"
                        class=button_class(Variant::Primary, Some("w-full".into()))
                    >
                        "¡Únete!"
                    </a>
                </div>
                <hr />
                <p class="text-center opacity-50">"Comunidad - Rust Lang en Español"</p>
            </div>
        </header>
    }
}
