//! The search of an open project: which sections and tasks a typed text
//! finds. Both interfaces use it, so the same text finds the same rows.

use crate::model::{Section, Task};
use unicode_normalization::UnicodeNormalization;

/// The words typed in the search bar.
///
/// Case and accents do not count, and a word may be part of a longer one. An
/// item is found when it has every word, in any order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Query {
  words: Vec<String>,
}

impl Query {
  pub fn new(text: &str) -> Self {
    Self {
      words: fold(text).split_whitespace().map(str::to_owned).collect(),
    }
  }

  /// Whether there is nothing to search for: no text, or only spaces.
  pub fn is_empty(&self) -> bool {
    self.words.is_empty()
  }

  /// Whether the name of `section` has every word.
  pub fn matches_section(&self, section: &Section) -> bool {
    self.found_in(&[&section.name])
  }

  /// Whether every word is in the title or the description of `task`, or in
  /// the name of its `section`: "shopping milk" finds "Milk" in "Shopping".
  pub fn matches_task(&self, section: &Section, task: &Task) -> bool {
    let description = task.description.as_deref().unwrap_or_default();
    self.found_in(&[&section.name, &task.title, description])
  }

  fn found_in(&self, texts: &[&str]) -> bool {
    let texts: Vec<String> = texts.iter().map(|text| fold(text)).collect();
    self
      .words
      .iter()
      .all(|word| texts.iter().any(|text| text.contains(word)))
  }
}

/// `text` in lower case and without accents. Only the accents of the Latin,
/// Greek and Cyrillic scripts go: in others, such as Devanagari, the marks
/// are vowels and change the word.
fn fold(text: &str) -> String {
  text
    .to_lowercase()
    .nfkd()
    .filter(|character| !matches!(character, '\u{300}'..='\u{36f}'))
    // The Turkish dotless i, whose upper case is the common "I".
    .map(|character| if character == 'ı' { 'i' } else { character })
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn case_accents_and_letter_forms_do_not_count() {
    assert_eq!(fold("SEÇÃO"), fold("secao"));
    assert_eq!(fold("cafe\u{301}"), fold("Café"));
    assert_eq!(fold("ISPARTA ılık"), fold("ısparta ILIK"));
    assert_eq!(fold("İzmir"), fold("izmir"));
  }

  #[test]
  fn vowel_signs_of_other_scripts_are_kept() {
    assert_ne!(fold("की"), fold("का"));
    assert!(fold("कार्य सूची").contains(&fold("सूची")));
    assert!(fold("한국어 작업").contains(&fold("작업")));
  }

  #[test]
  fn only_spaces_search_for_nothing() {
    assert!(Query::new("").is_empty());
    assert!(Query::new(" \t ").is_empty());
    assert!(!Query::new(" a ").is_empty());
  }
}
