use std::{collections::{HashMap, HashSet}, io::Read};

#[derive(Clone, Copy, Debug)]
enum Instruction {
    At([f32; 2]),
    From([f32; 2], usize),
    Between([usize; 2]),
}

fn parse_instructions<'a>(input: &'a str) -> (Vec<Vec<Instruction>>, HashMap<&'a str, usize>) {
    let mut words = Vec::new();

    let mut ids = HashMap::new();
    let mut instructions = Vec::new();

    let mut get_id = |name: &'a str| {
        let curr_count = ids.len();
        *ids.entry(name).or_insert(curr_count)
    };

    for line in input.lines() {
        words.clear();
        words.extend(line.split_ascii_whitespace());
        let id = get_id(words[0]);

        let instruction = if words[2] == "between" {
            Instruction::Between([get_id(words[3]), get_id(words[5])])
        } else if words[2] == "at" {
            let mut digits = words[3].split(',').map(|x| x.parse().unwrap());
            Instruction::At([digits.next().unwrap(), digits.next().unwrap()])
        } else {
            let mut digits = words[2].split(',').map(|x| x.parse().unwrap());
            Instruction::From([digits.next().unwrap(), digits.next().unwrap()], get_id(words[4]))
        };

        if instructions.len() <= id {
            instructions.resize(id + 1, Vec::new());
        }
        instructions[id].push(instruction);
    }

    (instructions, ids)
}

fn find_pos(
    instructions: &Vec<Vec<Instruction>>,
    id: usize,
    positions: &mut Vec<Option<[f32; 2]>>,
    visited: &mut HashSet<usize>,
) -> Option<[f32; 2]> {
    if visited.contains(&id) {
        return None;
    }
    visited.insert(id);

    if positions[id].is_none() {
        positions[id] = instructions[id].iter().find_map(|&instruction| match instruction {
            Instruction::At(pos) => Some(pos),
            Instruction::From([ax, ay], other) =>
                find_pos(instructions, other, positions, visited).map(|[bx, by]| [ax + bx, ay + by]),
            Instruction::Between([a, b]) =>
                find_pos(instructions, a, positions, visited).and_then(|[ax, ay]|
                    find_pos(instructions, b, positions, visited)
                        .map(|[bx, by]| [ax + (bx - ax) / 2.0, ay + (by - ay) / 2.0])
                ),
        });
    }

    visited.remove(&id);
    positions[id]
}

fn part_1(input: &str) -> String {
    let (instructions, ids) = parse_instructions(input);
    let [x, y] = find_pos(
        &instructions, ids["SHOVEL"], &mut vec![None; instructions.len()], &mut HashSet::new(),
    ).unwrap();
    format!("{},{}", x, y)
}

fn part_2(input: &str) -> String {
    let (instructions, ids) = parse_instructions(input);

    let mut equations = Vec::new();

    for (id, instructions) in instructions.into_iter().enumerate() {
        for instruction in instructions {
            let mut equation = vec![0.0; ids.len() + 2];

            match instruction {
                Instruction::At([x, y]) => {
                    equation[id] = 1.0;
                    equation[ids.len()] = x;
                    equation[ids.len() + 1] = y;
                }
                Instruction::From([x, y], other) => {
                    equation[id] = 1.0;
                    equation[other] = -1.0;
                    equation[ids.len()] = x;
                    equation[ids.len() + 1] = y;
                },
                Instruction::Between([a, b]) => {
                    equation[id] = -1.0;
                    equation[a] = 0.5;
                    equation[b] = 0.5;
                },
            }
            equations.push(equation);
        }
    }

    let mut x = 0;
    let mut y = 0;
    while x < equations[0].len() - 2 && y < equations.len() {
        if equations[y][x] == 0.0 {
            if let Some(equation_to_take) = equations
                    .iter()
                    .enumerate()
                    .skip(y + 1)
                    .find_map(|(j, other_equation)| if other_equation[x] != 0.0 { Some(j) } else { None }) {
                equations.swap(y, equation_to_take);
            } else {
                x += 1;
                continue;
            }
        }

        if equations[y][x] != 1.0 {
            let divisor = equations[y][x];
            for num in &mut equations[y] {
                *num /= divisor;
            }
        }

        for other_y in y + 1..equations.len() {
            if equations[other_y][x] != 0.0 {
                let sub_factor = equations[other_y][x];
                for x in x..equations[0].len() {
                    equations[other_y][x] -= equations[y][x] * sub_factor;
                }
            }
        }

        x += 1;
        y += 1;
    }

    for y in (0..equations.len()).rev() {
        if let Some(x) = equations[y].iter().enumerate().find_map(|(n, &num)| if num != 0.0 { Some(n) } else { None }) {
            for other_y in 0..y {
                if equations[other_y][x] != 0.0 {
                    let sub_factor = equations[other_y][x];
                    for x in x..equations[0].len() {
                        equations[other_y][x] -= equations[y][x] * sub_factor;
                    }
                }
            }
        }
    }

    let target_id = ids["X"];
    let equation = equations.into_iter().find(|equation|
        equation[target_id] == 1.0 &&
        equation[..target_id].iter().all(|&n| n == 0.0) &&
        equation[target_id + 1..equation.len() - 2].iter().all(|&n| n == 0.0)
    ).unwrap();

    format!("{},{}", equation[equation.len() - 2], equation[equation.len() - 1])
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
