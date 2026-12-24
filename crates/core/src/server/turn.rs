//! The steps of a turn that keep Night Shift in line with macOS: catching up on the schedule,
//! reading its status reports, writing Night Shift and keeping the wakeup. Writing Night Shift and
//! reading its status reports reconcile against the schedule the core computes (ADR-0004).

use jiff::{SignedDuration, Timestamp};
use nightcap_protocol::{NightShift, OnOff, Reason, Schedule};

use crate::clock::Moment;
use crate::schedule::CheckedSchedule;
use crate::server::state::{Inner, Left, Session};
use crate::server::writes::WrittenBy;
use crate::setup::checks::SUN_TIMES_PATIENCE;
use crate::{Cause, Effect};

/// When to read again what CoreBrightness has gone without since `since`: at the next whole
/// minute for as long as it can take to have the sun times, then at the next quarter of an hour. A
/// Mac can go without them for good, with Location Services off, where a wakeup each minute would
/// never stop; every quarter hour adds a third at most to what the app's own five-minute reads
/// cost, and waking or opening the menu reads them sooner.
fn next_read(since: Timestamp, now: Timestamp) -> Timestamp {
    let minutes = if now.duration_since(since) < SUN_TIMES_PATIENCE {
        1
    } else {
        15
    };
    #[expect(
        clippy::expect_used,
        reason = "rounding fails only beside jiff's limits, millennia from any clock"
    )]
    let last = now
        .round(
            jiff::TimestampRound::new()
                .smallest(jiff::Unit::Minute)
                .increment(minutes)
                .mode(jiff::RoundMode::Trunc),
        )
        .expect("a quarter of an hour divides a day");
    last + SignedDuration::from_mins(minutes)
}

impl Inner {
    /// Night Shift as CoreBrightness reports it: while the session is this user's, a schedule
    /// edit is a schedule transition, and anything else is reconciled.
    pub(crate) fn status_changed(
        &mut self,
        enabled: bool,
        schedule: Schedule,
        sun_schedule_set_aside: bool,
        written_at: Option<Timestamp>,
        now: Moment,
    ) -> Option<Effect> {
        if self.facts.session == Session::Away {
            tracing::debug!("ignored a status callback while dormant");
            return None;
        }
        let written_by = self
            .facts
            .writes
            .reported(OnOff::from(enabled), written_at, now);
        let now = now.at;
        self.facts.unread_since = None;
        let left = self.facts.left.take();
        let observed = if enabled {
            NightShift::On
        } else {
            NightShift::Off
        };
        let last = std::mem::replace(&mut self.facts.night_shift, observed);
        if last != observed && last != NightShift::Unavailable && written_by.is_none() {
            tracing::info!("the schedule turned Night Shift {}", OnOff::from(enabled));
        }
        // A shell bug, logged rather than a panic, which would stop the app (ADR-0002).
        let checked = CheckedSchedule::try_from(schedule)
            .inspect_err(|error| {
                tracing::error!("the shell reported a schedule it can't have: {error}");
            })
            .ok();
        let previous = std::mem::replace(&mut self.facts.timeline.schedule, checked);
        self.setup
            .schedule_reported(sun_schedule_set_aside && schedule == Schedule::Off);
        self.rules.expire(&self.facts.timeline, now);
        if self.facts.session == Session::Back {
            // The shell's fresh read after returning: nobody could change Night Shift by
            // hand while the session was away.
            self.facts.session = Session::Active;
            None
        } else if previous
            .zip(checked)
            .is_some_and(|(previous, checked)| previous != checked)
        {
            // macOS applies an edited schedule at once, so the edit is a schedule
            // transition and whatever it switched isn't an outside change.
            tracing::info!("schedule edited");
            self.rules.schedule_edited();
            None
        } else {
            self.reconcile(enabled, written_by, left, now)
        }
    }

    /// CoreBrightness can't say how Night Shift stands: nothing is written, and clients hear it's
    /// unavailable, until it can. The schedule and the rules stay as they were, and where Night
    /// Shift was left is kept for the report that shows it again, so that going unread for a while
    /// is no outside change and ends no rule (ADR-0004).
    pub(crate) fn status_unavailable(&mut self, now: Timestamp) {
        if self.facts.session == Session::Away {
            return;
        }
        self.facts.unread_since.get_or_insert(now);
        if self.facts.night_shift == NightShift::Unavailable {
            return;
        }
        tracing::warn!("Night Shift is unavailable");
        self.facts.left = self.left();
        self.facts.night_shift = NightShift::Unavailable;
    }

    /// Reconciles a status report with what the core wants, by whose write it's the first to show
    /// (ADR-0004). The schedule's switch and Nightcap's own write need nothing. Another app's
    /// write that differs from what the core wants, or that comes while nothing decides yet, is
    /// an outside change, handled like the equivalent command (ADR-0018), and told, unless Night
    /// Shift is only where it was `left` as it went unread.
    fn reconcile(
        &mut self,
        enabled: bool,
        written_by: Option<WrittenBy>,
        left: Option<Left>,
        now: Timestamp,
    ) -> Option<Effect> {
        let observed = OnOff::from(enabled);
        if left.is_some_and(|left| left.shows(observed, now)) {
            tracing::info!("Night Shift is where it was left");
            return None;
        }
        match written_by {
            None | Some(WrittenBy::Nightcap) => None,
            Some(WrittenBy::Outside) => {
                if self.decision(now).state == Some(observed) {
                    return None;
                }
                tracing::info!("Night Shift turned {observed} outside Nightcap");
                self.rules.adopt(
                    observed,
                    self.facts.writes.standing(),
                    &self.facts.world(now),
                )
            }
        }
    }

