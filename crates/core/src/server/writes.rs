//! The ledger of Nightcap's own writes of Night Shift, which tells whose write each status report
//! shows, and when a write no report shows is made again (ADR-0004).

use jiff::{SignedDuration, Timestamp};
use nightcap_protocol::OnOff;

use crate::clock::Moment;

/// How long a write holds back the same one, and how often the status is read while no report
/// shows it. A report shows a write within some 50 ms (macOS 27), and by five seconds macOS's
/// two-second fade is over, which another write would start again.
const RETRY: SignedDuration = SignedDuration::from_secs(5);
/// How long after it was made a write can still land as Nightcap's. Past this, a mark is likelier
/// the user's own switch.
const CLAIM: SignedDuration = SignedDuration::from_secs(30);
/// How many writes in a row, `RETRY` apart, can go unshown before macOS isn't responding.
const PROMPT_TRIES: u32 = 3;
/// How many more are made a minute apart, before the quarter of an hour apart of the rest.
const MINUTE_TRIES: u32 = 10;

/// Who made the write a status report is the first to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WrittenBy {
    Nightcap,
    /// Another app, such as Control Center.
    Outside,
}

/// A write as the core asked the shell for it, so from before the shell made it.
#[derive(Debug, Clone, Copy)]
struct Write {
    value: OnOff,
    asked: Moment,
}

impl Write {
    /// The marks it can leave as of `now`: from when it was asked for until `CLAIM` later, not
    /// counting time asleep. The marks are on the clock the user sees. Where that clock gained on
    /// the time awake, the Mac slept or the clock was set forward, before or after the write
    /// landed, so it can have left a mark that much later; where it lost, the clock was set back,
    /// and the mark can be that much earlier.
    fn marks(&self, now: Moment) -> std::ops::Range<Timestamp> {
        let gained = now.at.duration_since(self.asked.at) - now.awake_since(self.asked);
        let earliest = self.asked.at + gained.min(SignedDuration::ZERO);
        let latest = self.asked.at + gained.max(SignedDuration::ZERO) + CLAIM;
        earliest..latest
    }
}

/// CoreBrightness marks every write with its time, Nightcap's and Control Center's alike, and
/// clears the mark as the schedule switches Night Shift. Nightcap's own writes are told from the
/// rest by what they set, the order they were made in and the time of the mark, however late a
/// report shows it.
#[derive(Debug, Default)]
pub(crate) struct Writes {
    /// The mark the last report showed, while the write it marks stands.
    mark: Option<Timestamp>,
    /// The writes that may yet be shown, in the order they were made and land.
    unshown: Vec<Write>,
    /// The last write, until a report shows a new mark that leaves nothing on its way.
    last: Option<Write>,
    /// How many writes were made since a report last showed a new mark.
    tries: u32,
}

impl Writes {
    /// When the write that stands was made, by whichever app.
    pub(crate) fn standing(&self) -> Option<Timestamp> {
        self.mark
    }

    /// What the last write set, while a report may yet show it.
    pub(crate) fn on_its_way(&self) -> Option<OnOff> {
        self.unshown.last().map(|write| write.value)
    }

    /// Whether macOS takes Nightcap's writes and shows none of them.
    pub(crate) fn not_responding(&self) -> bool {
        self.tries > PROMPT_TRIES
    }

    /// Whose write a report of Night Shift `shown` with `mark`, read at `now`, is the first to
    /// show: None where the mark is no new one.
    pub(crate) fn reported(
        &mut self,
        shown: OnOff,
        mark: Option<Timestamp>,
        now: Moment,
    ) -> Option<WrittenBy> {
        let last = std::mem::replace(&mut self.mark, mark);
        let new = mark.filter(|_| mark != last);
        let by = new.map(|mark| self.attribute(shown, mark, now));
        // One still unshown by now would leave a mark past its claim.
        self.unshown
            .retain(|write| now.awake_since(write.asked) < CLAIM);
        if by.is_some() {
            if self.not_responding() {
                tracing::info!("macOS responds again");
            }
            self.last = self.unshown.last().copied();
            self.tries = 0;
        }
        by
    }

    /// One report can show several writes, as the last to land, so those before it landed too.
    fn attribute(&mut self, shown: OnOff, mark: Timestamp, now: Moment) -> WrittenBy {
        let landed = self
            .unshown
            .iter()
            .position(|write| write.value == shown && write.marks(now).contains(&mark));
        if let Some(landed) = landed {
            self.unshown.drain(..=landed);
            WrittenBy::Nightcap
        } else {
            self.unshown.retain(|write| mark < write.marks(now).start);
            WrittenBy::Outside
        }
    }

    /// Whether to write `wanted` at `now`: not while the same write is on its way, nor, short of
    /// being `asked` by the user, before the next try is due while macOS isn't responding.
    pub(crate) fn needs(&self, wanted: OnOff, asked: bool, now: Moment) -> bool {
        let wait = if asked { RETRY } else { self.wait() };
        self.last
            .is_none_or(|last| last.value != wanted || now.awake_since(last.asked) >= wait)
    }

    /// Nightcap writes `value` at `now`.
    pub(crate) fn wrote(&mut self, value: OnOff, now: Moment) {
        let responding = !self.not_responding();
        self.tries = self.tries.saturating_add(1);
        if responding && self.not_responding() {
            tracing::warn!(
                "macOS isn't responding: no report shows the last {PROMPT_TRIES} writes"
            );
        }
        let write = Write { value, asked: now };
        self.unshown.push(write);
        self.last = Some(write);
    }

    /// When to read the status again for want of a report that shows the last write: as the same
    /// write may be made again, then every `RETRY` for as long as it can land as Nightcap's.
    pub(crate) fn next_read(&self, now: Moment) -> Option<Timestamp> {
        let since = now.awake_since(self.last?.asked);
        let due = if since < self.wait() {
            self.wait()
        } else if since < CLAIM {
            RETRY * i32::try_from(since.as_secs() / RETRY.as_secs() + 1).ok()?
        } else {
            return None;
        };
        Some(now.at + (due - since))
    }

    /// How long the last write holds back the same one.
    fn wait(&self) -> SignedDuration {
        if self.tries <= PROMPT_TRIES {
            RETRY
        } else if self.tries <= PROMPT_TRIES + MINUTE_TRIES {
            SignedDuration::from_mins(1)
        } else {
            SignedDuration::from_mins(15)
        }
    }
}
