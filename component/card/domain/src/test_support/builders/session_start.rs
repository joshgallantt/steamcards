use jiff::Timestamp;

/// Tuesday 29 September 2026, 09:14: when the session in the design's
/// mockups starts.
pub fn session_start() -> Timestamp {
    "2026-09-29T09:14:00Z"
        .parse::<Timestamp>()
        .expect("a valid date")
}
