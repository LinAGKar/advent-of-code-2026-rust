use std::{cmp::Reverse, collections::{BinaryHeap, HashMap, HashSet}, io::Read};

enum Tile {
    Robot,
    Path,
    Crystal,
    Shelter,
}

fn part_1(input: &str) -> u64 {
    input.split("\n\n").map(|region| {
        let mut robots = Vec::new();

        let map = region.lines().enumerate().map(|(y, line)| {
            line.chars().enumerate().map(|(x, c)|
                match c {
                    '@' => {
                        robots.push([y, x]);
                        Tile::Robot
                    }
                    '.' => Tile::Path,
                    '#' => Tile::Crystal,
                    'S' => Tile::Shelter,
                    _ => panic!(),
                }
            ).collect::<Vec<_>>()
        }).collect::<Vec<_>>();

        robots.iter().map(|&robot| {
            let mut frontier = vec![robot];
            let mut new_frontier = Vec::new();
            let mut taken = frontier.iter().copied().collect::<HashSet<_>>();

            for step in 1.. {
                new_frontier.clear();

                for &[y, x] in &frontier {
                    for [y, x] in [
                        [y + 1, x],
                        [y - 1, x],
                        [y, x + 1],
                        [y, x - 1],
                    ] {
                        if matches!(map[y][x], Tile::Shelter) {
                            return step;
                        }

                        if taken.contains(&[y, x]) || !matches!(map[y][x], Tile::Path) {
                            continue;
                        }

                        taken.insert([y, x]);
                        new_frontier.push([y, x]);
                    }
                }

                std::mem::swap(&mut frontier, &mut new_frontier);
            }

            panic!()
        }).sum::<u64>()
    }).product()
}

fn part_2(input: &str) -> u64 {
    input.split("\n\n").map(|region| {
        let mut robots = Vec::new();
        let mut shelters = Vec::new();

        let map = region.lines().enumerate().map(|(y, line)| {
            line.chars().enumerate().map(|(x, c)|
                match c {
                    '@' => {
                        robots.push([y, x]);
                        Tile::Robot
                    }
                    '.' => Tile::Path,
                    '#' => Tile::Crystal,
                    'S' => {
                        shelters.push([y, x]);
                        Tile::Shelter
                    },
                    _ => panic!(),
                }
            ).collect::<Vec<_>>()
        }).collect::<Vec<_>>();

        let mut shelter_distances = vec![vec![u64::MAX; map[0].len()]; map.len()];

        for shelter in shelters {
            let mut frontier = vec![shelter];
            let mut new_frontier = Vec::new();
            let mut taken = frontier.iter().copied().collect::<HashSet<_>>();
            let mut step = 0;

            while !frontier.is_empty() {
                new_frontier.clear();

                for &[y, x] in &frontier {
                    shelter_distances[y][x] = step;

                    for [y, x] in [
                        [y + 1, x],
                        [y - 1, x],
                        [y, x + 1],
                        [y, x - 1],
                    ] {
                        if taken.contains(&[y, x]) || !matches!(map[y][x], Tile::Path | Tile::Robot) {
                            continue;
                        }

                        taken.insert([y, x]);
                        new_frontier.push([y, x]);
                    }
                }

                step += 1;
                std::mem::swap(&mut frontier, &mut new_frontier);
            }
        }

        let y_bits = (map.len() - 3).bit_width();
        let x_bits = (map[0].len() - 3).bit_width();
        let robot_bits = y_bits + x_bits;
        let x_mask = (0..x_bits).fold(0u128, |acc, i| acc | (1 << i));
        let robot_mask = (0..robot_bits).fold(0u128, |acc, i| acc | (1 << i));

        let serialize = |robots: &Vec<[usize; 2]>| {
            robots.iter().enumerate().fold(0, |acc, (i, &[y, x])|
                acc | (((((y - 1) as u128) << x_bits) | (x - 1) as u128) << (robot_bits * i as u32))
            )
        };

        let deserialize = |val: u128, dst: &mut Vec<[usize; 2]>| {
            dst.extend((0..robots.len()).map(|i| {
                let pos = (val >> (robot_bits * i as u32)) & robot_mask;
                [(pos >> x_bits) as usize + 1, (pos & x_mask) as usize + 1]
            }))
        };

        let h = |robots: &Vec<[usize; 2]>|
            robots.iter().map(|&[y, x]| shelter_distances[y][x]).max().unwrap();

        let start_f_score = h(&robots);

        let start = serialize(&robots);

        let mut open_set = [(Reverse(start_f_score), start)].into_iter().collect::<BinaryHeap<_>>();
        let mut g_scores = HashMap::new();
        g_scores.insert(start, 0);
        let mut f_scores = HashMap::new();
        f_scores.insert(start, start_f_score);

        let mut current_robots = Vec::new();

        while let Some((Reverse(f_score), pos)) = open_set.pop() {
            if f_scores[&pos] < f_score {
                continue;
            }

            current_robots.clear();
            deserialize(pos, &mut current_robots);

            if current_robots.iter().all(|&[y, x]| matches!(map[y][x], Tile::Shelter)) {
                return f_score;
            }

            let g_score = g_scores[&pos];

            for f in [
                (|&[y, x]: &[usize; 2]| [y + 1, x]),
                (|&[y, x]: &[usize; 2]| [y - 1, x]),
                (|&[y, x]: &[usize; 2]| [y, x + 1]),
                (|&[y, x]: &[usize; 2]| [y, x - 1]),
            ] {
                let mut new_robots = current_robots.iter().map(f).collect::<Vec<_>>();

                for (new_robot, &old_robot) in new_robots.iter_mut().zip(&current_robots) {
                    let &mut [y, x] = new_robot;

                    if matches!(map[y][x], Tile::Crystal) {
                        *new_robot = old_robot;
                    }
                }

                let tentative_g_score = g_score + 1;
                let new_val = serialize(&new_robots);

                if tentative_g_score < g_scores.get(&new_val).copied().unwrap_or(u64::MAX) {
                    g_scores.insert(new_val, tentative_g_score);
                    let f_score = tentative_g_score + h(&new_robots);
                    f_scores.insert(new_val, f_score);
                    open_set.push((Reverse(f_score), new_val));
                }
            }
        }

        panic!()
    }).product()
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
