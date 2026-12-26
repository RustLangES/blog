use leptos::prelude::*;
use rustlanges_components::{
    button::{Button, Variant},
    icons::{Moon, SunLine},
};

#[component]
pub fn ThemeButton(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <Button
            variant=Variant::Icon
            class=class
            on_click=|_| {}
            icon=view! {
                <Moon class="dark:hidden" />
                <SunLine class="hidden dark:block" />
            }
                .into_any()
            {..}
            type="button"
            data-theme-toggle=""
        />
    }
}
