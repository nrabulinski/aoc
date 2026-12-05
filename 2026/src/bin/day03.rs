use aoc_lib::{aoc, color_eyre::eyre::Result, grid::Grid};

static INPUT: &str = include_str!("../../inputs/day03");

fn part1(input: &str) -> Result<i64> {
    let grid = Grid::for_str(input).unwrap();

    let max_square_side = grid.width().min(grid.height());

    let mut squares = 0;

    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let curr = grid.get_pos((x, y));
            if curr.is_none_or(|&v| v != b'#') {
                continue;
            }

            'outer: for sz in 1..max_square_side {
                let top_right = (x + sz, y);
                let bottom_left = (x, y + sz);
                let bottom_right = (x + sz, y + sz);

                for p in [top_right, bottom_left, bottom_right] {
                    match grid.get_pos(p) {
                        // No more squares, we're outside of the grid
                        None => break 'outer,
                        // Square potential
                        Some(b'#') => (),
                        // This is not a square, but there may be a bigger one
                        Some(_) => continue 'outer,
                    }
                }
                squares += 1;
            }
        }
    }

    Ok(squares)
}

fn part2(input: &str) -> Result<i64> {
    let grid = Grid::for_str(input).unwrap();

    let max_square_side = grid.width().min(grid.height());

    let possible_squares: Vec<_> = (1..max_square_side)
        .flat_map(|sz| {
            (0..sz).map(move |dy| {
                let top_right = (sz - dy, dy);
                let bottom_left = (-dy, sz - dy);
                let bottom_right = (sz - dy * 2, sz);
                [top_right, bottom_left, bottom_right]
            })
        })
        .collect();

    #[cfg(test)]
    println!("possible squares: {possible_squares:?}");

    let mut squares = 0;

    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let curr = grid.get_pos((x, y));
            if curr.is_none_or(|&v| v != b'#') {
                continue;
            }

            'outer: for diffs in possible_squares.iter() {
                for (dx, dy) in diffs {
                    match grid.get_pos((x + dx, y + dy)) {
                        Some(b'#') => (),
                        Some(_) | None => continue 'outer,
                    }
                }

                #[cfg(test)]
                {
                    println!("SQUARE FOUND:");
                    use std::collections::HashSet;
                    let points_to_draw: HashSet<_> = std::iter::once((x, y))
                        .chain(diffs.map(|(dx, dy)| (x + dx, y + dy)))
                        .collect();
                    let start = (x, y);
                    for y in 0..grid.height() {
                        for x in 0..grid.width() {
                            print!(
                                "{}",
                                if (x, y) == start {
                                    '*'
                                } else if points_to_draw.contains(&(x, y)) {
                                    '#'
                                } else {
                                    '.'
                                },
                            );
                        }
                        println!();
                    }
                    println!();
                }

                squares += 1;
            }
        }
    }

    Ok(squares)
}

#[allow(dead_code)]
static EX_INPUT: &str = "
#####
#####
#####
#####
#####
";

#[allow(dead_code)]
static EX_INPUT_2: &str = "
#######
#######
#######
#######
#######
#######
#######
";

aoc! {
    INPUT:
    part1 => (EX_INPUT) 30,
    part2 => (EX_INPUT_2) 196
}
