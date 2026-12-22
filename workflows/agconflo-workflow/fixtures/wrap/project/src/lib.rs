//! Breaking text into lines.

/// Break `text` into lines of at most `width` characters, at its spaces.
///
/// Words are kept whole: a word longer than `width` gets a line of its own, which is then
/// longer than `width`. Runs of spaces count as one, and an empty text gives no line.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.len() + word.len() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::wrap;

    #[test]
    fn short_text_stays_on_one_line() {
        assert_eq!(wrap("one two", 20), vec!["one two"]);
    }

    #[test]
    fn long_text_is_broken_at_spaces() {
        assert_eq!(
            wrap("the quick brown fox jumps", 12),
            vec!["the quick", "brown fox", "jumps"]
        );
    }

    #[test]
    fn empty_text_gives_no_line() {
        assert!(wrap("", 10).is_empty());
    }

    #[test]
    fn a_word_longer_than_the_width_keeps_its_own_line() {
        assert_eq!(wrap("a extraordinarily b", 5), vec!["a", "extraordinarily", "b"]);
    }
}
