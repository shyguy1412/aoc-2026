#[derive(Debug, Clone, Copy)]
struct ID((usize, u16));

impl PartialEq for ID {
    fn eq(&self, other: &Self) -> bool {
        self.0.1 == other.0.1
    }
}

impl Eq for ID {}

impl PartialOrd for ID {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.0.1.cmp(&other.0.1))
    }
}

impl Ord for ID {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.1.cmp(&other.0.1)
    }
}

fn create_id_count_list() -> Box<[ID]> {
    const INPUT: &str = include_str!("./input.txt");
    let mut id_map = [0_u16; 1000];
    for line in INPUT.lines() {
        let id = usize::from_str_radix(line, 10).expect("All lines should be numbers");
        id_map[id] += 1;
    }
    let mut ids = id_map
        .into_iter()
        .enumerate()
        .filter(|(.., count)| *count != 0)
        .map(ID)
        .collect::<Vec<_>>()
        .into_boxed_slice();
    ids.sort();
    ids
}

pub(crate) fn solve_part_2() -> u64 {
    let ids = create_id_count_list();
    let result = ids[0..3].iter().fold(1, |p, ID((id, ..))| p * id);
    result as u64
}

pub(crate) fn solve_part_1() -> u64 {
    let ids = create_id_count_list();
    let result = ids[ids.len() - 3..ids.len()]
        .iter()
        .fold(1, |p, ID((id, ..))| p * id);

    result as u64
}
