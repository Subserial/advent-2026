use std::collections::HashMap;

const LOOP: &str = "roygbv";

/*
    We condense instructions into distances by mapping the full
    space of travel. Since there are only 6 instructions, every
    step resolves by knowing the start and end instructions. We
    construct this map, then iterate over instructions, summing
    the result of looking up each start and end pair.
 */
pub fn run_one(data: &str) -> String {
    data.lines()
        .map(|line| {
            let distmap = LOOP
                .chars()
                .enumerate()
                .map(|(i, c)| {
                    LOOP.chars()
                        .enumerate()
                        .map(|(j, d)| {
                            if i < j {
                                ((c, d), j - i)
                            } else {
                                ((c, d), 6 - (i - j))
                            }
                        })
                        .collect::<Vec<_>>()
                })
                .flatten()
                .collect::<HashMap<_, _>>();
            line.chars()
                .into_iter()
                .fold((0, 'r'), |(acc, lastc), c| {
                    (acc + distmap.get(&(lastc, c)).unwrap(), c)
                })
                .0
                .to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

const LOOP_FROM_R: &str = "rvbgyo";

/*
    The solution is borrowed from an edge case seen in the last
    problem: a character is furthest from itself, so we arrange
    the characters in LOOP by distance from 'r'. Each character
    is furthest from the last, so sorting this way will produce
    a maximum sequence of differences. This sequence looks like
    a sequence of '6's and some limited number of '5's or less.
 */
pub fn run_two(data: &str) -> String {
    let sorted_lines = data
        .lines()
        .map(|line| {
            let mut arranged = line.chars().collect::<Vec<_>>();
            arranged.sort_by(|c, d| {
                LOOP_FROM_R
                    .find(*c)
                    .unwrap()
                    .cmp(&LOOP_FROM_R.find(*d).unwrap())
            });
            arranged.into_iter().collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");
    run_one(&sorted_lines)
}
