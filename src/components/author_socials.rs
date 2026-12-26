use std::collections::HashMap;

use leptos::prelude::*;
use rustlanges_components::{
    button::{button_class, Variant},
    icons::{Github, Link, Linkedin, Twitter},
};

#[component]
pub fn AuthorSocials(social: HashMap<String, String>) -> impl IntoView {
    let github = social.get("github").cloned();
    let twitter = social.get("twitter").cloned();
    let linkedin = social.get("linkedin").cloned();
    let website = social.get("website").cloned();

    view! {
        <div class="flex items-center gap-2">
            {github
                .map(|href| {
                    view! {
                        <a
                            href=href
                            target="_blank"
                            rel="noopener"
                            aria-label="GitHub del autor"
                            class=button_class(Variant::Icon, None)
                        >
                            <Github />
                        </a>
                    }
                })}
            {twitter
                .map(|href| {
                    view! {
                        <a
                            href=href
                            target="_blank"
                            rel="noopener"
                            aria-label="Twitter del autor"
                            class=button_class(Variant::Icon, None)
                        >
                            <Twitter />
                        </a>
                    }
                })}
            {linkedin
                .map(|href| {
                    view! {
                        <a
                            href=href
                            target="_blank"
                            rel="noopener"
                            aria-label="LinkedIn del autor"
                            class=button_class(Variant::Icon, None)
                        >
                            <Linkedin />
                        </a>
                    }
                })}
            {website
                .map(|href| {
                    view! {
                        <a
                            href=href
                            target="_blank"
                            rel="noopener"
                            aria-label="Sitio web del autor"
                            class=button_class(Variant::Icon, None)
                        >
                            <Link />
                        </a>
                    }
                })}
        </div>
    }
}
