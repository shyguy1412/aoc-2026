use std::time::Duration;

mod day_1;

fn main() {
    do_day(1, day_1::solve);
}

fn do_day(day: u8, solve: fn() -> (usize, Duration)) {
    let (result, duration) = solve();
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
