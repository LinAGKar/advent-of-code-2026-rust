use std::{collections::HashSet, io::Read};

enum Button {
    Append(u32),
    Mult(u32),
    Div(u32),
    Subst(u32, u32),
    Oct,
    Bksp,
}

fn parse_button(btn: &str) -> Button {
    let btn = btn.trim_matches(['[', ']']);

    if btn == "oct" {
        Button::Oct
    } else if btn == "bksp" {
        Button::Bksp
    } else if btn.starts_with('*') {
        Button::Mult(btn[1..].parse().unwrap())
    } else if btn.starts_with('/') {
        Button::Div(btn[1..].parse().unwrap())
    } else if btn.contains("->") {
        let (a, b) = btn.split_once("->").unwrap();
        Button::Subst(a.parse().unwrap(), b.parse().unwrap())
    } else {
        Button::Append(btn.parse().unwrap())
    }
}

fn press_button(n: u32, btn: &Button) -> u32 {
    match *btn {
        Button::Append(a) => n * 10 + a,
        Button::Mult(a) => n * a,
        Button::Div(a) => n / a,
        Button::Subst(a, b) => {
            let mut remaining = n;
            let mut result = 0;
            let mut factor = 1;

            loop {
                let current = remaining % 10;
                result += factor * if current == a { b } else { current };

                remaining /= 10;
                factor *= 10;

                if remaining == 0 {
                    break;
                }
            }

            result
        },
        Button::Oct => {
            let mut remaining = n;
            let mut result = 0;
            let mut factor = 1;

            while remaining != 0 {
                let current = remaining % 8;
                result += factor * current;

                remaining /= 8;
                factor *= 10;
            }

            result
        },
        Button::Bksp => n / 10,
    }
}

fn part_1(input: &str) -> u32 {
    let buttons = input.split_ascii_whitespace().map(parse_button).collect::<Vec<_>>();

    let mut prev_possibilities = vec![0];
    let mut all_possibilities = prev_possibilities.iter().copied().collect::<HashSet<_>>();
    let mut new_possibilities = Vec::new();
    for _ in 0..3 {
        new_possibilities.clear();
        for &n in &prev_possibilities {
            for btn in &buttons {
                let result = press_button(n, btn);
                if !all_possibilities.contains(&result) {
                    all_possibilities.insert(result);
                    new_possibilities.push(result);
                }
            }
        }

        std::mem::swap(&mut new_possibilities, &mut prev_possibilities);
    }

    all_possibilities.into_iter().sum()
}

fn part_2(input: &str) -> u32 {
    let buttons = input.split_ascii_whitespace().map(parse_button).collect::<Vec<_>>();

    let mut prev_possibilities = vec![0];
    let mut all_possibilities = prev_possibilities.iter().copied().collect::<HashSet<_>>();
    let mut new_possibilities = Vec::new();
    while !prev_possibilities.is_empty() {
        new_possibilities.clear();
        for &n in &prev_possibilities {
            for btn in &buttons {
                let result = press_button(n, btn);
                if result < 10000 && !all_possibilities.contains(&result) {
                    all_possibilities.insert(result);
                    new_possibilities.push(result);
                }
            }
        }

        std::mem::swap(&mut new_possibilities, &mut prev_possibilities);
    }

    all_possibilities.into_iter().sum()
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
