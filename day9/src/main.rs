use std::{collections::HashMap, io::Read};

#[derive(Debug, Clone, Copy)]
enum Tile{
    Connection(u8),
    Unknown,
    Obstruction,
}

impl Tile {
    fn obstructed_in_direction(&self, direction: u8) -> bool {
        if let Self::Connection(directions) = self {
            directions & direction == 0
        } else if let Self::Obstruction = self {
            true
        } else {
            false
        }
    }

    fn connected_in_direction(&self, direction: u8) -> bool {
        if let Self::Connection(directions) = self {
            directions & direction != 0
        } else {
            false
        }
    }
}

fn count_cost(map: &Vec<Vec<Tile>>) -> usize {
    map.into_iter().enumerate().skip(1).flat_map(|(y, row)| {
        row.into_iter().enumerate().skip(1).map(move |(x, tile)| {
            (match tile {
                Tile::Obstruction | Tile::Unknown => 0,
                Tile::Connection(0b1010) => 2,
                Tile::Connection(0b0101) => 3,
                Tile::Connection(0b0110) => 5,
                Tile::Connection(0b0011) => 7,
                Tile::Connection(0b1100) => 11,
                Tile::Connection(0b1001) => 13,
                Tile::Connection(_) => panic!(),
            }) * (y + (x - 1) * 1000)
        })
    }).sum()
}

fn part_1(input: &str) -> usize {
    let mut to_check = Vec::new();
    let width = input.lines().next().unwrap().chars().count();

    fn check_surrounding(to_check: &mut Vec<[usize; 2]>, y: usize, x: usize) {
        to_check.push([y - 1, x]);
        to_check.push([y, x + 1]);
        to_check.push([y + 1, x]);
        to_check.push([y, x - 1]);
    }

    let mut map = [vec![Tile::Obstruction; width + 2]].into_iter().chain(input.lines().enumerate().map(|(y, line)| {
        [Tile::Obstruction].into_iter().chain(line.chars().enumerate().map(|(x, c)| {
            let tile = match c {
                '|' => Tile::Connection(0b1010),
                '-' => Tile::Connection(0b0101),
                'F' => Tile::Connection(0b0110),
                '7' => Tile::Connection(0b0011),
                'L' => Tile::Connection(0b1100),
                'J' => Tile::Connection(0b1001),
                '#' => Tile::Obstruction,
                '.' => Tile::Unknown,
                _ => panic!(),
            };

            if !matches!(tile, Tile::Unknown) {
                check_surrounding(&mut to_check, y + 1, x + 1);
            }

            tile
        })).chain([Tile::Obstruction]).collect::<Vec<_>>()
    })).chain([vec![Tile::Obstruction; width + 2]]).collect::<Vec<_>>();

    while let Some([y, x]) = to_check.pop() {
        if !matches!(map[y][x], Tile::Unknown) {
            continue;
        }

        for (connected, obstructed) in [
            ([(0b1000, y - 1, x), (0b0100, y, x + 1)], [(0b0010, y + 1, x), (0b0001, y, x - 1)]),
            ([(0b1000, y - 1, x), (0b0010, y + 1, x)], [(0b0100, y, x + 1), (0b0001, y, x - 1)]),
            ([(0b1000, y - 1, x), (0b0001, y, x - 1)], [(0b0100, y, x + 1), (0b0010, y + 1, x)]),
            ([(0b0100, y, x + 1), (0b0010, y + 1, x)], [(0b1000, y - 1, x), (0b0001, y, x - 1)]),
            ([(0b0100, y, x + 1), (0b0001, y, x - 1)], [(0b1000, y - 1, x), (0b0010, y + 1, x)]),
            ([(0b0010, y + 1, x), (0b0001, y, x - 1)], [(0b1000, y - 1, x), (0b0100, y, x + 1)]),
        ] {
            if connected.iter().all(|&(dir, y, x)| {
                let rev_dir = (dir >> 2) | ((dir & 0b11) << 2);
                map[y][x].connected_in_direction(rev_dir)
            }) || obstructed.iter().all(|&(dir, y, x)| {
                let rev_dir = (dir >> 2) | ((dir & 0b11) << 2);
                map[y][x].obstructed_in_direction(rev_dir)
            }) {
                map[y][x] = Tile::Connection(connected.iter().fold(0, |acc, &(dir, _, _)| acc | dir));
                check_surrounding(&mut to_check, y, x);
            }
        }
    }

    count_cost(&map)
}

fn walk_circuit(
    map: &Vec<Vec<Tile>>,
    visited: &mut Vec<Vec<bool>>,
    mut y: usize,
    mut x: usize,
    mut direction: u8,
) -> ([usize; 2], u8) {
    loop {
        visited[y][x] = true;

        [y, x] = match direction {
            0b1000 => [y - 1, x],
            0b0100 => [y, x + 1],
            0b0010 => [y + 1, x],
            0b0001 => [y, x - 1],
            _ => panic!(),
        };

        if let Tile::Connection(directions) = map[y][x] {
            direction = directions & !((direction & 0b11) << 2 | (direction >> 2));
        } else {
            break;
        }
    }

    ([y, x], (direction & 0b11) << 2 | (direction >> 2))
}

