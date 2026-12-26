use femark::process_markdown_to_html;

pub fn table_of_contents(content: &str) -> Option<String> {
    let Ok(output) = process_markdown_to_html(content) else {
        return None;
    };
    output.toc
}
