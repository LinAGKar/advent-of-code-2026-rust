use std::io::Read;

fn part_1(input: &str) -> usize {
    let mut barcode = Vec::new();
    let mut pattern = Vec::new();

    input.lines().map(|line| {
        barcode.clear();
        barcode.extend(line.chars());

        (1..=barcode.len()).find(|&length| {
            pattern.clear();
            pattern.resize(length, '?');

            barcode.iter().zip((0..pattern.len()).cycle()).all(|(&barcode_part, pattern_i)| {
                let pattern_part = &mut pattern[pattern_i];

                if *pattern_part == '?' {
                    *pattern_part = barcode_part;
                    true
                } else if barcode_part != '?' && *pattern_part != barcode_part {
                    false
                } else {
                    true
                }
            })
        }).unwrap()
    }).sum()
}

fn part_2(input: &str) -> usize {
    let barcode = input.chars().filter(|c| !c.is_ascii_whitespace()).collect::<Vec<_>>();
    let mut pattern = Vec::new();

    (1..=barcode.len()).find(|&length| {
        pattern.clear();
        pattern.resize(length, '?');

        barcode.iter().zip((0..pattern.len()).cycle()).all(|(&barcode_part, pattern_i)| {
            let pattern_part = &mut pattern[pattern_i];

            if *pattern_part == '?' {
                *pattern_part = barcode_part;
                true
            } else if barcode_part != '?' && *pattern_part != barcode_part {
                false
            } else {
                true
            }
        })
    }).unwrap()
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
