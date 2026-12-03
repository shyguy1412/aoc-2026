struct RotatedSpan {
    x: usize,
    y: usize,
    down: usize,
    right: usize,
}

pub(crate) fn solve_part_2() -> u64 {
    const INPUT: &str = include_str!("./input.txt");
    const INPUT_LEN: usize = INPUT.len();
    // Quadratic formula or something, idk.
    const WIDTH: usize = ((1 + 4 * INPUT_LEN).isqrt() - 1) / 2;
    //3D array that represents each possible span. x, y, span down, span right
    let mut pairs = vec![[[[false; WIDTH]; WIDTH]; WIDTH]; WIDTH].into_boxed_slice();
    let mut rot_spans = vec![];

    let mut boxes = 0;
    let mut span_beginnings = [[false; WIDTH]; WIDTH];
    for (y, line) in INPUT.lines().enumerate() {
        for (x, char) in line.as_bytes().iter().enumerate() {
            if *char == b'#' {
                span_beginnings[x][y] = true;
            } else {
                continue;
            }

            let spans = span_beginnings[0..x]
                .into_iter()
                .enumerate()
                //indexing span_beginnings gives a column at x
                .flat_map(|(x, col)| {
                    col[0..=y]
                        .into_iter()
                        .enumerate()
                        .filter(|(.., is_span)| **is_span)
                        .map(move |(y, ..)| (x, y))
                });
            // .collect::<Vec<_>>();

            for (span_x, span_y) in spans {
                let span_width = x - span_x;
                let span_height = y - span_y;
                // println!(
                //     "SPAN DETECTED: FROM ({}, {}) TO ({}, {}) WITH W={} H={}",
                //     span_x, span_y, x, y, span_width, span_height
                // );
                pairs[span_x][span_y][span_width][span_height] = true;
                rot_spans.push(RotatedSpan {
                    x: span_x,
                    y: span_y,
                    down: span_width,
                    right: span_height,
                });
                if span_width > span_y {
                    continue;
                }
                let box_x = span_x + span_height;
                let box_y = span_y - span_width;

                if box_x >= WIDTH {
                    continue;
                }

                boxes += pairs[box_x][box_y][span_width][span_height] as u64;
            }
        }
    }

    boxes
}

pub(crate) fn solve_part_1() -> u64 {
    const INPUT: &str = include_str!("./input.txt");
    const INPUT_LEN: usize = INPUT.len();
    // Quadratic formula or something, idk.
    const WIDTH: usize = ((1 + 4 * INPUT_LEN).isqrt() - 1) / 2;
    //3D array that represents each possible span. x, y, and span width
    let mut pairs = [[[false; WIDTH]; WIDTH]; WIDTH];
    let mut boxes = 0;
    for (y, line) in INPUT.lines().enumerate() {
        let mut span_beginnings = [false; WIDTH];
        for (x, char) in line.as_bytes().iter().enumerate() {
            if *char == b'#' {
                span_beginnings[x] = true;
            } else {
                continue;
            }

            let spans = span_beginnings[0..x]
                .into_iter()
                .enumerate()
                .filter(|(.., is_span)| **is_span);

            for (span_x, ..) in spans {
                let span_width = x - span_x;
                pairs[span_x][y][span_width] = true;
                if span_width > y {
                    continue;
                }
                let span_y = y - span_width;
                let is_box = pairs[span_x][span_y][span_width];
                boxes += is_box as u64;
            }
        }
    }

    boxes
}
