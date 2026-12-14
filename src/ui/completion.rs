//! Prefix completion for the colour input.
//!
//! Only the first token is completed: after `#` or inside `rgb(…)` the word is
//! an argument, and offering a colour name there would replace what was typed.

use eframe::egui;
use palette::named;

/// Longest list the popup shows before the user narrows the prefix.
const MAX_SUGGESTIONS: usize = 8;

/// Function forms `parse` accepts, with an argument example shown in the popup.
const FUNCTIONS: [(&str, &str); 8] = [
    ("rgb(", "rgb(255, 0, 0)"),
    ("hsl(", "hsl(0, 100%, 50%)"),
    ("hsv(", "hsv(0, 100%, 100%)"),
    ("oklch(", "oklch(0.7, 0.1, 0)"),
    ("oklab(", "oklab(0.7, 0.1, 0)"),
    ("okhsl(", "okhsl(264.05 1 0.37)"),
    ("cmyk(", "cmyk(0, 100%, 100%, 0)"),
    ("color(display-p3 ", "color(display-p3 1 0 0)"),
];

/// Suggestions for the word under the cursor, or none outside the first token.
pub fn suggestions(query: &egui::CompletionQuery<'_>) -> Vec<egui::Suggestion> {
    if query.is_at_start() {
        candidates(query.word)
    } else {
        Vec::new()
    }
}

fn candidates(word: &str) -> Vec<egui::Suggestion> {
    let prefix = word.to_ascii_lowercase();
    if prefix.is_empty() {
        return Vec::new();
    }

    let mut suggestions: Vec<egui::Suggestion> = FUNCTIONS
        .into_iter()
        .filter(|(insert, _)| insert.starts_with(prefix.as_str()) && *insert != prefix.as_str())
        .map(|(insert, example)| {
            egui::Suggestion::new(insert)
                .content(insert.trim_end_matches(['(', ' ']))
                .description(example)
        })
        .collect();

    let mut names: Vec<&str> = named::names()
        .filter(|name| name.starts_with(prefix.as_str()) && *name != prefix.as_str())
        .collect();
    names.sort_unstable();
    suggestions.extend(names.into_iter().take(MAX_SUGGESTIONS).filter_map(|name| {
        let rgb = named::from_str(name)?;
        let hex = format!("#{:02x}{:02x}{:02x}", rgb.red, rgb.green, rgb.blue);
        Some(egui::Suggestion::new(name).description(hex))
    }));

    suggestions.truncate(MAX_SUGGESTIONS);
    suggestions
}

#[cfg(test)]
mod tests {
    use super::{candidates, suggestions};
    use eframe::egui;

    fn query<'a>(text: &'a str, word: &'a str, start: usize) -> egui::CompletionQuery<'a> {
        let end = egui::text::CharIndex(text.chars().count());
        egui::CompletionQuery {
            text,
            word,
            word_range: egui::text::CharIndex(start)..end,
        }
    }

    #[test]
    fn completes_only_the_first_token() {
        assert!(!suggestions(&query("re", "re", 0)).is_empty());
        // A later word would be completed if the start guard went missing.
        assert!(!candidates("gree").is_empty());
        assert!(suggestions(&query("red gree", "gree", 4)).is_empty());
        assert!(suggestions(&query("#ff0000", "ff0000", 1)).is_empty());
        assert!(suggestions(&query("rgb(255", "255", 4)).is_empty());
    }

    #[test]
    fn a_complete_name_is_not_offered_again() {
        assert!(candidates("red").is_empty());
        assert!(
            candidates("re")
                .iter()
                .any(|suggestion| suggestion.insert == "red")
        );
        assert!(candidates("rgb(").is_empty());
    }

    #[test]
    fn functions_precede_names_and_the_list_is_capped() {
        let list = candidates("o");
        assert!(list.len() <= 8);
        assert_eq!(list[0].insert, "oklch(");
        assert!(list.iter().any(|suggestion| suggestion.insert == "olive"));
    }

    #[test]
    fn prefixes_match_case_insensitively() {
        let list = candidates("REBECCA");
        assert_eq!(list[0].insert, "rebeccapurple");
    }
}
