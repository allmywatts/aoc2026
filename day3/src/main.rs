use itertools::iproduct;
use ndarray::{Array2, s};

fn main() {
    let input = include_str!("input.txt");

    let lines = parse(input);
    let part1 = part1(lines);

    println!("{:?}", part1);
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
    let grid = Array2::from_shape_vec((dim, dim), lines.into_iter().flatten().collect()).unwrap();

    let conv = (2..=dim)
        .map(|d| {
            let view_dim = dim - d;
            let kernel = kernel(d);

            // println!("Kernel for d = {}: {:?}", d, kernel);
            iproduct!(0..=view_dim, 0..=view_dim)
                .map(|(i, j)| {
                    let slice = grid.slice(s![i..i + d, j..j + d]);
                    // println!("Slice at ({}, {}): {:?}", i, j, slice);
                    slice.dot(&kernel).sum()
                })
                .collect::<Vec<_>>()
        })
        .flatten()
        .collect::<Vec<_>>();

    conv.iter().filter(|x| **x == 8).count()
}

fn map_char(c: char) -> usize {
    match c {
        '#' => 1,
        '.' => 0,
        _ => panic!("Unexpected character '{}'", c),
    }
}

fn kernel(dim: usize) -> Array2<usize> {
    let mut k = Array2::zeros((dim, dim));
    k[[0, 0]] = 1;
    k[[dim - 1, dim - 1]] = 1;
    k[[0, dim - 1]] = 1;
    k[[dim - 1, 0]] = 1;
    k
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
}
