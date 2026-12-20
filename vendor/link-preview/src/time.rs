use jiff::Timestamp;

/// Milliseconds since the Unix epoch for an RFC 3339 timestamp such as
/// `2024-01-02T03:04:05.678Z` or `2024-01-02T03:04:05+02:00`.
pub(crate) fn rfc3339_millis(value: &str) -> Option<u64> {
    let time: Timestamp = value.parse().ok()?;
    u64::try_from(time.as_millisecond()).ok()
}

/// `2024-01-02T03:04:05.678Z` for milliseconds since the Unix epoch.
pub(crate) fn rfc3339(millis: u64) -> Option<String> {
    let time = Timestamp::from_millisecond(i64::try_from(millis).ok()?).ok()?;
    Some(format!("{time:.3}"))
}

#[cfg(test)]
mod tests {
    use super::{rfc3339, rfc3339_millis};

    #[test]
    fn reads_rfc3339_timestamps() {
        assert_eq!(rfc3339_millis("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(
            rfc3339_millis("2026-10-12T00:00:00.000Z"),
            Some(1_791_763_200_000)
        );
        assert_eq!(
            rfc3339_millis("2024-02-29T12:30:15.5+02:00"),
            Some(1_709_202_615_500)
        );
        assert_eq!(
            rfc3339_millis("2024-02-29T12:30:15.123456-00:30"),
            Some(1_709_211_615_123)
        );
        assert_eq!(rfc3339_millis("yesterday"), None);
        assert_eq!(rfc3339_millis("2024-13-01T00:00:00Z"), None);
        assert_eq!(rfc3339_millis("1969-12-31T23:59:59Z"), None);
    }

    #[test]
    fn writes_rfc3339_timestamps() {
        assert_eq!(rfc3339(0).as_deref(), Some("1970-01-01T00:00:00.000Z"));
        for millis in [1_791_763_200_000, 1_709_202_615_500, 951_782_400_123] {
            assert_eq!(
                rfc3339(millis).as_deref().and_then(rfc3339_millis),
                Some(millis)
            );
        }
        assert_eq!(
            rfc3339(1_709_202_615_500).as_deref(),
            Some("2024-02-29T10:30:15.500Z")
        );
    }
}
