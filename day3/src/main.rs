fn main() {
    let input = include_str!("input.txt");

    let lines = parse(input);
    let part1 = part1(lines);

    println!("{:?}", part1);

    let part2 = part2(parse(input));
    println!("{:?}", part2);
}

fn parse(input: &str) -> Vec<Vec<usize>> {
    input
        .trim()
        .lines()
        .map(|line| line.trim().chars().map(map_char).collect::<Vec<usize>>())
        .collect::<Vec<Vec<usize>>>()
}

fn part1(lines: Vec<Vec<usize>>) -> usize {
    let dim = lines.len();
    let mut count = 0;

    for d in 2..=dim {
        for j in 0..(dim - d + 1) {
            for i in 0..(dim - d + 1) {
                count += lines[j][i]
                    & lines[j][i + d - 1]
                    & lines[j + d - 1][i]
                    & lines[j + d - 1][i + d - 1];
            }
        }
    }

    count
}

fn part2(lines: Vec<Vec<usize>>) -> usize {
    let dim = lines.len();
    let mut count = 0;

    for d in 2..=dim {
        for j in 0..(dim - d + 1) {
            for i in 0..(dim - d + 1) {
                count += lines[j][i]
                    & lines[j][i + d - 1]
                    & lines[j + d - 1][i]
                    & lines[j + d - 1][i + d - 1];

                if d == 2 {
                    continue;
                }

                for rot in 1..d - 1 {
                    count += lines[j][i + rot]
                        & lines[j + rot][i + d - 1]
                        & lines[j + d - 1][i + d - 1 - rot]
                        & lines[j + d - 1 - rot][i];
                }
            }
        }
    }

    count
}

fn map_char(c: char) -> usize {
    match c {
        '#' => 1,
        '.' => 0,
        _ => panic!("Unexpected character '{}'", c),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        let input = r#"
        #..#
        .##.
        .##.
        #..#
        "#;
        let lines = parse(input);
        let result = part1(lines);
        assert_eq!(result, 2);
    }

    #[test]
    fn test_part1_2() {
        let input = r#"
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
        "#;
        let lines = parse(input);
        let result = part1(lines);
        assert_eq!(result, 1);
    }

    #[test]
    fn test_part1_3() {
        let input = r#"
        #...#
        .....
        ..#.#
        .....
        #.#.#
        "#;
        let lines = parse(input);
        let result = part1(lines);
        assert_eq!(result, 2);
    }

    #[test]
    fn test_part1_4() {
        let input = r#"
        #####
        #####
        #####
        #####
        #####
        "#;
        let lines = parse(input);
        let result = part1(lines);
        assert_eq!(result, 30);
    }

    #[test]
    fn test_part2_1() {
        let input = r#"
        #######
        #######
        #######
        #######
        #######
        #######
        #######
        "#;
        let lines = parse(input);
        let result = part2(lines);
        assert_eq!(result, 196);
    }
}
