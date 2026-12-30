//! Wish-history import is not available on macOS: the iOS game keeps no such cache, and the
//! shared probe finds no running Windows game, so it reports "game not found".

#[path = "../../gh-win32/src/wish_cache.rs"]
mod shared;

pub use shared::*;
