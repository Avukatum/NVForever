# Co-op proximity voice chat

Feature issue: #5224. Every choice below is NVForever's own [design] unless a line says
otherwise. This page has two halves: the **Lane** (the network: `nvf_coop::voice`, written
here) and the audio half (capture, Opus, jitter buffer, positioned playback, settings),
which builds on the Lane's API and is described in its own section by its own session.

## Lane

The lane carries encoded voice frames between the players of a session. It does not know
about audio devices or codecs: a frame is opaque bytes. [design]

- **Unreliable and sequenced.** Frames ride their own message (`Msg::Voice`), not the
  reliable stream: a lost frame is never resent, because a late frame is useless. [design]
- **A frame** is `VoiceFrame { player: u8, seq: u16, data: Vec<u8> }` (`nvf_coop::voice`).
  `data` is at most `VOICE_FRAME_MAX` = 512 bytes (an Opus 20 ms frame is about 40-160
  bytes). `seq` counts the sender's frames and wraps at 65536. [design]
- **Receiver:** a frame whose `seq` is not newer than the newest one already taken from that
  player (wrapping compare, `voice::newer`) is dropped: late, duplicated and out-of-order
  frames never reach the audio half. A gap is not reported; the audio half's jitter buffer
  sees the missing `seq` and conceals it. A sender silent for `VOICE_RESYNC` (2 s) starts a
  new run: the next frame is taken whatever its `seq`. [design]
- **Host relay:** a guest sends its frames to the host; the host checks them
  (`nvforever::coop::voice`), then forwards each to every other player. The host's own
  frames go to every guest. The `player` field of a guest's frame must be its own id; the
  host forwards it with that id. [design]
- **Host checks** (a frame failing any is dropped and counted against the guest, never
  forwarded; the guard runs them, `nvf_coop::voice::check` and the `Kind::Voice` rate):
  1. `data.len() <= VOICE_FRAME_MAX` (a longer one does not even parse);
  2. `player` is the sender's own id;
  3. rate: a token bucket per player, a burst of `VOICE_BURST` = 10 frames, refilled at
     `VOICE_RATE` = 60 frames a second. [design]
- **Relay:** the session reports a guest's accepted frame as `Event::Voice`; the co-op
  plugin (`nvforever` `coop/voice.rs`) passes it to every other guest (`Link::relay_voice`)
  and writes it as `VoiceIn` on the host. Each frame goes once. The protocol is version 144. [design]
- **Wire:** one message kind, `player: u8`, `seq: u16` little-endian, then the bytes.
  `voice::encode` / `voice::decode` (decode is None on a cut-short or oversize frame).

### API for the audio half (names are stable) [design]

`VoiceFrame` is in `nvf_coop::voice`. The two Bevy messages are in `nvf_play::coop_voice`
(nvf-play does not depend on nvf-coop); `nvforever` bridges them to the lane
(`coop/voice.rs`) and registers them. [design]

```rust
pub const VOICE_FRAME_MAX: usize = 512;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiceFrame { pub player: u8, pub seq: u16, pub data: Vec<u8> }

/// (nvf_play::coop_voice) Written by nvf-play for each encoded frame of the local player's microphone.
/// The lane numbers it (`seq`) and stamps the local id; frames over the maximum are dropped.
#[derive(Message, Clone, Debug)]
pub struct VoiceOut { pub data: Vec<u8> }

/// Written by the lane for each frame taken from another player, in order, late ones
/// already dropped. `player` is the speaker's co-op id, never the local player's.
#[derive(Message, Clone, Debug)]
pub struct VoiceIn { pub player: u8, pub seq: u16, pub data: Vec<u8> }
```

`VoiceOut` and `VoiceIn` are Bevy messages (`MessageWriter` / `MessageReader`), registered by
the co-op plugin; outside a session, writing `VoiceOut` does nothing.
Single player is unchanged. The audio half decides who hears whom (distance, reverb).
