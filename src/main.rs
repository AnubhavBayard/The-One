//! Henry: a stickman that chases the mouse pointer, grabs it and hangs from it. For Linux with X11 and for Windows.
//!
//! He lives in a small see-through window that moves with him; clicks go through to what is below.
//! While he hangs still, he does next to nothing until the mouse moves.
//!
//! Build:  cargo build --release
//! Start:  target/release/henry
//! Stop:   pkill henry on Linux, start him a second time on Windows
//! Change: size, speed and grip are the constants at the top of stickman.rs
//! Test:   cargo test --release

// Without this Windows opens a black console window next to him.
#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

mod stickman;
#[cfg(windows)]
#[path = "windows.rs"]
mod window;
#[cfg(not(windows))]
#[path = "x11.rs"]
mod window;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    window::run()
}
