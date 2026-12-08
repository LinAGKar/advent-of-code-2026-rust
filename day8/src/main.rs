use std::io::Read;

fn part_1(input: &str) -> String {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().split_ascii_whitespace().nth(1).unwrap();
    let start = lines.next().unwrap().split_ascii_whitespace().nth(2).unwrap().parse::<usize>().unwrap();
    let length = lines.next().unwrap().split_ascii_whitespace().nth(2).unwrap().parse().unwrap();

    let mut password = seed.chars().collect::<Vec<_>>();
    let mut step = 0;
    while password.len() < start + length - 1 {
        for i in (0..step).rev() {
            password.push(password[step + i - 1]);
        }
        step += 1;
    }

    password.iter().skip(start - 1).take(length).collect()
}

fn part_2(input: &str) -> String {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().split_ascii_whitespace().nth(1).unwrap().chars().collect::<Vec<_>>();
    let start = lines.next().unwrap().split_ascii_whitespace().nth(2).unwrap().parse::<usize>().unwrap();
    let length = lines.next().unwrap().split_ascii_whitespace().nth(2).unwrap().parse::<usize>().unwrap();

    let mut indices = (start + 100000000000000 - 1..).take(length).collect::<Vec<_>>();

    let steps = (-0.5 + (0.25 + 2.0 * (*indices.last().unwrap() as f64 - seed.len() as f64)).sqrt()).ceil() as usize;
    let mut length_after_step = (steps * steps + steps) / 2 + seed.len();

    for step in (1..=steps).rev() {
        let length_before_step = length_after_step - step;

        for index in &mut indices {
            if *index >= length_before_step {
                let offset = *index - length_before_step;
                *index = step * 2 - 2 - offset;
            }
        }

        length_after_step = length_before_step;
    }

    indices.into_iter().map(|i| seed[i]).collect()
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
