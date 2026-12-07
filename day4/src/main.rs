use std::collections::{HashMap, HashSet};

fn main() {
    let input = include_str!("input.txt");

    println!("Part 1: {}", part1(input)); // 8048
    println!("Part 2: {}", part2(input)) // too slow
}

fn part1(input: &str) -> usize {
    input
        .trim()
        .lines()
        .map(|line| line_instructions(line.trim()))
        .sum()
}

fn part2(input: &str) -> usize {
    let joined = input.trim().replace("\n", "");
    line_instructions(&joined)
}

fn line_instructions(line: &str) -> usize {
    // let mut given: HashMap<usize, char> = line.chars().enumerate().collect();
    // // We take a character
    // // We start repeating it at "instruction_length" steps
    // // OK if we hit same character or empty slot in "given" hashmap
    // // Increase step size if we hit different character
    // // Finishing condition: we hit all the characters in given <- how to formulate this (drain given_indexes?)

    // let mut instruction_length = 1;

    // 'outer: loop {
    //     let mut given_indexes = given.keys().copied().collect::<Vec<usize>>();
    //     let curr = given_indexes.remove(0);
    //     let current_char = given.get(&curr).unwrap();
    //     let pointer = curr % instruction_length;

    //     'inner: loop {
    //         if given_indexes.is_empty() {
    //             break 'outer;
    //         }

    //         if let Some(c) = given.get(&pointer) {
    //             if c != current_char {
    //                 break;
    //             }
    //         }
    //     }

    //     instruction_length += 1;

    //     if instruction_length > line.len() {
    //         panic!("Did not find a solution");
    //     }
    // }

    // instruction_length

    // Let's make a vec of sets (buckets), for instruction size, each bucket may only have 1 color

    let valid_chars = line.chars().filter(|c| *c != '?').collect::<Vec<char>>();

    let given_colors = valid_chars
        .iter()
        .copied()
        .collect::<HashSet<char>>()
        .iter()
        .count();

    if given_colors == 0 || given_colors == 1 {
        return 1;
    }

    let mut instruction_size = 2;

    'outer: loop {
        let mut buckets: HashMap<usize, HashSet<char>> = HashMap::new();

        for (idx, c) in line.chars().enumerate() {
            if c == '?' {
                continue;
            }

            let bucket = buckets
                .entry(idx % instruction_size)
                .or_insert(HashSet::new());
            bucket.insert(c);

            if bucket.len() > 1 {
                instruction_size += 1;
                break;
            }
        }

        if buckets.iter().all(|b| b.1.len() < 2) {
            // println!("{}, {}, {:?}", line, instruction_size, buckets);
            break 'outer;
        }
    }

    instruction_size
}

fn index(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid character: {}", c),
    }
}

#[cfg(test)]
mod tests {
    use crate::part1;

    #[test]
    fn test_part1_1() {
        let input = r#"
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???
        "#;

        assert_eq!(part1(input), 16);
    }
}
