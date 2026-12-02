use std::time::{Duration, Instant};

mod day_1;
mod day_2;

fn main() {
    // do_day(1, day_1::solve);
    do_day(2, day_2::solve);
    do_day(2, day_2::solve_part_2);
}

fn do_day(day: u8, solve: fn() -> u64) {
    let start = Instant::now();
    let result = solve();
    let duration = Instant::now().duration_since(start);
    let (duration, unit) = format_duration(duration);

    println!("Day {day}: {result} in {duration}{unit}");
}

fn format_duration(duration: Duration) -> (u128, &'static str) {
    match duration.as_nanos() {
        0..10_000 => (duration.as_nanos(), "ns"),
        10_000..1_000_000 => (duration.as_micros(), "µs"),
        _ => (duration.as_millis(), "ms"),
    }
}
