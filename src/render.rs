use leptos::prelude::*;

use crate::meta::ShellCtx;

/// Renders a view to a complete HTML document.
pub fn render<V: IntoView + 'static>(
    view: impl FnOnce() -> V,
    additional_context: impl FnOnce(),
) -> String {
    Owner::new().with(|| {
        let shell_ctx = ShellCtx::new();
        provide_context(shell_ctx);
        additional_context();

        let body = view().to_html();
        shell_ctx.render(&body)
    })
}
