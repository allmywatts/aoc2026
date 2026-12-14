use regex::Regex;
use std::convert::From;
use std::ops::Add;
use std::{collections::HashMap, sync::LazyLock};

static REGEX_AT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([a-zA-Z]+) is at ([0-9]+),([0-9]+)$").unwrap());

static REGEX_BETWEEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("^([a-zA-Z]+) is between ([a-zA-Z]+) and ([a-zA-Z]+)$").unwrap());

static REGEX_FROM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("^([a-zA-Z]+) is ([-+0-9]+),([-+0-9]+) from ([a-zA-Z]+)$").unwrap()
});

fn main() {
    let input = include_str!("input.txt");

    println!("Part 1: {:?}", part1(input));
}

fn parse(input: &str) -> Vec<Location> {
    input
        .trim()
        .lines()
        .map(|line| parse_line(line.trim()))
        .collect()
}

fn parse_line(input: &str) -> Location {
    if input.contains("between") {
        let re = &REGEX_BETWEEN;
        let (_, [node1, node2, node3]) = re.captures(input).unwrap().extract();
        return Location {
            label: node1.to_string(),
            instruction: Instruction::Between(node2.to_string(), node3.to_string()),
        };
    }

    if input.contains("from") {
        let re = &REGEX_FROM;
        let (_, [node1, coor1, coor2, node2]) = re.captures(input).unwrap().extract();
        return Location {
            label: node1.to_string(),
            instruction: Instruction::DeltaFrom(
                (
                    coor1.parse::<isize>().unwrap(),
                    coor2.parse::<isize>().unwrap(),
                ),
                node2.to_string(),
            ),
        };
    }

    if input.contains("at") {
        let re = &REGEX_AT;
        let (_, [node, coor1, coor2]) = re.captures(input).unwrap().extract();
        return Location {
            label: node.to_string(),
            instruction: Instruction::At(Point::from((
                coor1.parse::<isize>().unwrap(),
                coor2.parse::<isize>().unwrap(),
            ))),
        };
    }

    panic!("parse error");
}

fn part1(input: &str) -> Point {
    let instructions = parse(input);

    let lookup = instructions
        .into_iter()
        .map(|location| (location.label.to_owned(), location))
        .collect::<HashMap<String, Location>>();

    get_location("SHOVEL", &lookup)
}

fn get_location(label: &str, locations: &HashMap<String, Location>) -> Point {
    let location = locations.get(label).unwrap();

    match location.instruction {
        Instruction::At(point) => point,
        Instruction::DeltaFrom(coordinates, ref label) => {
            get_location(&label, locations).add(coordinates)
        }
        Instruction::Between(ref label1, ref label2) => {
            let loc1 = get_location(&label1, locations);
            let loc2 = get_location(&label2, locations);
            loc1.midpoint(loc2)
        }
    }
}

type Coordinates = (isize, isize);

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct Point(isize, isize);

impl Point {
    fn add(self, other: (isize, isize)) -> Self {
        Self(self.0 + other.0, self.1 + other.1)
    }

    fn midpoint(self, other: Self) -> Self {
        Self((self.0 + other.0) / 2, (self.1 + other.1) / 2)
    }
}

impl Add for Point {
    type Output = Self;

    fn add(self, other: Point) -> Self {
        Self(self.0 + other.0, self.1 + other.1)
    }
}

impl From<(isize, isize)> for Point {
    fn from(item: (isize, isize)) -> Self {
        Self(item.0, item.1)
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Instruction {
    At(Point),
    DeltaFrom(Coordinates, String),
    Between(String, String),
}

#[derive(Debug, PartialEq, Eq)]
struct Location {
    label: String,
    instruction: Instruction,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let input = r#"
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B
        "#;

        assert_eq!(part1(input), Point::from((10185, 13797)));
    }

    #[test]
    fn test_parse_1() {
        assert_eq!(
            parse_line("A is at 10606,13707"),
            Location {
                label: "A".to_string(),
                instruction: Instruction::At(Point::from((10606, 13707)))
            }
        );
    }

    #[test]
    fn test_parse_2() {
        assert_eq!(
            parse_line("SHOVEL is between F and C"),
            Location {
                label: "SHOVEL".to_string(),
                instruction: Instruction::Between("F".to_string(), "C".to_string())
            }
        )
    }

    #[test]
    fn test_parse_3() {
        assert_eq!(
            parse_line("C is -91,+60 from D"),
            Location {
                label: "C".to_string(),
                instruction: Instruction::DeltaFrom((-91, 60), "D".to_string())
            }
        )
    }
}
