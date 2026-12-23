use std::collections::HashSet;
use std::ops::Range;

/// How much of the text stands around a match.
const AROUND: usize = 60;

/// Too common to say what a question is about.
const COMMON: &[&str] = &[
    "about", "all", "and", "any", "are", "can", "did", "does", "file", "files", "find", "for",
    "from", "had", "has", "have", "how", "into", "its", "list", "many", "me", "much", "my", "not",
    "of", "on", "our", "show", "tell", "that", "the", "their", "them", "there", "these", "they",
    "this", "was", "were", "what", "when", "where", "which", "who", "why", "will", "with", "would",
    "you", "your",
];

/// The part of a text around a match.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Snippet {
    pub before: String,
    pub matched: String,
    pub after: String,
}

/// The lowercase words of a text, each once.
pub fn words(text: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    text.split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .filter(|word| seen.insert(word.clone()))
        .collect()
}

/// The words of a question that say what it is about.
pub fn telling_words(question: &str) -> Vec<String> {
    let mut words = words(question);
    words.retain(|word| word.chars().count() > 1 && !COMMON.contains(&word.as_str()));
    words
}

/// Where `part`, in lowercase, first stands in `text`, in any case.
pub fn find(text: &str, part: &str) -> Option<Range<usize>> {
    let first = part.chars().next()?;
    text.char_indices()
        .filter(|(_, character)| character.to_lowercase().next() == Some(first))
        .find_map(|(start, _)| Some(start..start + length_of(&text[start..], part)?))
}

/// The bytes at the start of `text` that are `part` in any case.
fn length_of(text: &str, part: &str) -> Option<usize> {
    let mut wanted = part.chars();
    for (at, character) in text.char_indices() {
        for lower in character.to_lowercase() {
            match wanted.next() {
                Some(expected) if expected == lower => {}
                Some(_) => return None,
                None => return Some(at),
            }
        }
        if wanted.as_str().is_empty() {
            return Some(at + character.len_utf8());
        }
    }
    None
}

/// What stands around `range`, on one line.
pub fn snippet(text: &str, range: Range<usize>) -> Snippet {
    let before = &text[..range.start];
    let start = before
        .char_indices()
        .rev()
        .nth(AROUND - 1)
        .map_or(0, |(at, _)| at);
    let after = &text[range.end..];
    let end = after
        .char_indices()
        .nth(AROUND)
        .map_or(after.len(), |(at, _)| at);
    let mut before_text = one_line(&before[start..]);
    if start > 0 {
        before_text.insert(0, '\u{2026}');
    }
    let mut after_text = one_line(&after[..end]);
    if end < after.len() {
        after_text.push('\u{2026}');
    }
    Snippet {
        before: before_text,
        matched: one_line(&text[range]),
        after: after_text,
    }
}

/// Every run of white space becomes one space.
fn one_line(text: &str) -> String {
    let mut line = String::with_capacity(text.len());
    for character in text.chars() {
        if !character.is_whitespace() {
            line.push(character);
        } else if !line.ends_with(' ') {
            line.push(' ');
        }
    }
    line
}

/// Splits a text into parts of about `size` bytes, at line ends where there are any.
pub fn chunks(text: &str, size: usize) -> Vec<&str> {
    let mut chunks = Vec::new();
    let mut rest = text;
    while rest.len() > size {
        let limit = (0..=size)
            .rev()
            .find(|at| rest.is_char_boundary(*at))
            .unwrap_or_default();
        let end = rest[..limit]
            .rfind(char::is_whitespace)
            .filter(|at| *at > limit / 2)
            .unwrap_or(limit);
        if end == 0 {
            break;
        }
        chunks.push(rest[..end].trim());
        rest = &rest[end..];
    }
    chunks.push(rest.trim());
    chunks.retain(|chunk| !chunk.is_empty());
    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_text_in_any_case_and_cuts_between_characters() {
        let text = "Gr\u{fc}\u{df}e  aus \u{130}stanbul,\nder UPS Battery geht es gut";
        let found = find(text, "ups battery").expect("found");
        assert_eq!(&text[found.clone()], "UPS Battery");
        let snippet = snippet(text, found);
        assert_eq!(snippet.before, "Gr\u{fc}\u{df}e aus \u{130}stanbul, der ");
        assert_eq!(snippet.matched, "UPS Battery");
        assert_eq!(snippet.after, " geht es gut");
        assert_eq!(find(text, "gr\u{fc}\u{df}e"), Some(0..7));
        assert_eq!(find(text, "utx"), None);
        assert_eq!(find("aab", "ab"), Some(1..3));
        assert_eq!(find("", "a"), None);
    }

    #[test]
    fn long_texts_are_cut_around_the_match() {
        let text = format!("{} here {}", "\u{fc}".repeat(100), "b".repeat(100));
        let found = find(&text, "here").expect("found");
        let snippet = snippet(&text, found);
        assert!(snippet.before.starts_with('\u{2026}') && snippet.after.ends_with('\u{2026}'));
        assert_eq!(snippet.before.chars().count(), AROUND + 1);
    }

    #[test]
    fn takes_the_telling_words_of_a_question() {
        assert_eq!(
            telling_words("Which files mention the UPS, and when is the ups due?"),
            ["mention", "ups", "is", "due"]
        );
    }

    #[test]
    fn splits_long_texts_between_words() {
        assert_eq!(chunks("one two three", 8), ["one two", "three"]);
        assert_eq!(
            chunks("\u{fc}\u{fc}\u{fc}", 3),
            ["\u{fc}", "\u{fc}", "\u{fc}"]
        );
        assert!(chunks(" ", 8).is_empty());
    }
}
