use crate::common::frequency_distribution;
use itertools::Itertools;

pub fn part1(input: &str) -> i32 {
    let numbers = input
        .lines()
        .filter(|line| !line.trim().is_empty())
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
        .filter(|line| !line.trim().is_empty())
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
        assert_eq!(part1(input), 186_276);
    }

    #[test]
    fn test_part2() {
        let input = include_str!("../test_inputs/day01.txt");
        assert_eq!(part2(input), 193_050);
    }
}
