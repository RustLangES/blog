use leptos::prelude::*;

#[component]
#[allow(clippy::needless_pass_by_value)]
#[must_use]
pub fn Youtube(video: String) -> impl IntoView {
    view! {
        <div class="mb-8 w-full max-w-[560px]">
            <iframe
                width="560"
                height="315"
                class="aspect-video h-auto w-full"
                src=format!("https://www.youtube.com/embed/{video}")
                title="YouTube video player"
                style="border: 0"
                allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share"
                allowfullscreen
            ></iframe>
        </div>
    }
}
