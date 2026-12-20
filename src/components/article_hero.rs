use leptos::prelude::*;

#[component]
pub fn ArticleHero() -> impl IntoView {
    view! {
        <section class="bg-primary-500 dark:bg-primary-600">
            <div class="mx-auto flex max-w-[1040px] justify-center px-4 py-6 lg:py-8">
                <picture>
                    <source media="(min-width: 64rem)" srcset="/assets/new/images/hero-blog.png" />
                    <img
                        src="/assets/new/images/hero-blog-mobile.png"
                        alt="Ferris en globos de diálogo con los textos /* es */ y {Blog};"
                        width="176"
                        height="132"
                        class="h-auto w-[176px] lg:w-[300px]"
                    />
                </picture>
            </div>
        </section>
    }
}
