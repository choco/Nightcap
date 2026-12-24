//! A rule as the core and `state.json` keep it: with since when it waits, where it waits for the
//! schedule to turn (ADR-0018).

use jiff::Timestamp;
use nightcap_protocol::{Length, Rule, RuleEnd};
use serde::{Deserialize, Serialize};

use super::is_turn;
use crate::schedule::{CheckedSchedule, Timeline};

/// A rule with what its end follows from. A rule until the schedule turns ends at the first turn
/// after `since`, wherever the timeline has it now. The end its length carries is where the
/// timeline last had it, which stands while the timeline can't place one, as until macOS has the
/// sun times after login.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct KeptRule {
    #[serde(flatten)]
    pub(crate) rule: Rule,
    /// Since when a rule until the schedule turns waits for its turn; None for any other. A file
    /// can hold one without it, which waits from when it's loaded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) since: Option<Timestamp>,
}

impl KeptRule {
    /// The rule, waiting since `since` if it's one until the schedule turns.
    pub(crate) fn new(rule: Rule, since: Timestamp) -> Self {
        Self {
            since: is_turn(&rule).then_some(since),
            rule,
        }
    }

    /// Has a rule loaded without `since` wait from `now`: its turn is the next one, since a rule
    /// whose turn has come is dropped as it's loaded.
    pub(crate) fn waiting_from(self, now: Timestamp) -> Self {
        let since = self.since.unwrap_or(now);
        Self::new(self.rule, since)
    }

    /// Places the end of a rule until the schedule turns where `timeline` has it now. While the
    /// schedule isn't known, or is off, the end stays as it was, for `ended` to tell a rule that
    /// waited for a turn from one set with no schedule.
    pub(super) fn follow(&mut self, timeline: &Timeline) {
        if timeline.schedule.is_none() {
            return;
        }
        if let (Length::UntilScheduleTurns { end }, Some(since)) =
            (&mut self.rule.length, self.since)
        {
            match (timeline.turn(since, self.rule.says), *end) {
                (RuleEnd::Never, _) | (RuleEnd::NextTurn, RuleEnd::At(_)) => {}
                (placed, _) => *end = placed,
            }
        }
    }

    /// Whether the rule ended by `at`, or waits for a turn of a schedule that's now off. One set
    /// with no schedule has no end and stays.
    pub(super) fn ended(&self, timeline: &Timeline, at: Timestamp) -> bool {
        let end = self.rule.length.end();
        end.at().is_some_and(|end| end <= at)
            || (is_turn(&self.rule)
                && end != RuleEnd::Never
                && timeline.schedule == Some(CheckedSchedule::Off))
    }
}
