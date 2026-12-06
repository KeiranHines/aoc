//! `cargo flame <day> [1|2] [-s secs]`: flamegraph of one day -> flamegraph.svg.
//!
//! A launcher for `cargo flamegraph` around `src/bin/profile.rs`. It exists
//! because the profile must be built with frame pointers: perf's DWARF unwinder
//! loses the stack above the part functions, and `--config` / profile rustflags
//! can't reach the build that cargo-flamegraph starts. Setting RUSTFLAGS here
//! keeps frame pointers out of the normal `cargo aoc` / `cargo bench` builds.

use std::env;
use std::process::{self, Command};

/// Samples per second. Frame-pointer stacks are small, so this can be high.
const FREQ: &str = "4999";

fn main() {
    // RUSTFLAGS replaces build.rustflags from .cargo/config.toml, so repeat
    // target-cpu=native to profile the same code `cargo aoc` runs.
    let mut rustflags = env::var("RUSTFLAGS").unwrap_or_default();
    rustflags += " -C target-cpu=native -C force-frame-pointers=yes";

    let status = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(["flamegraph", "--profile", "profiling", "--bin", "profile"])
        // User-space samples only (no kernel symbol warnings), unwound by frame pointer.
        .args(["-c", &format!("record -e cycles:u -F {FREQ} --call-graph fp -g")])
        .arg("--")
        .args(env::args().skip(1))
        .env("RUSTFLAGS", rustflags.trim())
        .status()
        .unwrap_or_else(|e| {
            eprintln!("error: couldn't run cargo flamegraph ({e}); install it with `cargo install flamegraph`");
            process::exit(1);
        });
    process::exit(status.code().unwrap_or(1));
}
