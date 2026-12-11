use itertools::Itertools;
use regex::Regex;
use std::sync::LazyLock;

// acc = 1538 - acc
static NUMBER_MINUS_ACC: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^acc = ([0-9+-]+) - acc$").unwrap());

// acc = acc + 513
static ACC_PLUS_NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^acc = acc \+ ([0-9+-]+)$").unwrap());

// acc = acc + 48 if acc < 460
static ACC_PLUS_NUMBER_IF_BELOW: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^acc = acc \+ ([0-9+-]+) if acc < ([0-9+-]+)$").unwrap());

// acc = 2109 - acc if acc > 1055
static NUMBER_MINUS_ACC_IF_ABOVE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^acc = ([0-9+-]+) - acc if acc > ([0-9+-]+)$").unwrap());

// acc = acc + -8 if acc > 1554
static ACC_PLUS_NUMBER_IF_ABOVE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^acc = acc \+ ([0-9+-]+) if acc > ([0-9+-]+)$").unwrap());

// acc = 4765 - acc if acc < 2382
static NUMBER_MINUS_ACC_IF_BELOW: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^acc = ([0-9+-]+) - acc if acc < ([0-9+-]+)$").unwrap());

pub fn run(instructions: &[&str], start: i64) -> i64 {
    instructions.iter().fold(
        start,
        |acc, &current_instruction| match current_instruction {
            s if NUMBER_MINUS_ACC.is_match(s) => {
                let captures = NUMBER_MINUS_ACC.captures(s).unwrap();
                captures[1].parse::<i64>().unwrap() - acc
            }
            s if ACC_PLUS_NUMBER.is_match(s) => {
                let captures = ACC_PLUS_NUMBER.captures(s).unwrap();
                captures[1].parse::<i64>().unwrap() + acc
            }
            s if ACC_PLUS_NUMBER_IF_BELOW.is_match(s) => {
                let captures = ACC_PLUS_NUMBER_IF_BELOW
                    .captures(s)
                    .unwrap();
                if acc < captures[2].parse::<i64>().unwrap() {
                    captures[1].parse::<i64>().unwrap() + acc
                } else {
                    acc
                }
            }
            s if NUMBER_MINUS_ACC_IF_ABOVE.is_match(s) => {
                let captures = NUMBER_MINUS_ACC_IF_ABOVE
                    .captures(s)
                    .unwrap();
                if acc > captures[2].parse::<i64>().unwrap() {
                    captures[1].parse::<i64>().unwrap() - acc
                } else {
                    acc
                }
            }
            s if ACC_PLUS_NUMBER_IF_ABOVE.is_match(s) => {
                let captures = ACC_PLUS_NUMBER_IF_ABOVE
                    .captures(s)
                    .unwrap();
                if acc > captures[2].parse::<i64>().unwrap() {
                    captures[1].parse::<i64>().unwrap() + acc
                } else {
                    acc
                }
            }
            s if NUMBER_MINUS_ACC_IF_BELOW.is_match(s) => {
                let captures = NUMBER_MINUS_ACC_IF_BELOW
                    .captures(s)
                    .unwrap();
                if acc < captures[2].parse::<i64>().unwrap() {
                    captures[1].parse::<i64>().unwrap() - acc
                } else {
                    acc
                }
            }
            s => panic!("Instruction {s} not supported"),
        },
    )
}

