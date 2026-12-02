use std::io::Read;

fn part_1(input: &str) -> u32 {
    input.trim().chars().fold(0, |pos, c| {
        let next_pos = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!(),
        };

        let curr_pos = pos % 6;

        (pos / 6 + if next_pos <= curr_pos {1} else {0}) * 6 + next_pos
    })
}

fn part_2(input: &str) -> usize {
    let mut steps_back = 0;
    input.trim().chars().map(|c| {
        let instruction = match c {
            'r' => 0,
            'o' => 5,
            'y' => 4,
            'g' => 3,
            'b' => 2,
            'v' => 1,
            _ => panic!(),
        };

        steps_back = std::cmp::max(instruction, steps_back);
    }).count() * 6 - steps_back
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
