//! Local player card: identity, record, roster and achievements, saved beside the config.
mod achievements;
mod boss_record;
#[cfg(test)]
mod challenge_tests;
mod challenges;
mod mastery;
mod progress;
mod rank;
mod record;
#[cfg(test)]
mod streak_tests;
#[cfg(test)]
mod tests;

pub(crate) use achievements::{achievements, Achievement};
pub(crate) use boss_record::{clock, BossBest};
pub(crate) use challenges::{Bout, Challenge, Daily, Goal, DAILY_SLOTS};
pub(crate) use mastery::{mastery, title, title_rank, Mastery, MAX_LEVEL};
pub(crate) use progress::BoutReward;
pub(crate) use rank::{rank, rank_name};
pub(crate) use record::{matches_word, seeking_label, Card, Record, SEEKING_COUNT};