fn part_2(input: &str) -> usize {
    let mut to_check = Vec::new();
    let width = input.lines().next().unwrap().chars().count();

    fn check_surrounding(to_check: &mut Vec<[usize; 2]>, y: usize, x: usize) {
        to_check.push([y - 1, x]);
        to_check.push([y, x + 1]);
        to_check.push([y + 1, x]);
        to_check.push([y, x - 1]);
    }

    let mut map = [vec![Tile::Obstruction; width + 2]].into_iter().chain(input.lines().enumerate().map(|(y, line)| {
        [Tile::Obstruction].into_iter().chain(line.chars().enumerate().map(|(x, c)| {
            let tile = match c {
                '|' => Tile::Connection(0b1010),
                '-' => Tile::Connection(0b0101),
                'F' => Tile::Connection(0b0110),
                '7' => Tile::Connection(0b0011),
                'L' => Tile::Connection(0b1100),
                'J' => Tile::Connection(0b1001),
                '#' => Tile::Obstruction,
                '.' => Tile::Unknown,
                _ => panic!(),
            };

            if !matches!(tile, Tile::Unknown) {
                check_surrounding(&mut to_check, y + 1, x + 1);
            }

            tile
        })).chain([Tile::Obstruction]).collect::<Vec<_>>()
    })).chain([vec![Tile::Obstruction; width + 2]]).collect::<Vec<_>>();

    let mut visited = vec![vec![false; map[0].len()]; map.len()];
    let mut circuits = HashMap::new();

    for (y, row) in map.iter().enumerate() {
        for (x, &tile) in row.iter().enumerate() {
            if let Tile::Connection(directions) = tile && !visited[y][x] {
                let mut ends =
                    [0b1000, 0b0100, 0b0010, 0b0001].into_iter().filter_map(|direction| if directions & direction != 0 {
                    Some(walk_circuit(&map, &mut visited, y, x, direction))
                } else {
                    None
                });

                let end_a = ends.next().unwrap();
                let end_b = ends.next().unwrap();
                circuits.insert(end_a, end_b);
                circuits.insert(end_b, end_a);
            }
        }
    }

    let mut count_as_obstructed = Vec::new();

    while let Some([y, x]) = to_check.pop() {
        if !matches!(map[y][x], Tile::Unknown) {
            continue;
        }

        for (connected, obstructed) in [
            ([(0b1000, y - 1, x), (0b0100, y, x + 1)], [(0b0010, y + 1, x), (0b0001, y, x - 1)]),
            ([(0b1000, y - 1, x), (0b0010, y + 1, x)], [(0b0100, y, x + 1), (0b0001, y, x - 1)]),
            ([(0b1000, y - 1, x), (0b0001, y, x - 1)], [(0b0100, y, x + 1), (0b0010, y + 1, x)]),
            ([(0b0100, y, x + 1), (0b0010, y + 1, x)], [(0b1000, y - 1, x), (0b0001, y, x - 1)]),
            ([(0b0100, y, x + 1), (0b0001, y, x - 1)], [(0b1000, y - 1, x), (0b0010, y + 1, x)]),
            ([(0b0010, y + 1, x), (0b0001, y, x - 1)], [(0b1000, y - 1, x), (0b0100, y, x + 1)]),
        ] {
            count_as_obstructed.clear();

            if circuits.len() > 2 {
                for (dir, _, _) in connected {
                    if let Some(&([y, x], _)) = circuits.get(&([y, x], dir)) {
                        count_as_obstructed.push([y, x]);
                    }
                }
            }

            if connected.iter().all(|&(dir, y, x)| {
                let rev_dir = (dir >> 2) | ((dir & 0b11) << 2);
                map[y][x].connected_in_direction(rev_dir)
            }) || obstructed.iter().all(|&(dir, y, x)| {
                let rev_dir = (dir >> 2) | ((dir & 0b11) << 2);
                count_as_obstructed.contains(&[y, x]) || map[y][x].obstructed_in_direction(rev_dir)
            }) {
                let dir_1 = connected[0].0;
                let dir_2 = connected[1].0;
                map[y][x] = Tile::Connection(dir_1 | dir_2);
                let this_end_1 = ([y, x], dir_1);
                let this_end_2 = ([y, x], dir_2);
                let other_end_1 = circuits.get(&this_end_1).copied();
                let other_end_2 = circuits.get(&this_end_2).copied();

                if let (Some(other_end_1), Some(other_end_2)) = (other_end_1, other_end_2) {
                    circuits.remove(&this_end_1);
                    circuits.remove(&this_end_2);
                    circuits.insert(other_end_1, other_end_2);
                    circuits.insert(other_end_2, other_end_1);
                    to_check.push(other_end_1.0);
                    to_check.push(other_end_2.0);
                } else if let Some(other_end_1) = other_end_1 {
                    circuits.remove(&this_end_1);
                    let new_end = ([connected[1].1, connected[1].2], (dir_2 >> 2) | ((dir_2 & 0b11) << 2));
                    circuits.insert(other_end_1, new_end);
                    circuits.insert(new_end, other_end_1);
                    to_check.push(other_end_1.0);
                } else if let Some(other_end_2) = other_end_2 {
                    circuits.remove(&this_end_2);
                    let new_end = ([connected[0].1, connected[0].2], (dir_1 >> 2) | ((dir_1 & 0b11) << 2));
                    circuits.insert(other_end_2, new_end);
                    circuits.insert(new_end, other_end_2);
                    to_check.push(other_end_2.0);
                } else {
                    let new_end_1 = ([connected[0].1, connected[0].2], (dir_1 >> 2) | ((dir_1 & 0b11) << 2));
                    let new_end_2 = ([connected[1].1, connected[1].2], (dir_2 >> 2) | ((dir_2 & 0b11) << 2));
                    circuits.insert(new_end_1, new_end_2);
                    circuits.insert(new_end_2, new_end_1);
                }

                check_surrounding(&mut to_check, y, x);
            }
        }
    }

    count_cost(&map)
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
