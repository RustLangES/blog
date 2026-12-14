use std::collections::HashMap;

use leptos::prelude::*;

#[must_use]
#[component]
pub fn Html(
    #[prop(into)] mut attrs: Attrs,
    #[prop(optional, into, default = "")] class: &'static str,
) -> impl IntoView {
    let ctx = expect_context::<ShellCtx>();
    let mut class = Attrs::from(vec![("class", class)]);
    ctx.body_attrs
        .update_value(|body_attrs| body_attrs.append(&mut class));
    ctx.html_attrs
        .update_value(|html_attrs| html_attrs.append(&mut attrs));
}

#[must_use]
#[component]
pub fn Head(children: Children) -> impl IntoView {
    let ctx = expect_context::<ShellCtx>();
    let html = children().to_html();
    ctx.head.update_value(|head| head.push_str(&html));
}

#[must_use]
#[component(transparent)]
pub fn Dedup(#[prop(into)] key: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<ShellCtx>();
    ctx.deduped_head.update_value(|deduped_head| {
        deduped_head
            .entry(key)
            .or_insert_with(|| children().to_html());
    });
}

// TODO: report this issue
// <meta property="..." content="" />
//
// meta doesn't have `property`, it has to be added by hand :skull:
#[component]
pub fn OgMeta(property: &'static str, #[prop(into)] content: String) -> impl IntoView {
    leptos::html::meta()
        .attr("property", property)
        .content(content)
}

// <meta name="theme-color" media="..." content="..." />`, `media` has the same issue as `property`
// TODO: report this issue
#[component]
pub fn ThemeColor(media: &'static str, content: &'static str) -> impl IntoView {
    leptos::html::meta()
        .name("theme-color")
        .attr("media", media)
        .content(content)
}

// ShellCtx holds everything that goes outside of the <body> of the page, the attributes of
// <html> and <body> and the content of <head>.
// it's filled by the components <Html />, <Head /> and <Dedup />.
#[derive(Clone, Copy)]
pub struct ShellCtx {
    html_attrs: StoredValue<Attrs>,
    body_attrs: StoredValue<Attrs>,
    head: StoredValue<String>,
    deduped_head: StoredValue<HashMap<String, String>>,
}

impl ShellCtx {
    #[must_use]
    pub fn new() -> Self {
        Self {
            html_attrs: StoredValue::new(Attrs::new()),
            body_attrs: StoredValue::new(Attrs::new()),
            head: StoredValue::new(String::new()),
            deduped_head: StoredValue::new(HashMap::new()),
        }
    }

    #[must_use]
    pub fn render(self, inner_body: &str) -> String {
        let html_attrs = self.html_attrs.with_value(Attrs::render);
        let body_attrs = self.body_attrs.with_value(Attrs::render);
        let head = self.head.get_value();
        let deduped_head = self
            .deduped_head
            .with_value(|deduped_head| deduped_head.values().cloned().collect::<String>());

        format!(
            "<!DOCTYPE html><html {html_attrs}><head>{head}{deduped_head}</head><body {body_attrs}>{}</body></html>",
            inner_body.trim(),
        )
    }
}

impl Default for ShellCtx {
    fn default() -> Self {
        Self::new()
    }
}

/// Attrs is a list of attributes.
#[derive(Default)]
pub struct Attrs {
    pub attrs: Vec<(String, String)>,
}

impl Attrs {
    #[must_use]
    pub fn new() -> Self {
        Self { attrs: vec![] }
    }

    #[must_use]
    pub fn render(&self) -> String {
        self.attrs
            .iter()
            .map(|(k, v)| format!("{k}=\"{v}\""))
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn append(&mut self, other: &mut Self) {
        self.attrs.append(&mut other.attrs);
    }
}

impl From<Vec<(&str, &str)>> for Attrs {
    fn from(attrs: Vec<(&str, &str)>) -> Self {
        Self {
            attrs: attrs
                .iter()
                .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
                .collect(),
        }
    }
}

impl From<Vec<(String, String)>> for Attrs {
    fn from(attrs: Vec<(String, String)>) -> Self {
        Self { attrs }
    }
}
