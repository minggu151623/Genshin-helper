//! Process runtime helpers shared with Linux (`flock` single-instance guard, env flags, local time).

#[path = "../../gh-linux/src/runtime.rs"]
mod shared;

pub use shared::*;
