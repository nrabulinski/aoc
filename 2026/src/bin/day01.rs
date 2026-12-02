use aoc_lib::{aoc, color_eyre::eyre::Result, to_lines};

static INPUT: &str = include_str!("../../inputs/day01");

fn part1(input: &str) -> Result<usize> {
    let mut pop = [0usize; 1000];

    to_lines(input)
        .map(|line| line.parse::<usize>().unwrap())
        .for_each(|idx| pop[idx] += 1);

    let mut max = [(1000, 0); 3];

    for (i, v) in pop.into_iter().enumerate() {
        for n in 0..3 {
            if max[n].1 < v {
                for m in ((n + 1)..3).rev() {
                    max[m] = max[m - 1];
                }
                max[n] = (i, v);
                break;
            }
        }
    }

    Ok(max.into_iter().map(|(idx, _)| idx).product())
}

fn part2(input: &str) -> Result<usize> {
    let mut pop = [0usize; 1000];

    to_lines(input)
        .map(|line| line.parse::<usize>().unwrap())
        .for_each(|idx| pop[idx] += 1);

    let mut max = [(1000, usize::MAX); 3];

    for (i, v) in pop.into_iter().enumerate() {
        if v == 0 {
            continue;
        }
        for n in 0..3 {
            if max[n].1 > v {
                for m in ((n + 1)..3).rev() {
                    max[m] = max[m - 1];
                }
                max[n] = (i, v);
                break;
            }
        }
    }

    Ok(max.into_iter().map(|(idx, _)| idx).product())
}

#[allow(dead_code)]
static EX_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

aoc! {
    INPUT:
    part1 => (EX_INPUT) 186276,
    part2 => (EX_INPUT) 193050
}
