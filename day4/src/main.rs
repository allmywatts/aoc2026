use std::collections::{HashMap, HashSet};

fn main() {
    let input = include_str!("input.txt");

    println!("Part 1: {}", part1(input)); // 8048
    println!("Part 2: {}", part2(input)); // 1846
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
    let given_colors = line
        .chars()
        .filter(|c| *c != '?')
        .collect::<HashSet<char>>()
        .len();

    if given_colors == 0 || given_colors == 1 {
        return 1;
    }

    let mut instruction_size = 2;

    loop {
        let mut buckets: HashMap<usize, HashSet<char>> = HashMap::new();

        for (idx, c) in line.chars().enumerate() {
            if c == '?' {
                continue;
            }

            let bucket = buckets.entry(idx % instruction_size).or_default();
            bucket.insert(c);

            if bucket.len() > 1 {
                instruction_size += 1;
                break;
            }
        }

        if buckets.iter().all(|b| b.1.len() < 2) {
            // println!("{}, {}, {:?}", line, instruction_size, buckets);
            break;
        }
    }

    instruction_size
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
