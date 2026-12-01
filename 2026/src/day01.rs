use std::collections::HashMap;
use itertools::Itertools;

fn frequency_distribution(numbers: impl Iterator<Item = i32>) -> HashMap<i32, usize> {
    let mut frequencies = HashMap::new();

    for number in numbers {
        *frequencies.entry(number).or_insert(0) += 1;
    }

    frequencies
}

pub fn part1(input: &str) -> i32 {
    let numbers = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.parse::<i32>().unwrap());

        frequency_distribution(numbers)
            .into_iter()
            .sorted_by(|a, b| b.1.cmp(&a.1))
            .take(3)
            .map(|(num, _)| num)
            .product()
}

pub fn part2(input: &str) -> i32 {
    let numbers = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.parse::<i32>().unwrap());

    frequency_distribution(numbers)
        .into_iter()
        .sorted_by(|a, b| a.1.cmp(&b.1))
        .take(3)
        .map(|(num, _)| num)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = include_str!("../test_inputs/day01.txt");
        assert_eq!(part1(input), 186276);
    }

    #[test]
    fn test_part2() {
        let input = include_str!("../test_inputs/day01.txt");
        assert_eq!(part2(input), 193050);
    }
}