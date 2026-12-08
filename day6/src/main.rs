use std::collections::{HashMap, HashSet, VecDeque};

fn main() {
    let input = include_str!("input.txt");

    println!("Part 1: {}", part1(input));
}

fn parse(line: &str) -> (usize, Vec<usize>) {
    let digits = line
        .split("-")
        .flat_map(|part| part.split(","))
        .map(|num| num.parse::<usize>().unwrap())
        .collect::<Vec<usize>>();

    (digits[0], digits[1..].to_owned())
}

fn part1(input: &str) -> usize {
    let instructions = input
        .trim()
        .lines()
        .map(|l| parse(l.trim()))
        .collect::<HashMap<usize, Vec<usize>>>();

    let mut graph: HashMap<usize, HashSet<usize>> = HashMap::new();

    for (node, edges) in instructions {
        for edge in edges {
            graph.entry(node).or_default().insert(edge);
            graph.entry(edge).or_default().insert(node);
        }
    }

    let distance = graph.iter().filter(|(_, v)| v.len() == 3).count() / 4 + 1;

    let mut corners = graph
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|kv| *kv.0)
        .collect::<Vec<usize>>();

    corners.sort();

    println!("Corners: {:?}", corners);
    println!("Distance: {}", distance);

    // The center will be equi-distant to all corners
    let mut answer: HashSet<usize> = HashSet::new();

    for corner in &corners {
        let visits = traverse(&graph, *corner);

        let result = visits
            .iter()
            .filter(|kv| *kv.1 == distance && !corners.contains(kv.0))
            .map(|kv| *kv.0)
            .collect::<HashSet<usize>>();

        if answer.is_empty() {
            answer.extend(result);
        } else {
            answer = answer.intersection(&result).copied().collect();
        }
    }

    println!("Results: {:?}", answer);

    *answer.iter().next().unwrap()
}

fn traverse(graph: &HashMap<usize, HashSet<usize>>, node: usize) -> HashMap<usize, usize> {
    let mut visits: HashMap<usize, usize> = HashMap::new();
    let mut queue: VecDeque<usize> = VecDeque::new();

    queue.push_back(node);
    visits.insert(node, 0);

    while let Some(curr) = queue.pop_front() {
        let current_cost = visits.get(&curr).copied().unwrap();

        for next_node in graph.get(&curr).unwrap() {
            if !visits.contains_key(next_node) {
                visits.insert(*next_node, current_cost + 1);
                queue.push_back(*next_node);
            }
        }
    }

    visits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        let parsed = parse("711-1212,998,57");
        assert_eq!(parsed, (711, vec![1212, 998, 57]));
    }

    #[test]
    fn test_part_1() {
        let input = r#"
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
        "#;

        assert_eq!(part1(input), 6);
    }
}
