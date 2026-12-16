use leptos::prelude::*;

use crate::components::{hero::Hero, new_layout::NewLayout};

#[component]
pub fn NewHomepage() -> impl IntoView {
    view! {
        <NewLayout
            canonical="https://blog.rustlang-es.org"
            image="https://rustlang-es.org/rustlanges_preview.webp"
        >
            <Hero />
        </NewLayout>
    }
}
