//! Co-op: the host's "Party mode" choice for the whole party (`nvf_play::coop_party`).
//!
//! The host's own row decides; `replication` sends it to each guest (`Effect::Party`, when it
//! changes and when a guest's stream starts) and stores what a guest hears in
//! [`Coop::host_party`]. This system carries the two between the session and the game's
//! [`PartyMode`] resource: the host's value out, a guest's heard value in, and, outside a
//! session, nothing (the game's own switch alone). Party mode needs no Quest sync.

use super::Coop;
use bevy::prelude::*;
use nvf_play::coop_party::PartyMode;

pub(super) fn sync_party_mode(mut coop: ResMut<Coop>, party: Option<ResMut<PartyMode>>) {
    let Some(mut party) = party else { return };
    let (sent, heard) = target(coop.is_host(), coop.is_guest(), party.on(), coop.host_party);
    if coop.party_mode != sent && coop.is_host() {
        coop.party_mode = sent;
    }
    if !coop.is_guest() && coop.host_party.is_some() {
        coop.host_party = None;
    }
    if party.host() != heard {
        party.set_host(heard);
    }
}

/// What the host sends, and what the game follows: a host sends its own switch and follows it; a guest follows what it heard (nothing yet: off,
/// until the host's first word); a game in no session follows its own switch.
fn target(host: bool, guest: bool, own_on: bool, heard: Option<bool>) -> (bool, Option<bool>) {
    match (host, guest) {
        (true, _) => (own_on, None),
        (_, true) => (own_on, Some(heard.unwrap_or(false))),
        _ => (own_on, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_host_sends_its_own_switch_and_a_guest_follows_the_host() {
        assert_eq!(target(true, false, true, Some(false)), (true, None), "the host's switch counts for itself");
        assert_eq!(target(false, true, true, Some(false)), (true, Some(false)), "a guest follows what it heard");
        assert_eq!(target(false, true, true, None), (true, Some(false)), "before the host's word: off");
        assert_eq!(target(false, false, true, Some(true)), (true, None), "no session: the game's own switch");
    }
}
