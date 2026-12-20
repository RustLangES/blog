pub fn reading_time(content: &str) -> usize {
    let words = content.split_whitespace().count();
    words / 200
}
