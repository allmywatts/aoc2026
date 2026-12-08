use itertools::iproduct;
use std::collections::HashSet;

fn main() {
    // let input = include_str!("input.txt").trim();
    let input = vec![
        Button::Number(3),
        Button::Number(9),
        Button::Convert(0, 4),
        Button::Divide(3),
        Button::Multiply(6),
        Button::Bksp,
        Button::Multiply(9),
        Button::Oct,
        Button::Convert(1, 9),
    ];

    println!("Part 1: {}", part1(&input)); // 21505
    println!("Part 2: {}", part2(&input));
}

fn part1(buttons: &Vec<Button>) -> usize {
    let mut values: HashSet<usize> = HashSet::new();

    // for premutation in buttons.iter().combinations_with_replacement(3) {
    for permutation in iproduct!(buttons.iter(), buttons.iter(), buttons.iter()) {
        let mut mw = Microwave::default();

        mw.press(permutation.0);
        mw.press(permutation.1);
        mw.press(permutation.2);

        if mw.display == 0 {
            continue;
        }

        values.insert(mw.display);
        // println!("{:?} - {}", permutation, mw.display);
    }

    values.iter().sum()
}

fn part2(buttons: &Vec<Button>) -> usize {
    let mut visited: HashSet<usize> = HashSet::new();
    let initial = 0;
    visited.insert(initial);

    traverse(initial, &mut visited, buttons);

    visited.iter().sum()
}

fn traverse(curr: usize, visited: &mut HashSet<usize>, buttons: &Vec<Button>) {
    for button in buttons {
        //
        let new = button.press(curr);

        if !visited.contains(&new) && new < 10000 {
            visited.insert(new);
            traverse(new, visited, buttons);
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum Button {
    Number(u8),
    Multiply(u8),
    Divide(u8),
    Convert(u8, u8),
    Oct,
    Bksp,
}

impl Button {
    fn press(&self, state: usize) -> usize {
        return match self {
            Button::Number(num) => state * 10 + *num as usize,
            Button::Multiply(num) => state * *num as usize,
            Button::Divide(num) => state / *num as usize,
            Button::Convert(num1, num2) => state
                .to_string()
                .replace(&num1.to_string(), &num2.to_string())
                .parse()
                .unwrap(),
            Button::Oct => format!("{:o}", state).parse::<usize>().unwrap(),
            Button::Bksp => state / 10,
        };
    }
}

struct Microwave {
    display: usize,
}

impl Microwave {
    fn default() -> Self {
        Microwave { display: 0 }
    }

    fn press(&mut self, button: &Button) {
        self.display = button.press(self.display)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let buttons = vec![
            Button::Number(9),
            Button::Multiply(9),
            Button::Divide(2),
            Button::Convert(1, 9),
            Button::Oct,
            Button::Bksp,
        ];

        assert_eq!(part1(&buttons), 4268);
    }

    #[test]
    fn test_part2() {
        let buttons = vec![
            Button::Number(9),
            Button::Multiply(9),
            Button::Divide(2),
            Button::Convert(1, 9),
            Button::Oct,
            Button::Bksp,
        ];

        assert_eq!(part2(&buttons), 35332647);
    }

    #[test]
    fn test_part1_buttons() {
        let buttons = vec![Button::Number(9), Button::Multiply(9), Button::Divide(2)];

        let mut microwave = Microwave::default();

        for button in buttons {
            microwave.press(&button);
        }

        assert_eq!(microwave.display, 40);
    }
}
