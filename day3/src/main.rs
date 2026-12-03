use std::io::Read;

fn part_1(input: &str) -> usize {
    let grid = input.lines().map(|line| line.chars().map(|c| c == '#').collect::<Vec<_>>()).collect::<Vec<_>>();

    grid.iter().enumerate().flat_map(|(y, row)| {
        let grid = &grid;
        row.iter().enumerate().map(move |(x, &tile)| {
            if tile {
                (1..std::cmp::min(row.len() - x, grid.len() - y)).filter(|&i|{
                    [
                        [x + i, y],
                        [x, y + i],
                        [x + i, y + i],
                    ].into_iter().all(|[other_x, other_y]| grid[other_y][other_x])
                }).count()
            } else {
                0
            }
        })
    }).sum()
}

fn part_2(input: &str) -> usize {
    let grid = input.lines().map(|line| line.chars().map(|c| c == '#').collect::<Vec<_>>()).collect::<Vec<_>>();

    let tile_positions = grid.iter().enumerate().flat_map(|(y, row)|
        row.iter().enumerate().filter_map(move |(x, &tile)| if tile { Some((x, y)) } else { None }
    )).collect::<Vec<_>>();

    tile_positions.iter().map(|&(x, y)| {
        tile_positions
            .iter()
            .filter(|&&(next_x, next_y)| {
                if next_y < y || next_x <= x {
                    return false;
                }

                let dx = next_x - x;
                let dy = next_y - y;

                if dy > x || next_y + dx >= grid.len() {
                    return false;
                }

                [
                    [x - dy, y + dx],
                    [next_x - dy, next_y + dx],
                ].into_iter().all(|[other_x, other_y]| grid[other_y][other_x])
            })
            .count()
    }).sum()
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
