use indexmap::map::IndexMap;

fn main() {
    let input = include_str!("input.txt");

    let parsed = parse(input);
    let part1 = part1(&parsed);
    println!("Part 1: {}", part1); // 289762200

    let part2 = part2(&parsed);
    println!("Part 2: {}", part2); // 67156852
}

fn parse(input: &str) -> Vec<u32> {
    input
        .trim()
        .lines()
        .map(|line| line.trim().parse::<u32>().unwrap())
        .collect()
}

fn count_sorted(numbers: &[u32]) -> IndexMap<u32, usize> {
    let mut counts = IndexMap::new();

    for &number in numbers {
        *counts.entry(number).or_insert(0) += 1;
    }

    counts.sort_by(|_, v1, _, v2| v2.cmp(v1));
    counts
}

fn part1(numbers: &[u32]) -> u32 {
    let counts = count_sorted(numbers);

    counts.iter().take(3).fold(1, |acc, kv| acc * kv.0)
}

fn part2(numbers: &[u32]) -> u32 {
    let counts = count_sorted(numbers);

    counts.iter().rev().take(3).fold(1, |acc, kv| acc * kv.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76        
        "#;

    #[test]
    fn test_count_sorted() {
        let parsed = parse(INPUT);
        let result = count_sorted(&parsed);

        assert_eq!(result.get_index(0), Some((&57, &6)));
        assert_eq!(result.get_index(1), Some((&43, &5)));
        assert_eq!(result.get_index(2), Some((&76, &4)));
    }

    #[test]
    fn test_day1() {
        let parsed = parse(INPUT);
        let result = part1(&parsed);

        assert_eq!(result, 186276);
    }
}
