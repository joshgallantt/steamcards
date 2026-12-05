use game::AppId;
use jiff::Timestamp;

/// A game whose last drop came this session: seen at `at`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Finished {
    pub app_id: AppId,
    pub at: Timestamp,
}
