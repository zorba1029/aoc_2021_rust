// advent of code 2021 in RUST - Day 18 (flat (value, depth), no tree)
use pretty_env_logger;

#[allow(unused_imports)]
use aoc_2021_rust::utils;

use aoc_2021_rust::advent::day18;

fn main() {
    pretty_env_logger::init();

    day18::day_18_flat::do_day_18_flat();
}

// run
//   RUST_LOG=info cargo run --bin day18_flat
// prints: Part 1 magnitude = 4140, Part 2 largest pair mag = 3993
