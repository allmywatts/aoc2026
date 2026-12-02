use std::collections::HashMap;

static WAYPOINTS: &[char] = &['r', 'o', 'y', 'g', 'b', 'v'];
const WAYPOINTS_LEN: usize = WAYPOINTS.len();

fn main() {
    let input = include_str!("input.txt").trim();

    println!("Part 1: {}", walk(input));
    println!("Part 2: {}", part2(input));
}

fn walk(commands: &str) -> usize {
    let mut total_distance = 0;

    for command in commands.chars() {
        if !WAYPOINTS.contains(&command) {
            panic!("Invalid command: {}", command);
        }

        loop {
            total_distance += 1;

            if WAYPOINTS[total_distance % WAYPOINTS_LEN] == command {
                break;
            }
        }
    }

    total_distance
}

fn rearrange(commands: &str) -> String {
    let mut result = HashMap::new();

    for command in commands.chars() {
        *result.entry(command).or_insert(0) += 1;
    }

    // Robot always starts at an 'r' waypoint
    // so the order for picking instructions is:
    //  r -> v -> b -> g -> y -> o
    [
        "r".repeat(*result.entry('r').or_default()),
        "v".repeat(*result.entry('v').or_default()),
        "b".repeat(*result.entry('b').or_default()),
        "g".repeat(*result.entry('g').or_default()),
        "y".repeat(*result.entry('y').or_default()),
        "o".repeat(*result.entry('o').or_default()),
    ]
    .concat()
}

fn part2(commands: &str) -> usize {
    let rearranged = rearrange(commands);
    walk(&rearranged)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_walk_1() {
        let commands = "obbvb";
        let total_distance = walk(commands);
        assert_eq!(total_distance, 16);
    }

    #[test]
    fn test_walk_2() {
        let commands = "roygbv";
        let total_distance = walk(commands);
        assert_eq!(total_distance, 11);
    }

    #[test]
    fn test_walk_3() {
        let commands = "vbgyor";
        let total_distance = walk(commands);
        assert_eq!(total_distance, 30);
    }

    #[test]
    fn test_walk_4() {
        let commands = "vvvvvv";
        let total_distance = walk(commands);
        assert_eq!(total_distance, 35);
    }

    #[test]
    fn test_rearrange_1() {
        let commands = "vrvbvg";
        let rearranged = rearrange(commands);
        assert_eq!(rearranged, "rvvvbg");
    }

    #[test]
    fn test_rearrange_2() {
        let commands = "rybryb";
        let rearranged = rearrange(commands);
        assert_eq!(rearranged, "rrbbyy");
    }

    #[test]
    fn test_part2_1() {
        let commands = "groovyyoyo";
        assert_eq!(part2(commands), 55);
    }

    #[test]
    fn test_part2_2() {
        let commands = "roygbvroygbvroygbv";
        assert_eq!(part2(commands), 103);
    }
}