#[allow(dead_code)]
pub fn run_reverse(instructions: &[&str], start: i64, state_size: usize) -> Vec<i64> {
    (0..state_size)
        .map(|_| [false, true])
        .multi_cartesian_product()
        .map(|state| {
            let mut idx = 0;
            instructions
                .iter()
                .rev()
                .fold(start, |mut acc, &current_instruction| {
                    match current_instruction {
                        // acc = 1538 - acc
                        s if NUMBER_MINUS_ACC.is_match(s) => {
                            let captures = NUMBER_MINUS_ACC.captures(s).unwrap();
                            captures[1].parse::<i64>().unwrap() - acc
                        }
                        // acc = acc + 513
                        s if ACC_PLUS_NUMBER.is_match(s) => {
                            let captures = ACC_PLUS_NUMBER.captures(s).unwrap();
                            acc - captures[1].parse::<i64>().unwrap()
                        }
                        // acc = old + 48 if old < 460
                        // old = acc - 48
                        s if ACC_PLUS_NUMBER_IF_BELOW.is_match(s) => {
                            let captures = ACC_PLUS_NUMBER_IF_BELOW
                                .captures(s)
                                .unwrap();
                            if state[idx] {
                                acc -= captures[1].parse::<i64>().unwrap();
                            }
                            idx += 1;
                            acc
                        }
                        // acc = 2109 - acc if acc > 1055
                        // old = 2109 - acc
                        s if NUMBER_MINUS_ACC_IF_ABOVE.is_match(s) => {
                            let captures = NUMBER_MINUS_ACC_IF_ABOVE
                                .captures(s)
                                .unwrap();
                            if state[idx] {
                                acc = captures[1].parse::<i64>().unwrap() - acc;
                            }
                            idx += 1;
                            acc
                        }
                        s if ACC_PLUS_NUMBER_IF_ABOVE.is_match(s) => {
                            let captures = ACC_PLUS_NUMBER_IF_ABOVE
                                .captures(s)
                                .unwrap();
                            if state[idx] {
                                acc -= captures[1].parse::<i64>().unwrap();
                            }
                            idx += 1;
                            acc
                        }
                        s if NUMBER_MINUS_ACC_IF_BELOW.is_match(s) => {
                            let captures = NUMBER_MINUS_ACC_IF_BELOW
                                .captures(s)
                                .unwrap();
                            if state[idx] {
                                acc = captures[1].parse::<i64>().unwrap() - acc;
                            }
                            idx += 1;
                            acc
                        }
                        s => panic!("Instruction {s} not supported"),
                    }
                })
        })
        .unique()
        .collect()
}

fn merge_ranges(mut ranges: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    ranges.sort_unstable();

    let mut result: Vec<(i64, i64)> = Vec::new();

    for (start, end) in ranges {
        if let Some(last) = result.last_mut()
            && start <= last.1 + 1
        {
            last.1 = last.1.max(end);
        } else {
            result.push((start, end));
        }
    }

    result
}

#[allow(clippy::too_many_lines)]
pub fn run_reverse_take2(instructions: &[&str], start: i64) -> Vec<(i64, i64)> {
    instructions.iter().rev().fold(
        vec![(start, start)],
        |accumulators, &current_instruction| {
            //println!(
            //    "current instruction: `{current_instruction}`. Size of results: {}",
            //    accumulators.len()
            //);

            //let timer = Instant::now();
            //let input_size = accumulators.len();
            let mut next: Vec<(i64, i64)> = Vec::new();

            match (
                NUMBER_MINUS_ACC.captures(current_instruction),
                ACC_PLUS_NUMBER.captures(current_instruction),
                ACC_PLUS_NUMBER_IF_BELOW.captures(current_instruction),
                NUMBER_MINUS_ACC_IF_ABOVE.captures(current_instruction),
                ACC_PLUS_NUMBER_IF_ABOVE.captures(current_instruction),
                NUMBER_MINUS_ACC_IF_BELOW.captures(current_instruction),
            ) {
                (Some(captures), None, None, None, None, None) => {
                    let value = captures[1].parse::<i64>().unwrap();

                    for &(min, max) in &accumulators {
                        next.push((value - max, value - min));
                    }
                }

                (None, Some(captures), None, None, None, None) => {
                    let value = captures[1].parse::<i64>().unwrap();

                    for &(min, max) in &accumulators {
                        next.push((min - value, max - value));
                    }
                }

                (None, None, Some(captures), None, None, None) => {
                    let value = captures[1].parse::<i64>().unwrap();
                    let threshold = captures[2].parse::<i64>().unwrap();

                    for &(min, max) in &accumulators {
                        // Executed
                        let start = min - value;
                        let end = (max - value).min(threshold - 1);

                        if start <= end {
                            next.push((start, end));
                        }

                        // Skipped
                        let start = min.max(threshold);

                        if start <= max {
                            next.push((start, max));
                        }
                    }
                }

                (None, None, None, Some(captures), None, None) => {
                    let value = captures[1].parse::<i64>().unwrap();
                    let threshold = captures[2].parse::<i64>().unwrap();

                    for &(min, max) in &accumulators {
                        // Executed
                        let start = (value - max).max(threshold + 1);
                        let end = value - min;

                        if start <= end {
                            next.push((start, end));
                        }

                        // Skipped
                        let end = max.min(threshold);

                        if min <= end {
                            next.push((min, end));
                        }
                    }
                }

                (None, None, None, None, Some(captures), None) => {
                    let value = captures[1].parse::<i64>().unwrap();
                    let threshold = captures[2].parse::<i64>().unwrap();

                    for &(min, max) in &accumulators {
                        // Executed
                        let start = (min - value).max(threshold + 1);
                        let end = max - value;

                        if start <= end {
                            next.push((start, end));
                        }

                        // Skipped
                        let end = max.min(threshold);

                        if min <= end {
                            next.push((min, end));
                        }
                    }
                }

                (None, None, None, None, None, Some(captures)) => {
                    let value = captures[1].parse::<i64>().unwrap();
                    let threshold = captures[2].parse::<i64>().unwrap();

                    for &(min, max) in &accumulators {
                        // Executed
                        let start = value - max;
                        let end = (value - min).min(threshold - 1);

                        if start <= end {
                            next.push((start, end));
                        }

                        // Skipped
                        let start = min.max(threshold);

                        if start <= max {
                            next.push((start, max));
                        }
                    }
                }

                _ => panic!("Should not be here"),
            }

            //let generated_size = next.len();
            let next = merge_ranges(next);

            //println!(
            //    "Instruction: {} | Ranges: {} -> {} -> {} | Time: {:.3}s",
            //    current_instruction,
            //    input_size,
            //    generated_size,
            //    next.len(),
            //    timer.elapsed().as_secs_f64()
            //);

            next
        },
    )
}

