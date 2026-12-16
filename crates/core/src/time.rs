//! Timestamps as stored in the database and in exports.
//!
//! Every timestamp is UTC with millisecond precision, written in RFC 3339
//! (`2026-12-15T22:30:00.000Z`). Truncating to milliseconds when the value is
//! taken keeps a round trip through SQLite or JSON exact.

use chrono::{DateTime, SecondsFormat, SubsecRound, Utc};

/// The current time, truncated to milliseconds.
pub(crate) fn now() -> DateTime<Utc> {
  Utc::now().trunc_subsecs(3)
}

pub(crate) fn to_text(value: DateTime<Utc>) -> String {
  value.to_rfc3339_opts(SecondsFormat::Millis, true)
}

pub(crate) fn from_text(text: &str) -> Option<DateTime<Utc>> {
  DateTime::parse_from_rfc3339(text)
    .ok()
    .map(|value| value.with_timezone(&Utc))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn text_round_trip_is_exact() {
    let moment = now();
    assert_eq!(from_text(&to_text(moment)), Some(moment));
    assert!(to_text(moment).ends_with('Z'));
  }

  #[test]
  fn rejects_text_that_is_not_rfc3339() {
    assert_eq!(from_text("yesterday"), None);
  }
}
