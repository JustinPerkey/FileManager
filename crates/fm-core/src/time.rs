//! UTC time stamps, in the two forms the app writes: one safe inside a file
//! name, one for people.

use std::time::{SystemTime, UNIX_EPOCH};

use time::OffsetDateTime;

/// `t` as a civil UTC time; times before the epoch (or out of the `time`
/// crate's range) read as the epoch.
fn civil(t: SystemTime) -> OffsetDateTime {
    let secs = t
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_secs()).ok())
        .and_then(|s| OffsetDateTime::from_unix_timestamp(s).ok());
    secs.unwrap_or(OffsetDateTime::UNIX_EPOCH)
}

/// `yyyymmddThhmmssZ` (UTC) for `t`; times before the epoch read as the epoch.
#[must_use]
pub fn utc_stamp(t: SystemTime) -> String {
    let t = civil(t);
    format!(
        "{:04}{:02}{:02}T{:02}{:02}{:02}Z",
        t.year(),
        u8::from(t.month()),
        t.day(),
        t.hour(),
        t.minute(),
        t.second()
    )
}

/// `YYYY-MM-DD HH:MM:SS UTC` for `t`; times before the epoch read as the epoch.
#[must_use]
pub fn utc_display(t: SystemTime) -> String {
    let t = civil(t);
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC",
        t.year(),
        u8::from(t.month()),
        t.day(),
        t.hour(),
        t.minute(),
        t.second()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn at(secs: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(secs)
    }

    #[test]
    fn utc_stamp_known_instants() {
        assert_eq!(utc_stamp(UNIX_EPOCH), "19700101T000000Z");
        assert_eq!(utc_stamp(at(1_773_396_900)), "20260313T101500Z");
        assert_eq!(utc_stamp(at(951_782_400 + 86_399)), "20000229T235959Z");
        assert_eq!(
            utc_stamp(UNIX_EPOCH - Duration::from_secs(5)),
            "19700101T000000Z"
        );
    }

    #[test]
    fn utc_display_known_instants() {
        assert_eq!(utc_display(UNIX_EPOCH), "1970-01-01 00:00:00 UTC");
        // 2026-12-02 14:03:11 UTC
        assert_eq!(utc_display(at(1_796_220_191)), "2026-12-02 14:03:11 UTC");
        assert_eq!(
            utc_display(UNIX_EPOCH - Duration::from_secs(5)),
            "1970-01-01 00:00:00 UTC"
        );
    }
}
