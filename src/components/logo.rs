use leptos::prelude::*;

#[component]
pub fn Logo() -> impl IntoView {
    view! {
        <a href="https://rustlang-es.org" class="shrink-0">
            <img
                src="/assets/new/logos/logo_light_mode.svg"
                alt=""
                width="70"
                height="44"
                class="dark:hidden"
            />
            <img
                src="/assets/new/logos/logo_dark_mode.svg"
                alt=""
                width="70"
                height="44"
                class="hidden dark:block"
            />
        </a>
    }
}