    /// Ends the rules that ran out, and applies every schedule transition that came due since the
    /// last turn. Rules end by the clock as it reads; the schedule never runs backwards, though
    /// the clock can.
    pub(crate) fn catch_up(&mut self, now: Timestamp) {
        self.rules.expire(&self.facts.timeline, now);
        if now <= self.facts.applied_until {
            return;
        }
        if let Some(transition) = self
            .facts
            .timeline
            .next_transition(self.facts.applied_until)
            && transition <= now
        {
            tracing::info!("schedule transition at {transition}");
        }
        self.facts.applied_until = now;
    }

    /// Keeps the shell's one wakeup at the next schedule transition or the end of a rule,
    /// whichever comes first, asking only when that changes. Sunset to sunrise with no
    /// transition ahead lacks the sun times, which CoreBrightness can take a minute or two after
    /// login to work out, so the wakeup comes at the `next_read` instead: the shell reads them, and
    /// Night Shift's status, again before each. It does too while CoreBrightness can't say how
    /// Night Shift stands, and while no report shows Nightcap's last write (ADR-0004). It comes as
    /// well as the patience for the sun times ends, when going without them becomes a problem with
    /// no input to show it, so that the problem appears in a fact's turn.
    pub(crate) fn reschedule(&mut self, now: Moment) -> Option<Effect> {
        let Moment { at, .. } = now;
        let transition = self
            .facts
            .timeline
            .next_transition(self.facts.applied_until);
        let awaits_sun_times = transition.is_none()
            && self.facts.timeline.schedule == Some(CheckedSchedule::SunsetToSunrise);
        self.facts.sun_times_awaited_since =
            awaits_sun_times.then(|| self.facts.sun_times_awaited_since.unwrap_or(at));
        // The shell reads the status as the session comes back, and reports none of it before.
        let here = self.facts.session != Session::Away;
        let unread_since = self.facts.unread_since.filter(|_| here);
        let unshown = (self.facts.writes.next_read(now)).filter(|_| here);
        let reads = [self.facts.sun_times_awaited_since, unread_since]
            .into_iter()
            .flatten()
            .map(|since| next_read(since, at));
        let patience_ends = self
            .facts
            .sun_times_awaited_since
            .map(|since| since + SUN_TIMES_PATIENCE)
            .filter(|ends| *ends > at);
        let next = transition
            .into_iter()
            .chain(reads)
            .chain(unshown)
            .chain(patience_ends)
            .chain(self.rules.ends())
            .min();
        if next == self.wakeup {
            return None;
        }
        self.wakeup = next;
        Some(match next {
            Some(at) => Effect::ScheduleWakeup { at: at.into() },
            None => Effect::CancelWakeup,
        })
    }

    /// Writes Night Shift when what the core wants differs from what was last observed
    /// (ADR-0004), short of what's left to macOS's schedule. A write that gives Night Shift back
    /// to the schedule during one of the schedule's fades carries what's left of that fade, which
    /// a write cuts short in macOS (ADR-0021). The same write is made once while it's on its way,
    /// and while macOS isn't responding only now and then, or as the user asks.
    pub(crate) fn enforce(&mut self, cause: Cause, now: Moment) -> Option<Effect> {
        if self.facts.night_shift == NightShift::Unavailable
            || self.facts.session != Session::Active
        {
            return None;
        }
        // A new watch keeps Night Shift as it is until its first read, or a command (ADR-0012).
        if self.watching.awaits_first_read() {
            return None;
        }
        let decision = self.decision(now.at);
        let wanted = decision.state?;
        let asked = matches!(cause, Cause::Command | Cause::Quit);
        let schedule_decides = matches!(decision.reasons.first(), Some(Reason::Schedule { .. }));
        if (schedule_decides && self.left_to_macos())
            || wanted == OnOff::from(self.facts.night_shift == NightShift::On)
            || !(self.facts.writes).needs(wanted, asked, now)
        {
            return None;
        }
        let tint = if schedule_decides {
            self.facts.timeline.fade(self.facts.applied_until)
        } else {
            None
        };
        self.facts.writes.wrote(wanted, now);
        Some(Effect::SetNightShift {
            enabled: wanted == OnOff::On,
            tint,
        })
    }

    /// Whether Nightcap leaves Night Shift to macOS's schedule, where it decides alone. macOS
    /// performs its own transitions, fading them over minutes where a write fades in two seconds.
    /// Nightcap leaves them unless a write since the schedule's last transition stands: Nightcap's
    /// own, from a rule that no longer decides. Night Shift with no write standing is as the
    /// schedule left it, or as its next transition will, and macOS performs a transition over
    /// any write from before it (ADR-0004).
    fn left_to_macos(&self) -> bool {
        let last_transition = (self.facts.timeline).last_transition(self.facts.applied_until);
        (self.facts.writes.standing())
            .is_none_or(|written| last_transition.is_some_and(|transition| written < transition))
    }
}
