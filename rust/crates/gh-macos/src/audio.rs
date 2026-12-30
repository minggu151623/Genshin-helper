//! Sound cues. Playback is not available on macOS in version 1: the shared worker looks for Linux
//! players only, finds none and stays silent.

#[path = "../../gh-win32/src/audio.rs"]
mod shared;

pub use shared::*;