#[allow(dead_code)]
fn expand_ranges(ranges: &[(i64, i64)]) -> Vec<i64> {
    ranges
        .iter()
        .flat_map(|&(start, end)| start..=end)
        .sorted_unstable()
        .collect()
}

fn count_ranges(ranges: &[(i64, i64)]) -> i64 {
    ranges
        .iter()
        .map(|(start, end)| end - start + 1)
        .sum()
}

pub fn part1(input: &str) -> i64 {
    let lines = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(str::trim)
        .collect::<Vec<&str>>();

    run(&lines, 2026)
}

#[allow(clippy::cast_possible_truncation)]
#[allow(clippy::cast_sign_loss)]
pub fn part2(input: &str) -> usize {
    let lines = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(str::trim)
        .collect::<Vec<&str>>();

    let ranges = run_reverse_take2(&lines, 2026);
    count_ranges(&ranges) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        let input = r"
            acc = acc + 48 if acc < 460
            acc = 1538 - acc
            acc = 2109 - acc if acc > 1055
            acc = acc + 513
            acc = acc + -8 if acc > 1554
            acc = 3937 - acc
            acc = 4773 - acc if acc > 2385
            acc = acc + 1 if acc > 2380
            acc = 4765 - acc if acc < 2382
            acc = acc + -1 if acc < 2384
            acc = 4769 - acc if acc < 2385
            acc = acc + -359";
        assert_eq!(part1(input), 3545);
    }

    #[test]
    fn test_part1_2() {
        let input = r"
            acc = acc + 48 if acc < 460
            acc = 1538 - acc
            acc = 2109 - acc if acc > 1055
            acc = acc + 513
            acc = acc + -8 if acc > 1554
            acc = 3937 - acc
            acc = 4773 - acc if acc > 2385
            acc = acc + 1 if acc > 2380
            acc = 4765 - acc if acc < 2382
            acc = acc + -1 if acc < 2384
            acc = 4769 - acc if acc < 2385
            acc = acc + -359"
            .split("\n")
            .filter(|line| !line.trim().is_empty())
            .map(|l| l.trim())
            .collect::<Vec<&str>>();

        let expected = vec![
            412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450,
            455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495,
            496, 497, 498, 503, 504, 507,
        ];

        let run = run_reverse_take2(&input, 2026);

        assert_eq!(expand_ranges(&run), expected);
    }

    #[test]
    fn test_part1_3() {
        assert_eq!(run(&vec!["acc = 1538 - acc"], 1), 1537);
    }

    #[test]
    fn test_part2_1() {
        let input = r"
            acc = acc + 48 if acc < 460
            acc = 1538 - acc
            acc = 2109 - acc if acc > 1055
            acc = acc + 513
            acc = acc + -8 if acc > 1554
            acc = 3937 - acc
            acc = 4773 - acc if acc > 2385
            acc = acc + 1 if acc > 2380
            acc = 4765 - acc if acc < 2382
            acc = acc + -1 if acc < 2384
            acc = 4769 - acc if acc < 2385
            acc = acc + -359";
        assert_eq!(part2(input), 40);
    }
}
