use regex::Regex;
use std::collections::HashSet;

pub fn handle_button(input: &str, display: &str) -> String {
    let change_regex = Regex::new(r"^\[[0-9]->[0-9]\]$").unwrap();

    let result =
        match input {
            "[0]" | "[1]" | "[2]" | "[3]" | "[4]" | "[5]" | "[6]" | "[7]" | "[8]" | "[9]" => {
                append_digit(input.chars().nth(1).unwrap(), display)
            }

            "[*0]" | "[*1]" | "[*2]" | "[*3]" | "[*4]" | "[*5]" | "[*6]" | "[*7]" | "[*8]"
            | "[*9]" => multiply_display(input.chars().nth(2).unwrap(), display),

            "[/0]" | "[/1]" | "[/2]" | "[/3]" | "[/4]" | "[/5]" | "[/6]" | "[/7]" | "[/8]"
            | "[/9]" => divide_display(input.chars().nth(2).unwrap(), display),

            input if change_regex.is_match(input) => change_digit(
                input.chars().nth(1).unwrap(),
                input.chars().nth(4).unwrap(),
                display,
            ),

            "[oct]" => change_to_octal(display),
            "[bksp]" => delete_last_digit(display),
            _ => panic!("Invalid command"),
        };

    normalise_display(&result)
}

fn normalise_display(display: &str) -> String {
    let result = display.trim_start_matches('0');
    if result.is_empty() {
        "0".to_string()
    } else {
        result.to_string()
    }
}

pub fn append_digit(digit: char, display: &str) -> String {
    if display.len() < 4 {
        format!("{display}{digit}")
    } else {
        display.to_string()
    }
}

pub fn multiply_display(digit: char, display: &str) -> String {
    let number = display.parse::<usize>().unwrap();
    let result = number * digit.to_digit(10).unwrap() as usize;

    if result <= 9999 {
        result.to_string()
    } else {
        display.to_string()
    }
}

pub fn divide_display(digit: char, display: &str) -> String {
    let number = display.parse::<usize>().unwrap();
    let divider = digit.to_digit(10).unwrap() as usize;

    (number / divider).to_string()
}

pub fn change_digit(old_digit: char, new_digit: char, display: &str) -> String {
    display.replace(old_digit, &new_digit.to_string())
}

pub fn change_to_octal(display: &str) -> String {
    let number = display.parse::<usize>().unwrap();
    let result = format!("{number:o}");

    if result.len() <= 4 {
        result
    } else {
        display.to_string()
    }
}

pub fn delete_last_digit(display: &str) -> String {
    if display.len() <= 1 {
        "0".to_string()
    } else {
        display[..display.len() - 1].to_string()
    }
}

pub fn part1(input: &str) -> usize {
    let choices: Vec<&str> = input.trim().split(' ').collect();
    let mut seen = HashSet::new();
    seen.insert("0".to_string());

    walk_display_max_3(&choices, "0", 0, &mut seen);

    seen.iter()
        .map(|value| value.parse::<usize>().unwrap())
        .sum()
}

pub fn walk_display_max_3(
    choices: &[&str],
    display: &str,
    depth: usize,
    results: &mut HashSet<String>,
) {
    results.insert(display.to_string());

    if depth == 3 {
        return;
    }

    for button in choices {
        let next_display = handle_button(button.trim(), display);
        walk_display_max_3(choices, &next_display, depth + 1, results);
    }
}

pub fn walk_display(choices: &[&str], display: &str, seen: &mut HashSet<String>) {
    for button in choices {
        let next_display = handle_button(button.trim(), display);

        if seen.insert(next_display.clone()) {
            walk_display(choices, &next_display, seen);
        }
    }
}

pub fn part2(input: &str) -> usize {
    let choices: Vec<&str> = input.trim().split(' ').collect();

    let mut seen: HashSet<String> = HashSet::new();
    seen.insert(String::from("0")); // start display is 0, no buttons pressed

    walk_display(&choices, "0", &mut seen);
    seen.into_iter()
        .map(|val| val.parse::<usize>().unwrap_or(0))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(dead_code)]
    const INPUT1: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part1_1() {
        assert_eq!(handle_button("[9]", ""), "9");
    }

    #[test]
    fn test_part1_5() {
        assert_eq!(part1("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
    }
}
