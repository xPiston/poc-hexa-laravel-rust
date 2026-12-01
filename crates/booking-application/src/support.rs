use booking_domain::{Instant, civil};

use crate::errors::{UseCaseError, UseCaseResult};

/// Traduit une date scalaire (ISO 8601, avec ou sans decalage) recue d'un
/// adapter primaire en instant du domaine. Une date sans decalage est
/// consideree UTC, comme dans les trois autres versions du POC.
pub fn parse_flexible_instant(value: &str) -> UseCaseResult<Instant> {
    let value = value.trim();

    if let Ok(instant) = value.parse::<Instant>() {
        return Ok(instant);
    }

    let naive = value.replace(' ', "T");
    let candidates = [naive.clone(), format!("{naive}:00")];

    for candidate in candidates {
        if let Ok(local) = candidate.parse::<civil::DateTime>()
            && let Ok(zoned) = local.in_tz("UTC")
        {
            return Ok(zoned.timestamp());
        }
    }

    Err(UseCaseError::UnreadableInstant(value.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_offset_aware_timestamp_is_taken_as_is() {
        let instant = parse_flexible_instant("2026-12-01T10:00:00+01:00").unwrap();

        assert_eq!(instant.to_string(), "2026-12-01T09:00:00Z");
    }

    #[test]
    fn a_naive_date_time_is_taken_as_utc() {
        for value in ["2026-12-01T09:00:00", "2026-12-01 09:00:00", "2026-12-01T09:00"] {
            assert_eq!(
                parse_flexible_instant(value).unwrap().to_string(),
                "2026-12-01T09:00:00Z",
                "{value:?}"
            );
        }
    }

    #[test]
    fn anything_else_is_refused_as_input_rather_than_crashing() {
        assert!(matches!(
            parse_flexible_instant("demain matin"),
            Err(UseCaseError::UnreadableInstant(_))
        ));
    }
}
