use aoc_lib::{aoc, color_eyre::eyre::Result};

static INPUT: &str = include_str!("../../inputs/day02");

macro_rules! const_for {
    ($i:ident, $from:expr => $to:expr; $block:block) => {{
        let mut $i = $from;
        loop {
            if $i >= $to { break; }
            $block
            $i += 1;
        }
    }};
}

const PATTERN: &[u8] = b"roygbv";
const DIST_COUNT: usize = PATTERN.len() * PATTERN.len();
const DISTANCES: [((u8, u8), usize); DIST_COUNT] = {
    let mut res = [((0, 0), 0); DIST_COUNT];

    const_for!(i, 0 => PATTERN.len(); {
        let a = PATTERN[i];
        const_for!(j, 0 => PATTERN.len(); {
            let b = PATTERN[j];

            let idx = i * PATTERN.len() + j;
            let dist = if i >= j {
                PATTERN.len() - (i - j)
            } else {
                j - i
            };

            res[idx] = ((a, b), dist);
        })
    });

    res
};

fn get_dist(from: &u8, to: &u8) -> usize {
    DISTANCES
        .iter()
        .find(|((a, b), _)| a == from && b == to)
        .map_or(0, |(_, d)| *d)
}

fn get_idx(pos: &u8) -> usize {
    PATTERN.iter().position(|x| x == pos).unwrap()
}

fn part1(input: &str) -> Result<usize> {
    let res = input
        .as_bytes()
        .iter()
        .scan(b'r', |from, to| {
            let d = get_dist(from, to);
            *from = *to;
            Some(d)
        })
        .sum();

    Ok(res)
}

fn part2(input: &str) -> Result<usize> {
    let input = input.trim();

    let mut pop = [0; PATTERN.len()];

    for pos in input.as_bytes() {
        pop[get_idx(pos)] += 1;
    }

    let mut res = 0;
    let mut pos = b'r';

    for _ in 0..input.len() {
        let ((_, to), d) = DISTANCES
            .iter()
            .filter(|((from, to), _)| from == &pos && pop[get_idx(to)] > 0)
            .max_by_key(|(_, d)| d)
            .unwrap();
        res += d;
        pos = *to;
        pop[get_idx(to)] -= 1;
    }

    Ok(res)
}

#[allow(dead_code)]
static EX_INPUT: &str = "obbvb";

#[allow(dead_code)]
static EX_INPUT_2: &str = "roygbvroygbvroygbv";

aoc! {
    INPUT:
    part1 => (EX_INPUT) 16,
    part2 => (EX_INPUT_2) 103
}
