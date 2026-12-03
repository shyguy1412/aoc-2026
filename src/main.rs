use std::time::{Duration, Instant};

mod day_1;
mod day_2;
mod day_3;

fn main() {
    do_day(1, 1, day_1::solve_part_1);
    do_day(1, 2, day_1::solve_part_2);
    do_day(2, 1, day_2::solve_part_1);
    do_day(2, 2, day_2::solve_part_2);
    do_day(3, 1, day_3::solve_part_1);
    do_day(3, 2, day_3::solve_part_2);
}

fn do_day(day: u8, part: u8, solve: fn() -> u64) {
    let start = Instant::now();
    let result = solve();
    let duration = Instant::now().duration_since(start);
    let (duration, unit) = format_duration(duration);

    println!("Solved Day {day} Part {part} in {duration:>6.2}{unit}: {result}");
}

fn format_duration(duration: Duration) -> (f64, &'static str) {
    match duration.as_nanos() {
        0..1_000 => (duration.as_nanos() as f64, "ns"),
        1_000..100_000 => (duration.as_nanos() as f64 / 1_000f64, "µs"),
        _ => (duration.as_nanos() as f64 / 1_000_000f64, "ms"),
    }
}
