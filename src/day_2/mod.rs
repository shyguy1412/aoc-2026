// const order: &[u8] = &[b'r', b'o', b'y', b'g', b'b', b'v'];

pub(crate) fn solve_part_2() -> u64 {
    const INPUT: &[u8] = include_bytes!("./input.txt");
    let mut occurences = [0; 6];
    for char in INPUT {
        let i = char_to_num(*char);
        occurences[i as usize] += 1;
    }

    let mut distance = 0;
    for count in occurences {
        if count == 0 {
            //adding one now for non-occuring colors lets us remove a flat 5 later to adjust for changing between colors
            distance += 1
        } else {
            distance += count * 6
        }
    }
    distance -= 5; // moving from one color to the next is at most 5, so we lose 1 point for each time we switch

    //if there is exactly one color missing we lose another point of distance
    if occurences.into_iter().filter(|o| *o == 0).count() == 1 {
        distance -= 1
    }

    distance
}

pub(crate) fn solve_part_1() -> u64 {
    const INPUT: &[u8] = include_bytes!("./input.txt");
    let mut current = 0;
    let mut distance = 0;

    for char in INPUT {
        let next = char_to_num(*char);
        distance += distance_to_next(current, next);
        current = next;
    }

    return distance;
}

fn distance_to_next(current: u8, next: u8) -> u64 {
    if current < next {
        (next - current) as u64
    } else if current > next {
        (5 - current + next + 1) as u64
    } else {
        6
    }
}

fn char_to_num(char: u8) -> u8 {
    match char {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!("Puzzle Input should not contain any other chars"),
    }
}
