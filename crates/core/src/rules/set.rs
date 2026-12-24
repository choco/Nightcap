//! One set of rules and the invariants every mutation preserves (ADR-0018): one indefinite
//! and one temporary rule at most per place, with Adoption's linked rules removed together.

use jiff::Timestamp;
use nightcap_protocol::{
    Length, ListedRule, OnOff, Place, Refusal, Rule, RuleAdded, RuleEnd, RuleIdentity, SetBy,
};

use super::{KeptRule, indefinite, is_turn, loggable, rule};
use crate::schedule::Timeline;

/// Every rule, as what decides now, or as a trial found them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct RuleSet {
    /// The apps' and sites' indefinite rules, one per place: the config's, then the user's
    /// ad-hoc ones, which `rules.toml` keeps, then a trial's (ADR-0006).
    indefinite: Vec<Rule>,
    /// Everywhere's indefinite rule: the switch's.
    switched: Option<Rule>,
    /// Each place's temporary rule, one at most.
    temporary: Vec<KeptRule>,
    /// The place an outside change set a temporary rule at together with everywhere's: taking
    /// off either takes off both (ADR-0018).
    linked: Option<Place>,
}

impl RuleSet {
    pub(super) fn new(
        kept: Vec<KeptRule>,
        linked: Option<Place>,
        ad_hoc: Vec<(RuleIdentity, OnOff)>,
    ) -> Self {
        let mut live = Self {
            indefinite: ad_hoc
                .into_iter()
                .map(|(identity, says)| indefinite(identity, says, SetBy::You))
                .collect(),
            switched: None,
            temporary: Vec::new(),
            linked,
        };
        for kept in kept {
            let rule = &kept.rule;
            if !keepable(rule) {
                tracing::warn!(
                    "dropped a rule from state.json that Nightcap never keeps there: {} {} {:?}, set by {:?}",
                    loggable(&rule.place),
                    rule.says,
                    rule.length,
                    rule.set_by
                );
            } else if rule.length == Length::Indefinite {
                live.switched.get_or_insert(kept.rule);
            } else if live.temporary_at(&rule.place).is_none() {
                live.temporary.push(kept);
            }
        }
        live.tidy();
        live
    }

    pub(super) fn kept(&self) -> (Vec<KeptRule>, Option<Place>) {
        (
            self.temporary
                .iter()
                .cloned()
                .chain(
                    self.switched
                        .clone()
                        .map(|rule| KeptRule { rule, since: None }),
                )
                .collect(),
            self.linked.clone(),
        )
    }

    pub(super) fn ad_hoc(&self) -> Vec<(RuleIdentity, OnOff)> {
        self.indefinite
            .iter()
            .filter(|rule| rule.set_by == SetBy::You)
            .filter_map(|rule| Some((rule.place.identity()?, rule.says)))
            .collect()
    }

    pub(super) fn indefinite(&self) -> &[Rule] {
        &self.indefinite
    }

    pub(super) fn temporary(&self) -> impl Iterator<Item = &Rule> {
        self.temporary.iter().map(|kept| &kept.rule)
    }

    pub(super) fn listed(&self) -> nightcap_protocol::Rules {
        nightcap_protocol::Rules {
            rules: self
                .indefinite
                .iter()
                .map(|rule| ListedRule {
                    rule: rule.clone(),
                    snooze: self
                        .temporary_at(&rule.place)
                        .filter(|temporary| temporary.says != rule.says)
                        .cloned(),
                })
                .collect(),
            temporary: self.temporary().cloned().collect(),
        }
    }

    pub(super) fn set_config(&mut self, config: &[(RuleIdentity, OnOff)]) {
        let config: Vec<Rule> = config
            .iter()
            .map(|(identity, says)| indefinite(identity.clone(), *says, SetBy::Config))
            .collect();
        self.indefinite.retain(|rule| {
            rule.set_by != SetBy::Config && !config.iter().any(|each| each.place == rule.place)
        });
        self.indefinite.splice(0..0, config);
    }

    /// Input is checked here so the collections never hold an app's indefinite rule in the
    /// switch's slot, even if a new caller forgets the command's constraint.
    pub(super) fn set(
        &mut self,
        place: &Place,
        says: OnOff,
        length: Length,
        since: Timestamp,
    ) -> Result<(), Refusal> {
        if length == Length::Indefinite && *place != Place::Everywhere {
            return Err(Refusal::IndefiniteIsAdded);
        }
        tracing::info!("{} {says} {length:?}", loggable(place));
        self.put(rule(place.clone(), says, length, SetBy::You), since);
        Ok(())
    }

