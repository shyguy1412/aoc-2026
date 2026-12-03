use std::time::Instant;

mod day_1;
mod day_2;
mod day_3;

fn main() {
    // do_day(1, 1, day_1::solve_part_1);
    // do_day(1, 2, day_1::solve_part_2);
    // do_day(2, 1, day_2::solve_part_1);
    // do_day(2, 2, day_2::solve_part_2);
    // do_day(3, 1, day_3::solve_part_1);
    do_day(3, 2, day_3::solve_part_2);
}

fn do_day(day: u8, part: u8, solve: fn() -> u64) {
    let mut total = 0;
    let bench_time = 1000;
    let bench_start = Instant::now();
    let i = 'benchmark: {
        for i in 1.. {
            let start = Instant::now();
            solve();
            let end = Instant::now();
            let duration = end.duration_since(start);
            total += duration.as_nanos();
            if Instant::now().duration_since(bench_start).as_millis() >= bench_time {
                break 'benchmark i;
            }
        }
        unreachable!()
    };
    let (duration, unit) = format_duration(total / i);

    println!(
        "Solved Day {day} Part {part} in {duration:>6.2}{unit}: {}",
        solve()
    );
}

fn format_duration(nanos: u128) -> (f64, &'static str) {
    match nanos {
        0..1_000 => (nanos as f64, "ns"),
        1_000..100_000 => (nanos as f64 / 1_000f64, "µs"),
        _ => (nanos as f64 / 1_000_000f64, "ms"),
    }
}
