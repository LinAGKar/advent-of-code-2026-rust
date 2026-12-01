use std::io::Read;

fn part_1(input: &str) -> usize {
    let mut counts = Vec::new();

    for line in input.lines() {
        let num = line.parse::<usize>().unwrap();
        if num >= counts.len() {
            counts.resize(num + 1, 0);
        }

        counts[num] += 1;
    }

    let mut taken_count = u32::MAX;
    let mut taken_num = 0;

    (0..3).map(|_| {
        let (top_num, &top_count) = counts
            .iter()
            .enumerate()
            .filter(|&(num, &count)| count < taken_count || (count == taken_count && num < taken_num))
            .max_by_key(|&(_, &count)| count)
            .unwrap();

        taken_count = top_count;
        taken_num = top_num;
        top_num
    }).product()
}

fn part_2(input: &str) -> usize {
    let mut counts: Vec<u32> = Vec::new();

    for line in input.lines() {
        let num = line.parse::<usize>().unwrap();
        if num >= counts.len() {
            counts.resize(num + 1, 0);
        }

        counts[num] += 1;
    }

    let mut taken_count = 1u32;
    let mut taken_num = 0;

    (0..3).map(|_| {
        let (min_num, &min_count) = counts
            .iter()
            .enumerate()
            .filter(|&(num, &count)| count > taken_count || (count == taken_count && num > taken_num))
            .min_by_key(|&(_, &count)| count)
            .unwrap();

        taken_count = min_count;
        taken_num = min_num;
        min_num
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
