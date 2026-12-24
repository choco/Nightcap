//! The steps of a turn that keep Night Shift in line with macOS: catching up on the schedule,
//! reading its status reports, writing Night Shift and keeping the wakeup. Writing Night Shift and
//! reading its status reports reconcile against the schedule the core computes (ADR-0004).

use jiff::{SignedDuration, Timestamp};
use nightcap_protocol::{NightShift, OnOff, Reason, Schedule};

use crate::schedule::CheckedSchedule;
use crate::server::state::{Inner, Session};
use crate::setup::checks::SUN_TIMES_PATIENCE;
use crate::{Effect, SwitchedBy};

impl Inner {
    /// Night Shift as CoreBrightness reports it: while the session is this user's, a schedule
    /// edit is a schedule transition, and anything else is reconciled.
    pub(crate) fn status_changed(
        &mut self,
        enabled: bool,
        schedule: Schedule,
        sun_schedule_set_aside: bool,
        written_at: Option<Timestamp>,
        switched_by: SwitchedBy,
        now: Timestamp,
    ) -> Option<Effect> {
        if self.facts.session == Session::Away {
            tracing::debug!("ignored a status callback while dormant");
            return None;
        }
        self.facts.written_at = written_at;
        self.facts.on_its_way = None;
        let observed = if enabled {
            NightShift::On
        } else {
            NightShift::Off
        };
        let switched = std::mem::replace(&mut self.facts.night_shift, observed) != observed;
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
            self.reconcile(enabled, switched_by, switched, now)
        }
    }

    /// Reconciles a status callback with what the core wants, by whose write it shows
    /// (ADR-0004). The schedule's switch and Nightcap's own write need nothing. Another app's
    /// write that differs from what the core wants, or that comes while nothing decides yet, is
    /// an outside change, handled like the equivalent command (ADR-0018), and told.
    fn reconcile(
        &mut self,
        enabled: bool,
        switched_by: SwitchedBy,
        switched: bool,
        now: Timestamp,
    ) -> Option<Effect> {
        let observed = OnOff::from(enabled);
        if self.facts.left_by_last_run.take() == Some(observed) {
            tracing::info!("Night Shift is where the last run left it");
            return None;
        }
        match switched_by {
            SwitchedBy::Schedule => {
                if switched {
                    tracing::info!("the schedule turned Night Shift {observed}");
                }
                None
            }
            SwitchedBy::Nightcap => None,
            SwitchedBy::Outside => {
                if self.decision(now).state == Some(observed) {
                    return None;
                }
                tracing::info!("Night Shift turned {observed} outside Nightcap");
                self.rules
                    .adopt(observed, self.facts.written_at, &self.facts.world(now))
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
    /// login to work out, so the wakeup comes at the next whole minute instead: the shell reads
    /// them again before each. It comes too as the patience for them ends, when going without
    /// them becomes a problem with no input to show it, so that the problem appears in a fact's
    /// turn.
    pub(crate) fn reschedule(&mut self, now: Timestamp) -> Option<Effect> {
        let transition = self
            .facts
            .timeline
            .next_transition(self.facts.applied_until);
        let awaits_sun_times = transition.is_none()
            && self.facts.timeline.schedule == Some(CheckedSchedule::SunsetToSunrise);
        self.facts.sun_times_awaited_since =
            awaits_sun_times.then(|| self.facts.sun_times_awaited_since.unwrap_or(now));
        #[expect(
            clippy::expect_used,
            reason = "rounding fails only beside jiff's limits, millennia from any clock"
        )]
        let retry = awaits_sun_times.then(|| {
            now.round(
                jiff::TimestampRound::new()
                    .smallest(jiff::Unit::Minute)
                    .mode(jiff::RoundMode::Trunc),
            )
            .expect("a minute rounds any time")
                + SignedDuration::from_mins(1)
        });
        let patience_ends = self
            .facts
            .sun_times_awaited_since
            .map(|since| since + SUN_TIMES_PATIENCE)
            .filter(|ends| *ends > now);
        let next = transition
            .or(retry)
            .into_iter()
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
    /// a write cuts short in macOS (ADR-0021). The shell writes once while the same write is on
    /// its way, so asking again before its status arrives changes nothing.
    pub(crate) fn enforce(&mut self, now: Timestamp) -> Option<Effect> {
        if self.facts.night_shift == NightShift::Unavailable
            || self.facts.session != Session::Active
        {
            return None;
        }
        // A new watch keeps Night Shift as it is until its first read, or a command (ADR-0012).
        if self.watching.awaits_first_read() {
            return None;
        }
        let decision = self.decision(now);
        let wanted = decision.state? == OnOff::On;
        let schedule_decides = matches!(decision.reasons.first(), Some(Reason::Schedule { .. }));
        if (schedule_decides && self.left_to_macos())
            || wanted == (self.facts.night_shift == NightShift::On)
        {
            return None;
        }
        let tint = if schedule_decides {
            self.facts.timeline.fade(self.facts.applied_until)
        } else {
            None
        };
        self.facts.on_its_way = Some(OnOff::from(wanted));
        Some(Effect::SetNightShift {
            enabled: wanted,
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
        self.facts
            .written_at
            .is_none_or(|written| last_transition.is_some_and(|transition| written < transition))
    }
}
