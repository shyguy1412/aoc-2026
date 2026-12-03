use std::collections::HashSet;

pub(crate) fn solve_part_2() -> u64 {
    const INPUT: &str = include_str!("./input.txt");
    const INPUT_LEN: usize = INPUT.len();
    // Quadratic formula or something, idk.
    const WIDTH: u8 = (((1 + 4 * INPUT_LEN).isqrt() - 1) / 2) as u8;
    //4D array that represents each possible span. x, y, span down, span right
    let mut pairs = HashSet::<(u8, u8, u8, u8)>::new();

    let mut boxes = 0;
    // let mut span_beginnings = [[false; WIDTH]; WIDTH];
    let mut span_beginnings = HashSet::<(u8, u8)>::new();
    for (y, line) in INPUT.lines().enumerate().map(|(a, b)| (a as u8, b)) {
        for (x, char) in line
            .as_bytes()
            .iter()
            .enumerate()
            .map(|(a, b)| (a as u8, b))
        {
            if *char == b'#' {
                // span_beginnings[x][y] = true;
                span_beginnings.insert((x, y));
            } else {
                continue;
            }

            let spans = span_beginnings
                .iter()
                .filter(|(span_x, span_y)| *span_x < x && *span_y <= y);
            // .collect::<Vec<_>>();

            for (span_x, span_y) in spans {
                let span_width = x - span_x;
                let span_height = y - span_y;
                if span_height + span_width >= WIDTH {
                    continue;
                }
                // println!(
                //     "SPAN DETECTED: FROM ({}, {}) TO ({}, {}) WITH W={} H={}",
                //     span_x, span_y, x, y, span_width, span_height
                // );
                pairs.insert((*span_x, *span_y, span_width, span_height));

                let box_x = span_x + span_height;
                let box_y = span_y.wrapping_sub(span_width);
                if box_x > WIDTH || box_y > WIDTH {
                    continue;
                }

                boxes += pairs.contains(&(box_x, box_y, span_width, span_height)) as u64;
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
    // let mut pairs = [[[false; WIDTH]; WIDTH]; WIDTH];
    let mut pairs = HashSet::<(u8, u8, u8)>::new();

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
                // pairs[span_x][y][span_width] = true;
                pairs.insert((span_x as u8, x as u8, span_width as u8));
                if span_width > y {
                    continue;
                }
                let span_y = y - span_width;
                // let is_box = pairs[span_x][span_y][span_width];
                let is_box = pairs.contains(&(span_x as u8, span_y as u8, span_width as u8));
                boxes += is_box as u64;
            }
        }
    }

    boxes
}
