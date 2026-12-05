use aoc_lib::{aoc, color_eyre::eyre::Result, to_lines};

static INPUT: &str = include_str!("../../inputs/day04");

fn optimize_line(line: &str) -> usize {
    let line = line.as_bytes();
    (1..line.len())
        .find(|&len| {
            let (pat, rest) = line.split_at(len);
            let mut chunks = rest.chunks_exact(len);
            let Some(pat) = chunks.try_fold(pat.to_vec(), |mut pat, curr| {
                for (p, c) in pat.iter_mut().zip(curr) {
                    if *c == b'?' {
                        continue;
                    } else if *p == b'?' {
                        *p = *c;
                    } else if *p != *c {
                        return None;
                    }
                }
                Some(pat)
            }) else {
                return false;
            };
            chunks
                .remainder()
                .iter()
                .zip(pat)
                .all(|(&expected, pattern)| match (expected, pattern) {
                    (b'?', _) | (_, b'?') => true,
                    (a, b) => a == b,
                })
        })
        .unwrap_or(line.len())
}

fn part1(input: &str) -> Result<usize> {
    let res = to_lines(input).map(optimize_line).sum();
    Ok(res)
}

fn part2(input: &str) -> Result<usize> {
    let input: String = to_lines(input).collect();
    Ok(optimize_line(&input))
}

#[allow(dead_code)]
static EX_INPUT: &str = "
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

#[allow(dead_code)]
static EX_INPUT_2: &str = "
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

aoc! {
    INPUT:
    part1 => (EX_INPUT) 16,
    part2 => (EX_INPUT_2) 16
}
