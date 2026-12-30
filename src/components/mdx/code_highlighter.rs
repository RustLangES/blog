use std::sync::LazyLock;

use leptos_mdx::{
    highlight::highlighter,
    shiki::{HighlighterEngine, LanguageInput, RawGrammar, Result},
};

const THEME: &str = include_str!("../../../highlight/theme.json");
// https://github.com/koka-lang/koka/blob/dev/support/vscode/koka.language-koka/syntaxes/koka.json
const KOKA: &str = include_str!("../../../highlight/koka.tmLanguage.json");

// custom
const VERUS: &str = include_str!("../../../highlight/verus.tmLanguage.json");
const SCALAR_TYPES: &str = include_str!("../../../highlight/scalar-types.tmLanguage.json");

pub static CODE_HIGHLIGHTER: LazyLock<HighlighterEngine> =
    LazyLock::new(|| build_engine().expect("invalid grammar or theme in ./highlight"));

fn build_engine() -> Result<HighlighterEngine> {
    let verus = RawGrammar::from_json("verus", VERUS)?;
    let scalar_types = RawGrammar::from_json("scalar-types", SCALAR_TYPES)?;

    highlighter()
        .json_language("koka", KOKA)?
        .language_definition(LanguageInput::new("verus", verus).inject_to("source.rust"))
        .language_definition(
            LanguageInput::new("scalar-types", scalar_types).inject_to("source.rust"),
        )
        .json_theme("rustlanges", THEME)?
        .build_engine()
}