    pub(super) fn set_everywhere(&mut self, says: OnOff) {
        let switched = rule(Place::Everywhere, says, Length::Indefinite, SetBy::You);
        self.put_indefinite(switched);
    }

    /// Sets an outside change's rule, waiting since `since` for the schedule's turn, which ends
    /// it at `end`.
    pub(super) fn adopt(&mut self, place: &Place, says: OnOff, end: RuleEnd, since: Timestamp) {
        let length = Length::UntilScheduleTurns { end };
        self.put(
            rule(place.clone(), says, length, SetBy::OutsideChange),
            since,
        );
    }

    /// Adds everywhere's partner and the link in one operation. The place's adoption is
    /// installed too, so a link can never refer to a rule that is absent.
    pub(super) fn link_adoption(
        &mut self,
        place: &Place,
        says: OnOff,
        end: RuleEnd,
        since: Timestamp,
    ) {
        self.adopt(place, says, end, since);
        if *place != Place::Everywhere {
            self.adopt(&Place::Everywhere, says, end, since);
            self.linked = Some(place.clone());
        }
    }

    pub(super) fn reset(&mut self, place: &Place) {
        while self.peel(place, None) {}
    }

    pub(super) fn add_rule(
        &mut self,
        identity: &RuleIdentity,
        says: OnOff,
        set_by: SetBy,
    ) -> Result<RuleAdded, Refusal> {
        let place = Place::from(identity.clone());
        let rules = &mut self.indefinite;
        let added = match rules.iter_mut().find(|rule| rule.place == place) {
            Some(rule) if rule.says == says => RuleAdded::AlreadySays {
                set_by: rule.set_by,
            },
            Some(rule) if rule.set_by == SetBy::Config => {
                return Err(Refusal::ConfigSays {
                    identity: identity.clone(),
                    says: rule.says,
                });
            }
            Some(rule) => {
                rule.says = says;
                RuleAdded::Changed {
                    set_by: rule.set_by,
                }
            }
            None => {
                rules.push(indefinite(identity.clone(), says, set_by));
                RuleAdded::New { set_by }
            }
        };
        tracing::info!("{} rule {}: {added:?}", loggable(&place), says);
        self.reset(&place);
        Ok(added)
    }

    pub(super) fn remove_rule(&mut self, identity: &RuleIdentity) -> Result<(), Refusal> {
        let place = Place::from(identity.clone());
        let rules = &mut self.indefinite;
        let identity = identity.clone();
        match rules
            .iter()
            .find(|rule| rule.place == place)
            .map(|rule| rule.set_by)
        {
            None => return Err(Refusal::NoSuchRule { identity }),
            Some(SetBy::Config) => return Err(Refusal::ConfigRule { identity }),
            Some(_) => rules.retain(|rule| rule.place != place),
        }
        tracing::info!("removed the rule for {}", loggable(&place));
        self.reset(&place);
        Ok(())
    }

    /// Has the rules until the schedule turns follow `timeline`, then takes off those that ended
    /// by `at`, and gives their places.
    pub(super) fn expire(&mut self, timeline: &Timeline, at: Timestamp) -> Vec<Place> {
        for kept in &mut self.temporary {
            kept.follow(timeline);
        }
        let ended = (self.temporary)
            .extract_if(.., |kept| kept.ended(timeline, at))
            .map(|kept| kept.rule.place)
            .collect();
        self.tidy();
        ended
    }

    pub(super) fn schedule_edited(&mut self) {
        self.temporary.retain(|kept| !is_turn(&kept.rule));
        self.tidy();
    }

    /// Takes off the first of a place's rules that a reset would, its temporary one, then for
    /// everywhere its indefinite one, unless it says `keep`, with the one Adoption linked to it,
    /// and says whether it did.
    pub(super) fn peel(&mut self, place: &Place, keep: Option<OnOff>) -> bool {
        let switched = self
            .switched
            .as_ref()
            .filter(|_| *place == Place::Everywhere);
        let Some(rule) = self.temporary_at(place).or(switched) else {
            return false;
        };
        if Some(rule.says) == keep {
            return false;
        }
        if rule.length == Length::Indefinite {
            self.switched = None;
            return true;
        }
        let turn = is_turn(rule);
        self.temporary.retain(|kept| kept.rule.place != *place);
        if turn
            && let Some(linked) =
                (self.linked).take_if(|linked| linked == place || *place == Place::Everywhere)
        {
            let partner = if *place == Place::Everywhere {
                linked
            } else {
                Place::Everywhere
            };
            (self.temporary)
                .retain(|KeptRule { rule, .. }| !(rule.place == partner && is_turn(rule)));
        }
        true
    }

