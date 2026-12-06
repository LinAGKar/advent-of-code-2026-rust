use std::{collections::{HashSet, VecDeque}, io::Read};

fn build_grid(input: &str) -> Vec<Vec<usize>> {
    let mut grid = Vec::new();

    for line in input.lines() {
        let (a, bs) = line.split_once('-').unwrap();

        let a = a.parse::<usize>().unwrap();
        for b in bs.split(',') {
            let b = b.parse::<usize>().unwrap();

            let needed_size = std::cmp::max(a, b) + 1;
            if grid.len() < needed_size {
                grid.resize_with(needed_size, Vec::new);
            }

            grid[a].push(b);
            grid[b].push(a);
        }
    }

    grid
}

fn part_1(input: &str) -> usize {
    let grid = build_grid(input);

    let mut frontier = grid.iter().enumerate().filter_map(|(n, edges)| {
        if edges.len() == 2 {
            Some(n)
        } else {
            None
        }
    }).collect::<VecDeque<_>>();

    let mut seen = frontier.iter().copied().collect::<HashSet<_>>();
    let mut last_reached = usize::MAX;

    while let Some(at) = frontier.pop_front() {
        last_reached = at;
        for &next in &grid[at] {
            if !seen.contains(&next) {
                seen.insert(next);
                frontier.push_back(next);
            }
        }
    }

    last_reached
}

fn part_2(input: &str) -> String {
    let grid = build_grid(input);

    // Starting centerpoint
    const START: usize = 1;
    const REF: usize = 3;
    const TARGET: usize = 2026;
    const START_X: i32 = 47;
    const START_Y: i32 = 30;
    const REF_DX: i32 = 9;
    const REF_DY: i32 = 5;
    const REF_DX_NEG: i32 = -REF_DX;
    const REF_DY_NEG: i32 = -REF_DY;

    // Find surrounding positions, ordered so we circle around ID 1
    let mut starting_positions = vec![grid[START][0]];
    for _ in 1..=3 {
        starting_positions.push(grid[START][1..].iter().copied().find(|&neighbor| {
            !starting_positions.contains(&neighbor) && grid[neighbor].iter().any(|&connection| {
                connection != START && grid[starting_positions[starting_positions.len() - 1]].contains(&connection)
            })
        }).unwrap());
    }

    // Set positions for starting positions, with 1 at origo and the adjecent nodes going in different directions. The
    // ordering set above matters here, so we don't e.g. take two noded that are supposed to be in opposite directions
    // and set one of them to [1, 0] and the other to [0, 1]. We'll work out orientation of the coordinates later.
    let mut positions = vec![None; grid.len()];
    positions[START] = Some([0, 0]);
    positions[starting_positions[0]] = Some([1, 0]);
    positions[starting_positions[1]] = Some([0, 1]);
    positions[starting_positions[2]] = Some([-1, 0]);
    positions[starting_positions[3]] = Some([0, -1]);

    let mut frontier = starting_positions.clone();

    let mut ref_pos = None;
    let mut target_pos = None;
    let mut new_frontier = Vec::new();
    let mut came_from = vec![None; grid.len()];

    // BFS until we found node 3 (used as a reference for how to orient the coordinates) and node 2026
    while (ref_pos.is_none() || target_pos.is_none()) && !frontier.is_empty() {
        new_frontier.clear();

        // Find all the neighbors we haven't seen yet, and keep track of which node(s) we found them through
        for &at in &frontier {
            for &neighbor in &grid[at] {
                if positions[neighbor].is_none() {
                    if came_from[neighbor].is_none() {
                        new_frontier.push(neighbor);
                        came_from[neighbor] = Some(Vec::with_capacity(2));
                    }

                    came_from[neighbor].as_mut().unwrap().push(at);
                }
            }
        }

        // Figure out the coordinates for the newly found nodes
        for &at in &new_frontier {
            let at_came_from = came_from[at].as_ref().unwrap();
            if at_came_from.len() == 1 {
                // This was on the axis. How one more step away from [0, 0]
                let [prev_x, prev_y]: [i32; 2] = positions[at_came_from[0]].unwrap();
                positions[at] = Some([prev_x + prev_x.signum(), prev_y + prev_y.signum()]);
            } else if at_came_from.len() == 2 {
                // This was in one of the quadrants. It's on the same place on the x-axis as one of it's neighbors, and
                // the same place on the y-axis as the other neighbor. Since we're walking away from [0, 0], the one we
                // should take on each axis is gonna be the one farthest from 0.
                let mut new_pos = [0; 2];
                for (i, pos) in new_pos.iter_mut().enumerate() {
                    *pos = at_came_from
                        .iter()
                        .map(|&prev| positions[prev].unwrap()[i])
                        .max_by_key(|pos| pos.abs())
                        .unwrap();
                }

                positions[at] = Some(new_pos);
            }

            if at == REF {
                ref_pos = positions[at];
            } else if at == TARGET {
                target_pos = positions[at];
            }
        }

        std::mem::swap(&mut frontier, &mut new_frontier);
    }

    let [mut x, mut y] = target_pos.unwrap();

    // The coordinates of 3 relative to 1 should be [REF_X, REF_Y]. If it isn't we'll need to mirror and/or rotate the
    // coordinates fix them.
    [x, y] = match ref_pos {
        Some([REF_DX, REF_DY]) => [x, y],
        Some([REF_DY, REF_DX]) => [y, x],
        Some([REF_DX_NEG, REF_DY]) => [-x, y],
        Some([REF_DY_NEG, REF_DX]) => [-y, x],
        Some([REF_DX, REF_DY_NEG]) => [x, -y],
        Some([REF_DY, REF_DX_NEG]) => [y, -x],
        Some([REF_DX_NEG, REF_DY_NEG]) => [-x, -y],
        Some([REF_DY_NEG, REF_DX_NEG]) => [-y, -x],
        _ => panic!(),
    };

    format!("{},{}", x + START_X, y + START_Y)
}

fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();

    let start_time = std::time::Instant::now();
    let result = part_1(&input);
    println!("Part 1 time: {:?}", std::time::Instant::now() - start_time);
    println!("Part 1 result: {}", result);

    let start_time = std::time::Instant::now();
    let result = part_2(&input);
    println!("Part 2 time: {:?}", std::time::Instant::now() - start_time);
    println!("Part 2 result: {}", result);
}
