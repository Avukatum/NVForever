//! Co-op proximity voice chat, the audio half (#5224, docs/design/coop-voice.md).
//!
//! The network lane is `nvf_coop::voice`, which `nvforever` bridges to the two messages
//! below.

use bevy::prelude::*;

/// One encoded frame of the local player's microphone, for the lane to send.
#[derive(Message, Clone, Debug)]
pub struct VoiceOut {
    pub data: Vec<u8>,
}

/// One frame the lane took from another player, in order, late ones already dropped.
#[derive(Message, Clone, Debug)]
pub struct VoiceIn {
    pub player: u8,
    pub seq: u16,
    pub data: Vec<u8>,
}