    /// Puts a rule at its place: a temporary one in place of the one there, waiting since `since`
    /// where it waits on the schedule, and everywhere's indefinite one in place of both of
    /// everywhere's. Taking off one that Adoption linked leaves its partner unlinked.
    fn put(&mut self, rule: Rule, since: Timestamp) {
        if rule.length == Length::Indefinite {
            self.put_indefinite(rule);
            return;
        }
        let kept = KeptRule::new(rule, since);
        match (self.temporary.iter_mut()).find(|each| each.rule.place == kept.rule.place) {
            Some(each) => *each = kept,
            None => self.temporary.push(kept),
        }
        self.tidy();
    }

    /// Puts everywhere's indefinite rule in place of both of everywhere's.
    fn put_indefinite(&mut self, rule: Rule) {
        self.temporary.retain(|each| each.rule.place != rule.place);
        self.switched = Some(rule);
        self.tidy();
    }

    pub(super) fn temporary_at(&self, place: &Place) -> Option<&Rule> {
        self.temporary().find(|rule| rule.place == *place)
    }

    /// An app's or site's indefinite rule, or everywhere's, the switch's.
    pub(super) fn indefinite_at(&self, place: &Place) -> Option<&Rule> {
        match place {
            Place::Everywhere => self.switched.as_ref(),
            Place::App(_) | Place::Domain(_) => {
                self.indefinite.iter().find(|rule| rule.place == *place)
            }
        }
    }

    /// Drops Adoption's link unless both its places still hold the rules it set.
    fn tidy(&mut self) {
        let temporary = &self.temporary;
        self.linked.take_if(|linked| {
            ![&*linked, &Place::Everywhere].into_iter().all(|end| {
                temporary.iter().any(|KeptRule { rule, .. }| {
                    rule.place == *end && is_turn(rule) && rule.set_by == SetBy::OutsideChange
                })
            })
        });
    }

    #[cfg(test)]
    pub(super) fn assert_sound(&self) {
        let temporary: Vec<Rule> = self.temporary().cloned().collect();
        for rules in [&self.indefinite, &temporary] {
            for (index, rule) in rules.iter().enumerate() {
                assert!(
                    !rules[index + 1..]
                        .iter()
                        .any(|other| other.place == rule.place),
                    "{} has two rules of a kind",
                    rule.place
                );
            }
        }
        assert!(
            (self.indefinite.iter())
                .all(|rule| rule.length == Length::Indefinite && rule.place != Place::Everywhere)
        );
        assert!(
            (self.switched.iter())
                .all(|rule| rule.length == Length::Indefinite && rule.place == Place::Everywhere)
        );
        assert!(
            temporary
                .iter()
                .all(|rule| rule.length != Length::Indefinite),
            "{temporary:?}"
        );
        assert!(
            (self.temporary.iter()).all(|kept| kept.since.is_some() == is_turn(&kept.rule)),
            "{:?}",
            self.temporary
        );
        assert!(
            (temporary.iter().chain(&self.switched)).all(keepable),
            "{temporary:?} {:?}",
            self.switched
        );
        let rules = &temporary;
        if let Some(linked) = &self.linked {
            assert_ne!(*linked, Place::Everywhere);
            for end in [linked, &Place::Everywhere] {
                assert!(
                    rules.iter().any(|rule| rule.place == *end
                        && rule.set_by == SetBy::OutsideChange
                        && is_turn(rule)),
                    "{end} has no rule for the link to {linked}"
                );
            }
        }
    }
}

/// Whether `rule` is of a kind Nightcap keeps in `state.json` (ADR-0018): a temporary rule, the
/// user's or an outside change's until the schedule turns, as Adoption sets it, or everywhere's
/// indefinite rule, the switch's. A rule of the user's until the schedule turns always knows its
/// turn: the command that would set one without it is refused.
fn keepable(rule: &Rule) -> bool {
    match (rule.set_by, rule.length) {
        (SetBy::You, Length::Indefinite) => rule.place == Place::Everywhere,
        (
            SetBy::You,
            Length::Until { .. }
            | Length::UntilScheduleTurns {
                end: RuleEnd::At(_),
            },
        )
        | (SetBy::OutsideChange, Length::UntilScheduleTurns { .. }) => true,
        (
            SetBy::You,
            Length::UntilScheduleTurns {
                end: RuleEnd::NextTurn | RuleEnd::Never,
            },
        )
        | (SetBy::OutsideChange, Length::Indefinite | Length::Until { .. })
        | (SetBy::Config | SetBy::Trial, _) => false,
    }
}
