use std::collections::HashMap;

pub fn collect(data: &str) -> Vec<(u32, u32)> {
    data.lines()
        .map(|line| line.parse::<u32>().unwrap())
        .fold(HashMap::<u32, u32>::new(), |mut m, val| {
            match m.get_mut(&val) {
                Some(v) => {
                    *v += 1;
                }
                None => {
                    m.insert(val, 1);
                }
            };
            m
        })
        .into_iter()
        .collect::<Vec<(u32, u32)>>()
}

pub fn run_one(data: &str) -> String {
    let mut counts = collect(data);
    counts.sort_by(|left, right| right.1.cmp(&left.1));
    (counts[0].0 * counts[1].0 * counts[2].0).to_string()
}

pub fn run_two(data: &str) -> String {
    let mut counts = collect(data);
    counts.sort_by(|left, right| left.1.cmp(&right.1));
    (counts[0].0 * counts[1].0 * counts[2].0).to_string()
}
