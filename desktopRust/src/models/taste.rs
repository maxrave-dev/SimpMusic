/*
 * SimpMusic - https://github.com/maxrave-dev/SimpMusic
 * Copyright (C) 2023-present maxrave-dev and contributors
 *
 * Licensed under the GNU General Public License v3.0 with additional terms
 * under section 7 (see the LICENSE file). In short:
 * - Do not use this code in closed-source or non-GPL software. Any software
 *   that includes it and is distributed must be released, with its full
 *   source code, under the GPL v3.
 * - Keep this notice intact and show "Based on SimpMusic by maxrave-dev"
 *   in the app's About or Credits screen.
 * - Give modified versions a different name, application ID and icon, and do
 *   not use the SimpMusic name or logo.
 * - Do not use this code to train, fine-tune or evaluate AI models.
 *
 * Violations will be reported, including DMCA takedown notices to the
 * hosting service or app store.
 */

use jiff::civil::Date;
use serde::{Deserialize, Deserializer, de::Error as _};

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub headline: String,
    pub summary: String,
    pub artist_images: Vec<String>,
    #[serde(rename = "generatedAt", deserialize_with = "day_of")]
    pub generated_on: Date,
}

fn day_of<'de, D: Deserializer<'de>>(from: D) -> Result<Date, D::Error> {
    let at: jiff::civil::DateTime = String::deserialize(from)?
        .parse()
        .map_err(D::Error::custom)?;
    Ok(at.date())
}

#[derive(Deserialize)]
pub struct Taste {
    pub tracking: bool,
    /// Whether an API key is set.
    pub configured: bool,
    pub profile: Option<Profile>,
}

#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub active_days: i64,
    pub artist_images: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FailureKind {
    NotConfigured,
    Rejected,
    Temporary,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Failure {
    pub kind: FailureKind,
    pub status_code: Option<u16>,
    pub message: Option<String>,
}

#[derive(Deserialize)]
pub struct Answer {
    pub profile: Option<Profile>,
    pub error: Option<Failure>,
}

#[cfg(test)]
mod tests {
    use super::{Answer, FailureKind};
    use jiff::civil::date;

    #[test]
    fn an_answer_is_a_reading_or_a_failure() {
        let read = |json| serde_json::from_value::<Answer>(json).unwrap();
        let reading = read(serde_json::json!({"error": null, "profile": {
            "headline": "Night driver", "summary": "Slow.", "artistImages": [],
            "generatedAt": "2026-12-20T23:59:59.5"
        }}));
        assert_eq!(reading.profile.unwrap().generated_on, date(2026, 12, 20));
        let refused = read(serde_json::json!({"profile": null, "error": {
            "kind": "NOT_CONFIGURED", "statusCode": null, "message": null
        }}));
        assert_eq!(refused.error.unwrap().kind, FailureKind::NotConfigured);
    }
}
