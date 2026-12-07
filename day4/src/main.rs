use std::collections::HashSet;

fn main() {
    let input = include_str!("input.txt");

    println!("Part 1: {}", part1(input)); // 8048
    // println!("Part 2: {}", part2(input)) // too slow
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
    println!("{}", joined);
    line_instructions(&joined)
}

fn line_instructions(line: &str) -> usize {
    let len = line.len();

    let mut given: Vec<Vec<usize>> = (0..6).map(|_| Vec::new()).collect();

    for (i, c) in line.chars().enumerate() {
        if c == '?' {
            continue;
        }
        given[index(c)].push(i);
    }

    let unique_line_chars = given.iter().filter(|v| !v.is_empty()).count();

    if unique_line_chars == 0 || unique_line_chars == 1 {
        return 1;
    }

    for min in unique_line_chars..len {
        let mut solution: Vec<Vec<usize>> = (0..6).map(|_| Vec::new()).collect();

        for i in 0..6 {
            let color = &given[i];

            if color.is_empty() {
                continue;
            }

            let modded = color.iter().map(|o| o % min).collect::<HashSet<usize>>();

            for occurence in modded {
                let mut occurence_mods = occurence;

                while occurence_mods < len {
                    if !solution[i].contains(&occurence_mods) {
                        solution[i].push(occurence_mods);
                    }
                    occurence_mods += min;
                }
            }
        }

        let mut fin = solution.into_iter().flatten().collect::<Vec<usize>>();

        let len1 = fin.len();

        fin.sort();
        fin.dedup();

        if len1 == fin.len() {
            return min;
        }
    }

    len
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
