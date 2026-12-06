//! Profiling harness: runs one day's part(s) in a tight loop for a few seconds
//! so a sampling profiler (perf, cargo flamegraph) collects enough samples.
//! Most parts finish in microseconds, which a single run can't profile.
//!
//! Uses the plain system allocator, so allocation shows up as it really costs
//! (the runner's counting allocator would add its own atomics to the profile).
//!
//!   cargo flame 5          flamegraph of day 5, both parts
//!   cargo flame 5 2        part 2 only
//!   cargo flame 5 2 -s 10  sample for 10 seconds instead of 5
//!
//! See "Profiling" in README.md for perf stat / perf report recipes.

use std::hint::black_box;
use std::time::{Duration, Instant};
use std::{env, process};

const USAGE: &str = "usage: profile <day> [1|2] [-s|--secs <seconds>]";

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}\n{USAGE}");
        process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut day = None;
    let mut part = None;
    let mut secs = 5.0_f64;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-s" | "--secs" => {
                let v = args.next().ok_or("--secs needs a value")?;
                secs = v.parse().map_err(|_| format!("bad --secs {v:?}"))?;
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ if day.is_none() => {
                day = Some(arg.parse::<u32>().map_err(|_| format!("bad day {arg:?}"))?)
            }
            "1" | "2" if part.is_none() => part = Some(arg.parse::<u8>().unwrap()),
            _ => return Err(format!("unexpected argument {arg:?}")),
        }
    }
    let day = day.ok_or("missing day")?;
    let d = aoc::get(day).ok_or_else(|| format!("day {day} is not registered"))?;
    let input = d
        .input()
        .ok_or_else(|| format!("no input at {}", d.input_path().display()))?;

    let parts: Vec<(u8, aoc::Part)> = [(1, d.part1), (2, d.part2)]
        .into_iter()
        .filter(|(n, _)| part.is_none_or(|p| p == *n))
        .filter_map(|(n, f)| f.map(|f| (n, f)))
        .collect();
    if parts.is_empty() {
        return Err(format!("day {day} has no solved part matching that"));
    }

    // Split the time evenly between the parts being profiled.
    let budget = Duration::from_secs_f64(secs / parts.len() as f64);
    for (n, f) in parts {
        let start = Instant::now();
        let mut runs = 0u64;
        while start.elapsed() < budget {
            black_box(f(black_box(&input)));
            runs += 1;
        }
        let per_run = start.elapsed() / runs.max(1) as u32;
        eprintln!("day {day} part {n}: {runs} runs, {per_run:?} each");
    }
    Ok(())
}
