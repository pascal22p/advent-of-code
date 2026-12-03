use crate::common::frequency_distribution;

pub fn part1(input: &str, command: &str) -> i32 {
    let mut current = input.find('r').unwrap();
    let chars: Vec<char> = input.chars().collect();
    let mut total = 0;

    for c in command.chars() {
        current += 1;
        total += 1;

        if current >= chars.len() {
            current = 0;
        }

        while c != chars[current] {
            current += 1;
            total += 1;

            if current >= chars.len() {
                current = 0;
            }
        }
    }

    total
}

pub fn reorder_command(input: &str, command: &str) -> String {
    // repeating pattern. So the furthest is always r then in reverse order of the remaining pattern.
    let mut chars = input.chars();
    let first = chars.next(); // get r and advance the iterator
    let choices = first // first is now Option(v → b → g → y → o)
        .into_iter() // convert Option to an iterator
        .chain(chars.rev()); // chain concatenate iterators. r plus the reverse of v → b → g → y → o

    let frequencies = frequency_distribution(command.chars());

    let mut reordered = String::new();
    for choice in choices {
        let count = frequencies
            .get(&choice)
            .copied()
            .unwrap_or(0);
        reordered.push_str(&choice.to_string().repeat(count));
    }

    reordered
}

pub fn part2(input: &str, command: &str) -> i32 {
    let reordered_command = reorder_command(input, command);
    part1(input, &reordered_command)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WAYPOINTS: &str = "roygbv";

    #[test]
    fn test_part1_1() {
        assert_eq!(part1(WAYPOINTS, "obbvb"), 16);
    }

    #[test]
    fn test_part1_2() {
        assert_eq!(part1(WAYPOINTS, "roygbv"), 11);
    }

    #[test]
    fn test_part1_3() {
        assert_eq!(part1(WAYPOINTS, "vbgyor"), 30);
    }

    #[test]
    fn test_part1_4() {
        assert_eq!(part1(WAYPOINTS, "vvvvvv"), 35);
    }

    #[test]
    fn test_part1_5() {
        let input = include_str!("../inputs/day02.txt");
        assert_eq!(part1(WAYPOINTS, input), 3883);
    }

    #[test]
    fn test_part2_1() {
        assert_eq!(reorder_command(WAYPOINTS, "rybryb"), "rrbbyy");
    }

    #[test]
    fn test_part2_2() {
        assert_eq!(reorder_command(WAYPOINTS, "vrvbvg"), "rvvvbg");
    }

    #[test]
    fn test_part2_3() {
        assert_eq!(part2(WAYPOINTS, "groovyyoyo"), 55);
    }

    #[test]
    fn test_part2_4() {
        assert_eq!(part2(WAYPOINTS, "roygbvroygbvroygbv"), 103);
    }
}
