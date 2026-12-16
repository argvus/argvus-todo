//! Rules for the texts users type: names, task titles and descriptions.
//!
//! Every text is trimmed before it is stored. A name or title must keep at
//! least one character and stay on one line; a description may span lines and
//! is dropped when it is left empty.

/// The kind of text a rule applies to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
  ProjectName,
  SectionName,
  TaskTitle,
  TaskDescription,
}

impl Field {
  /// The most characters the field keeps.
  pub fn max_chars(self) -> usize {
    match self {
      Self::ProjectName | Self::SectionName => 120,
      Self::TaskTitle => 500,
      Self::TaskDescription => 10_000,
    }
  }

  fn allows_line_breaks(self) -> bool {
    self == Self::TaskDescription
  }
}

/// Why a text was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
  #[error("{0:?} is empty")]
  Empty(Field),
  #[error("{field:?} is longer than {max} characters")]
  TooLong { field: Field, max: usize },
  #[error("{0:?} contains a control character")]
  ControlCharacter(Field),
}

/// A trimmed one-line name or title.
pub fn line(field: Field, value: &str) -> Result<String, ValidationError> {
  let text = value.trim();
  if text.is_empty() {
    return Err(ValidationError::Empty(field));
  }
  check(field, text)?;
  Ok(text.to_owned())
}

/// A trimmed description; `None` when nothing is left after trimming.
pub fn description(value: Option<&str>) -> Result<Option<String>, ValidationError> {
  let Some(text) = value.map(str::trim).filter(|text| !text.is_empty()) else {
    return Ok(None);
  };
  check(Field::TaskDescription, text)?;
  Ok(Some(text.to_owned()))
}

fn check(field: Field, text: &str) -> Result<(), ValidationError> {
  if text.chars().count() > field.max_chars() {
    return Err(ValidationError::TooLong {
      field,
      max: field.max_chars(),
    });
  }
  let allowed = |character: char| field.allows_line_breaks() && matches!(character, '\n' | '\t');
  if text
    .chars()
    .any(|character| character.is_control() && !allowed(character))
  {
    return Err(ValidationError::ControlCharacter(field));
  }
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn trims_names_and_refuses_empty_ones() {
    assert_eq!(
      line(Field::ProjectName, "  ARGVUS  ").as_deref(),
      Ok("ARGVUS")
    );
    assert_eq!(
      line(Field::SectionName, " \t "),
      Err(ValidationError::Empty(Field::SectionName))
    );
  }

  #[test]
  fn refuses_line_breaks_in_titles_but_keeps_them_in_descriptions() {
    assert_eq!(
      line(Field::TaskTitle, "first\nsecond"),
      Err(ValidationError::ControlCharacter(Field::TaskTitle))
    );
    assert_eq!(
      description(Some(" first\n\tsecond ")),
      Ok(Some("first\n\tsecond".to_owned()))
    );
    assert_eq!(
      description(Some("bell\u{7}")),
      Err(ValidationError::ControlCharacter(Field::TaskDescription))
    );
  }

  #[test]
  fn empty_description_is_dropped() {
    assert_eq!(description(Some("   ")), Ok(None));
    assert_eq!(description(None), Ok(None));
  }

  #[test]
  fn counts_characters_not_bytes() {
    let accented_name = "ç".repeat(Field::ProjectName.max_chars());
    assert!(line(Field::ProjectName, &accented_name).is_ok());
    let long_name = format!("{accented_name}x");
    assert_eq!(
      line(Field::ProjectName, &long_name),
      Err(ValidationError::TooLong {
        field: Field::ProjectName,
        max: 120
      })
    );
  }
}
