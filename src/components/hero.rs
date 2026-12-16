use leptos::prelude::*;

#[component]
#[must_use]
pub fn Hero() -> impl IntoView {
    view! {
        <section class="bg-primary-500 dark:bg-primary-600">
            <div class="mx-auto flex max-w-[1040px] flex-col items-center gap-8 px-4 py-20 text-center lg:flex-row lg:justify-between lg:py-36 lg:text-left">
                <div class="flex  flex max-w-[300px] flex-col gap-4 lg:max-w-[480px] lg:gap-6">
                    <h1 class="font-akira text-[22px] leading-none text-light uppercase lg:text-[36px] dark:text-primary-200">
                        "Blog"
                    </h1>
                    <p class="text-[16px] leading-[160%] font-semibold text-neutral-950 lg:text-[26px] lg:leading-[150%] dark:text-primary-100">
                        "Revisa qué está pasando en la comunidad de Rust Lang en Español"
                    </p>
                    <p class="text-paragraph-2 text-neutral-950 lg:max-w-[340px] dark:text-light">
                        "Entérate de las últimas noticias, tutoriales, guías y todo lo que se nos ocurra sobre Rust."
                    </p>
                </div>
                <picture class="shrink-0">
                    <source media="(min-width: 64rem)" srcset="/assets/new/images/hero-blog.png" />
                    <img
                        src="/assets/new/images/hero-blog-mobile.png"
                        alt="Ferris en globos de diálogo con los textos /* es */ y {Blog};"
                        width="176"
                        height="132"
                        class="h-auto w-[176px] lg:w-[404px]"
                    />
                </picture>
            </div>
        </section>
    }
}
