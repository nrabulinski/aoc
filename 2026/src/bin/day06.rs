use std::{collections::HashMap, fmt::Display};

use aoc_lib::{
    algo::dijkstra,
    aoc,
    color_eyre::eyre::Result,
    grid::{Point, PointExt},
    to_lines,
};

static INPUT: &str = include_str!("../../inputs/day06");

fn parse(input: &str) -> HashMap<i64, Vec<i64>> {
    let mut map: HashMap<i64, Vec<i64>> = HashMap::new();

    for line in to_lines(input) {
        let (from, to) = line.split_once('-').unwrap();
        let from = from.parse().unwrap();
        let mut to: Vec<_> = to.split(',').map(|to| to.parse().unwrap()).collect();

        for &to in &to {
            map.entry(to).or_default().push(from);
        }

        map.entry(from).or_default().append(&mut to);
    }

    map
}

fn part1(input: &str) -> Result<i64> {
    let map = parse(input);

    let cell = map
        .keys()
        .min_by_key(|&&cell| {
            let (dist, _) = dijkstra(cell, |other| {
                map.get(other).unwrap().iter().map(|&neigh| (neigh, 1))
            });
            dist.into_values().max()
        })
        .unwrap();

    Ok(*cell)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Vec2 {
    x: i64,
    y: i64,
}

impl Display for Vec2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

impl PartialEq<Point> for Vec2 {
    fn eq(&self, other: &Point) -> bool {
        self.x == other.0 && self.y == other.1
    }
}

#[cfg(not(test))]
const PRESET_POINTS: [(i64, Point); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
#[cfg(test)]
const PRESET_POINTS: [(i64, Point); 3] = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];

#[cfg(not(test))]
const CELL_TO_FIND: i64 = 2026;
#[cfg(test)]
const CELL_TO_FIND: i64 = 7;

fn fill_coords(
    coords: &mut HashMap<i64, Point>,
    path: &HashMap<i64, i64>,
    direction: (i64, i64),
    current: i64,
    pos: (i64, i64),
) -> Vec<i64> {
    fn inner(
        path_in_order: &mut Vec<i64>,
        coords: &mut HashMap<i64, Point>,
        path: &HashMap<i64, i64>,
        direction: (i64, i64),
        current: i64,
        pos: (i64, i64),
    ) {
        path_in_order.push(current);
        let Some(&next) = path.get(&current) else {
            unreachable!()
        };
        if coords.contains_key(&next) {
            return;
        }
        let next_pos = pos.add(&direction);
        coords.insert(next, next_pos);
        inner(path_in_order, coords, path, direction, next, next_pos)
    }

    let mut res = Vec::new();
    inner(&mut res, coords, path, direction, current, pos);
    res
}

// We need to find the orientation of the board.
// Before we can do that, we need some way to anchor the board.
// One way of doing that is to find all of the corners, which will be the only 4 cells with
// exactly 2 neighbors.
//
// Now onto actually placing the neighbors.
// We take the first preset point, and the first corner we have in the map.
// From there, there's a couple of possibilities we have to test:
//
// The corner can be any one of:
// - top left
// - top right
// - bottom left
// - bottom right
//
// The distance can be:
// - a straight horizontal line
// - a straight vertical line
// - bend at any point along the distance
//
// Most of those can be trivially discarded, but there can be a situation
// where it's not immediately obvious that a setup is impossible,
// so we just test every possibility,
// and see if it makes sense for the rest of the preset points.
//
// This is easier said than done, because we still somehow need to associate ID <-> coordinate.
// We do it by filling in the coordinates of the edges
// (which is trivial once we know what the corners are and where they are).
// Then, since we know what the edge is, we find the shortest path between each cell in
// top and bottom edge in the same column, and that's our column to fill.
fn part2(input: &str) -> Result<Vec2> {
    let map = parse(input);

    let get_neighbors = |other: &i64| map.get(other).unwrap().iter().map(|&neigh| (neigh, 1));

    let corners: Vec<_> = map
        .iter()
        .filter_map(|(&cell, neigh)| (neigh.len() == 2).then_some(cell))
        .collect();
    let (dist_to_corner, path_to_corner) = dijkstra(corners[0], get_neighbors);
    let opposite = corners[1..]
        .iter()
        .max_by_key(|&cell| dist_to_corner.get(cell).unwrap())
        .copied()
        .unwrap();
    let &side_length = dist_to_corner
        .get(corners[1..].iter().find(|&&cell| cell != opposite).unwrap())
        .unwrap();
    let (dist_to_opposite_corner, path_to_opposite_corner) = dijkstra(opposite, get_neighbors);

    debug_assert_eq!(corners.len(), 4);

    let (base, base_pos) = PRESET_POINTS[0];
    let (dist, _) = dijkstra(base, get_neighbors);

    // the variables inside the loop are named as if the corner[0] is top left,
    // so top right means top right, except if corner[0] is bottom left then it's
    // bottom right, etc.
    let &top_left_d = dist.get(&corners[0]).unwrap();
    for (ddx, ddy) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
        'outer: for dx in 0..=top_left_d {
            let dy = top_left_d - dx;

            let potential_pos = (base_pos.0 + dx * ddx, base_pos.1 + dy * ddy);
            for (_, p) in PRESET_POINTS {
                let dist_x = potential_pos.0 - p.0;
                let dist_y = potential_pos.1 - p.1;
                if dist_x != 0 && dist_x.signum() != ddx || dist_y != 0 && dist_y.signum() != ddy {
                    continue 'outer;
                }
            }

            let top_right = (potential_pos.0 + -(side_length * ddx), potential_pos.1);
            for (_, p) in PRESET_POINTS {
                let dist_x = top_right.0 - p.0;
                let dist_y = top_right.1 - p.1;
                if dist_x != 0 && dist_x.signum() == ddx || dist_y != 0 && dist_y.signum() != ddy {
                    continue 'outer;
                }
            }

            let bottom_left = (potential_pos.0, potential_pos.1 + -(side_length * ddy));
            for (_, p) in PRESET_POINTS {
                let dist_x = bottom_left.0 - p.0;
                let dist_y = bottom_left.1 - p.1;
                if dist_x != 0 && dist_x.signum() != ddx || dist_y != 0 && dist_y.signum() == ddy {
                    continue 'outer;
                }
            }

            let bottom_right = (top_right.0, bottom_left.1);
            for (id, p) in PRESET_POINTS {
                let d_expected = p.0.abs_diff(bottom_right.0) + p.1.abs_diff(bottom_right.1);
                let &d_actual = dist_to_opposite_corner.get(&id).unwrap();
                if d_expected != d_actual as u64 {
                    continue 'outer;
                }
            }

            let Some(top_right_id) = corners[1..]
                .iter()
                .copied()
                .filter(|&cell| cell != opposite)
                .find(|cell| {
                    let (d, _) = dijkstra(*cell, get_neighbors);
                    PRESET_POINTS.iter().all(|(id, p)| {
                        let d_expected = p.0.abs_diff(top_right.0) + p.1.abs_diff(top_right.1);
                        let &d_actual = d.get(id).unwrap();
                        d_expected == d_actual as u64
                    })
                })
            else {
                continue 'outer;
            };

            let bottom_left_id = corners[1..]
                .iter()
                .copied()
                .find(|&cell| cell != opposite && cell != top_right_id)
                .unwrap();

            // sanity check
            let (d, _) = dijkstra(bottom_left_id, get_neighbors);
            for (id, p) in PRESET_POINTS {
                let d_expected = p.0.abs_diff(bottom_left.0) + p.1.abs_diff(bottom_left.1);
                let &d_actual = d.get(&id).unwrap();
                if d_expected != d_actual as u64 {
                    continue 'outer;
                }
            }

            let mut coords: HashMap<i64, (i64, i64)> = HashMap::new();
            coords.insert(corners[0], potential_pos);
            coords.insert(opposite, bottom_right);
            coords.insert(top_right_id, top_right);
            coords.insert(bottom_left_id, bottom_left);

            let top_edge = fill_coords(
                &mut coords,
                &path_to_corner,
                (ddx, 0),
                top_right_id,
                top_right,
            );
            let left_edge = fill_coords(
                &mut coords,
                &path_to_corner,
                (0, ddy),
                bottom_left_id,
                bottom_left,
            );
            let bottom_edge = fill_coords(
                &mut coords,
                &path_to_opposite_corner,
                (-ddx, 0),
                bottom_left_id,
                bottom_left,
            );
            let right_edge = fill_coords(
                &mut coords,
                &path_to_opposite_corner,
                (0, -ddy),
                top_right_id,
                top_right,
            );

            // sanity check number 2
            for path in [&top_edge, &left_edge, &bottom_edge, &right_edge] {
                assert_eq!(path.len(), side_length as usize);
            }

            for (&bottom, &top) in bottom_edge[1..].iter().rev().zip(top_edge[1..].iter()) {
                let (d, path) = dijkstra(bottom, get_neighbors);
                let &len = d.get(&top).unwrap();
                assert_eq!(len, side_length);
                let &starting_pos = coords.get(&top).unwrap();
                fill_coords(&mut coords, &path, (0, -ddy), top, starting_pos);
            }

            // sanity check number 3
            for (id, expected) in PRESET_POINTS {
                let &actual = coords.get(&id).unwrap();
                assert_eq!(expected, actual);
            }

            let result = coords.get(&CELL_TO_FIND).unwrap();
            return Ok(Vec2 {
                x: result.0,
                y: result.1,
            });
        }
    }

    unreachable!()
}

#[allow(dead_code)]
static EX_INPUT: &str = "
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

aoc! {
    INPUT:
    part1 => (EX_INPUT) 6,
    part2 => (EX_INPUT) (12, 22)
}
