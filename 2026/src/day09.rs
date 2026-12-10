#![allow(dead_code)]

use crate::common::{matrix_to_string, read_matrix, write_matrix};
use std::collections::HashSet;

pub struct Decision {
    position: (usize, usize),
    from: (usize, usize),
    remaining_symbols: Vec<char>,
}

pub fn possible_horizontal(below: char, right: char, above: char, left: char) -> bool {
    matches!(left, '-' | 'F' | 'L' | '.')
        && matches!(right, '-' | '7' | 'J' | '.')
        && !matches!(above, '|' | '7' | 'F')
        && !matches!(below, '|' | 'L' | 'J')
}

pub fn possible_vertical(below: char, right: char, above: char, left: char) -> bool {
    matches!(above, '|' | '7' | 'F' | '.')
        && matches!(below, '|' | 'L' | 'J' | '.')
        && !matches!(left, '-' | 'F' | 'L')
        && !matches!(right, '-' | '7' | 'J')
}

fn possible_f(below: char, right: char, above: char, left: char) -> bool {
    matches!(below, 'L' | 'J' | '|' | '.')
        && matches!(right, '-' | 'J' | '7' | '.')
        && !matches!(left, '-' | 'F' | 'L')
        && !matches!(above, '|' | '7' | 'F')
}

fn possible_7(below: char, right: char, above: char, left: char) -> bool {
    matches!(below, 'L' | 'J' | '|' | '.')
        && matches!(left, '-' | 'F' | 'L' | '.')
        && !matches!(right, '-' | 'J' | '7')
        && !matches!(above, '|' | '7' | 'F')
}

fn possible_l(below: char, right: char, above: char, left: char) -> bool {
    matches!(above, '|' | '7' | 'F' | '.')
        && matches!(right, '-' | 'J' | '7' | '.')
        && !matches!(left, '-' | 'F' | 'L')
        && !matches!(below, 'L' | 'J' | '|')
}

fn possible_j(below: char, right: char, above: char, left: char) -> bool {
    matches!(above, '|' | '7' | 'F' | '.')
        && matches!(left, '-' | 'F' | 'L' | '.')
        && !matches!(right, '-' | 'J' | '7')
        && !matches!(below, 'L' | 'J' | '|')
}

pub fn resolve(below: char, right: char, above: char, left: char) -> char {
    match (
        possible_horizontal(below, right, above, left),
        possible_vertical(below, right, above, left),
        possible_f(below, right, above, left),
        possible_l(below, right, above, left),
        possible_7(below, right, above, left),
        possible_j(below, right, above, left),
    ) {
        (true, false, false, false, false, false) => '-',
        (false, true, false, false, false, false) => '|',
        (false, false, true, false, false, false) => 'F',
        (false, false, false, true, false, false) => 'L',
        (false, false, false, false, true, false) => '7',
        (false, false, false, false, false, true) => 'J',
        _ => '.',
    }
}

pub fn fill_matrix(matrix: &Vec<Vec<char>>) -> Vec<Vec<char>> {
    let mut new_matrix = matrix.clone();
    let rows = matrix.len();
    let columns = matrix[0].len();

    // corners
    new_matrix[0][0] = 'F';
    new_matrix[0][columns - 1] = '7';
    new_matrix[rows - 1][0] = 'L';
    new_matrix[rows - 1][columns - 1] = 'J';

    // first row
    for j in 1..columns - 1 {
        if matrix[0][j] == '.' {
            new_matrix[0][j] = resolve(matrix[1][j], matrix[0][j + 1], '#', matrix[0][j - 1])
        }
    }

    // last row
    for j in 1..columns - 1 {
        if matrix[rows - 1][j] == '.' {
            new_matrix[rows - 1][j] = resolve(
                '#',
                matrix[rows - 1][j + 1],
                matrix[rows - 2][j],
                matrix[rows - 1][j - 1],
            )
        }
    }

    // first column
    for j in 1..rows - 1 {
        if matrix[j][0] == '.' {
            new_matrix[j][0] = resolve(matrix[j + 1][0], matrix[j][1], matrix[j - 1][0], '#')
        }
    }

    // last column
    for j in 1..rows - 1 {
        if matrix[j][columns - 1] == '.' {
            new_matrix[j][columns - 1] = resolve(
                matrix[j + 1][columns - 1],
                '#',
                matrix[j - 1][columns - 1],
                matrix[j][columns - 2],
            )
        }
    }

    for i in 1..rows - 1 {
        for j in 1..columns - 1 {
            if matrix[i][j] == '.' {
                new_matrix[i][j] = resolve(
                    matrix[i + 1][j],
                    matrix[i][j + 1],
                    matrix[i - 1][j],
                    matrix[i][j - 1],
                )
            }
        }
    }

    new_matrix
}

pub fn print_time(matrix: &Vec<Vec<char>>) -> usize {
    let mut total = 0;
    for i in 0..matrix.len() {
        for j in 0..matrix[0].len() {
            let base_cost = match matrix[i][j] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            total += base_cost * (1 + i + 1000 * j);
        }
    }
    total
}

pub fn part1(input: &str) -> usize {
    let input = fill_matrix(&read_matrix(input));
    let mut current = input.clone();

    loop {
        let next = fill_matrix(&current);

        if current == next {
            break;
        }
        current = next;
    }

    let remaining = current
        .iter()
        .flatten()
        .filter(|&&c| c == '.')
        .count();
    println!("remaing `.`: {remaining}");
    println!("line 0: {:?}", current[0]);
    let _ = write_matrix(&current, "day09-before.txt");

    print_time(&current)
}

pub fn choose_symbol(matrix: &[Vec<char>], decision: &mut Decision) -> Option<char> {
    let below = if decision.position.0 + 1 < matrix.len() {
        matrix[decision.position.0 + 1][decision.position.1]
    } else {
        '#'
    };
    let right = if decision.position.1 + 1 < matrix[0].len() {
        matrix[decision.position.0][decision.position.1 + 1]
    } else {
        '#'
    };
    let above = if decision.position.0 > 0 {
        matrix[decision.position.0 - 1][decision.position.1]
    } else {
        '#'
    };
    let left = if decision.position.1 > 0 {
        matrix[decision.position.0][decision.position.1 - 1]
    } else {
        '#'
    };

    while let Some(symbol) = decision.remaining_symbols.pop() {
        let compatible = match symbol {
            '-' => possible_horizontal(below, right, above, left),
            '|' => possible_vertical(below, right, above, left),
            'F' => possible_f(below, right, above, left),
            'L' => possible_l(below, right, above, left),
            '7' => possible_7(below, right, above, left),
            'J' => possible_j(below, right, above, left),
            _ => false,
        };

        /*
        println!(
            "position: {:?}, symbol: {}, compatible: {}, neighbours: above={}, right={}, below={}, left={}",
            decision.position, symbol, compatible, above, right, below, left
        );
         */

        if compatible {
            return Some(symbol);
        }
    }
    None
}

pub fn next_position(
    matrix: &[Vec<char>],
    position: (usize, usize),
    from: (usize, usize),
) -> Option<(usize, usize)> {
    let rows = matrix.len();
    let columns = matrix[0].len();

    let below = if position.0 + 1 < rows {
        Some((position.0 + 1, position.1))
    } else {
        None
    };
    let right = if position.1 + 1 < columns {
        Some((position.0, position.1 + 1))
    } else {
        None
    };
    let above = if position.0 > 0 {
        Some((position.0 - 1, position.1))
    } else {
        None
    };
    let left = if position.1 > 0 {
        Some((position.0, position.1 - 1))
    } else {
        None
    };
    let from = Some(from);

    match matrix[position.0][position.1] {
        '-' if from == left => right,
        '-' if from == right => left,
        '|' if from == above => below,
        '|' if from == below => above,
        'F' if from == right => below,
        'F' if from == below => right,
        'L' if from == right => above,
        'L' if from == above => right,
        '7' if from == left => below,
        '7' if from == below => left,
        'J' if from == left => above,
        'J' if from == above => left,
        _ => None,
    }
}

fn forward_step(
    current: &mut Vec<Vec<char>>,
    position: &mut (usize, usize),
    from: &mut (usize, usize),
    decisions: &mut Vec<Decision>,
    start: (usize, usize),
) -> bool {
    // Follow already-placed pipes until we reach a '.'
    let mut visited = HashSet::new();
    visited.insert(*position);

    let next = loop {
        let Some(next) = next_position(current, *position, *from) else {
            //println!("no next position from {:?}", position);
            return false;
        };

        // The cell we are about to enter must connect back to us
        if next == start || current[next.0][next.1] != '.' {
            if next_position(current, next, *position).is_none() {
                //println!("{:?} does not connect back to {:?}", next, position);
                return false;
            }

            // Detect a cycle that does not return to the start
            if next != start && !visited.insert(next) {
                //println!("cycle detected at {:?}", next);
                return false;
            }

            *from = *position;
            *position = next;

            if next == start {
                return true; // Loop closed
            }

            continue;
        }

        break next;
    };

    //println!("next pos: {:?}", next);

    decisions.push(Decision {
        position: next,
        from: *position,
        remaining_symbols: vec!['|', '-', 'L', 'J', '7', 'F'],
    });

    let decision = decisions.last_mut().unwrap();

    if let Some(symbol) = choose_symbol(current, decision) {
        current[next.0][next.1] = symbol;
        //println!("new symbol: {}", symbol);
        *from = *position;
        *position = next;
        true
    } else {
        //println!("no compatible symbol at {:?}", next);
        current[next.0][next.1] = '.';
        decisions.pop();
        false
    }
}

fn backward_step(
    current: &mut Vec<Vec<char>>,
    position: &mut (usize, usize),
    from: &mut (usize, usize),
    decisions: &mut Vec<Decision>,
) -> bool {
    loop {
        let Some(decision) = decisions.last_mut() else {
            return false;
        };

        *position = decision.position;
        *from = decision.from;
        current[position.0][position.1] = '.';

        if let Some(symbol) = choose_symbol(current, decision) {
            current[position.0][position.1] = symbol;
            //println!("backtrack: new symbol {} at {:?}", symbol, position);
            return true;
        }

        //println!("no remaining symbols at {:?}", position);
        decisions.pop();
    }
}

fn loop_is_complete(
    matrix: &[Vec<char>],
    start: (usize, usize),
    start_from: (usize, usize),
) -> bool {
    let pipes = matrix
        .iter()
        .flatten()
        .filter(|&&c| c != '.' && c != '#')
        .count();

    let mut position = start;
    let mut from = start_from;
    let mut steps = 0;

    loop {
        let Some(next) = next_position(matrix, position, from) else {
            return false;
        };
        from = position;
        position = next;
        steps += 1;

        if position == start {
            return steps == pipes;
        }
        if steps > pipes {
            return false; // wandered into a cycle that doesn't include start
        }
    }
}

pub fn part2(input: &str) -> String {
    let input = fill_matrix(&read_matrix(input));
    let mut current = input.clone();

    loop {
        let next = fill_matrix(&current);

        if current == next {
            break;
        }
        current = next;
    }

    let start = (
        0,
        current[0]
            .iter()
            .position(|&c| c == '.')
            .unwrap()
            - 1,
    );
    let start_from = match &current[0][start.1] {
        '-' => (0, start.1 - 1),
        'F' => (1, start.1),
        _ => panic!("wrong start"),
    };
    println!(
        "start: (0, {}) at `{}`. Previous: (0, {}) at {}",
        start.1,
        &current[0][start.1],
        start.1 - 1,
        &current[0][start.1 - 1]
    );
    let mut decisions: Vec<Decision> = Vec::new();
    let mut position = start;
    let mut from = start_from;

    let mut iterations = 0;

    'search: loop {
        iterations += 1;

        if iterations % 100_000 == 0 {
            println!(
                "iterations: {}, decisions: {}, position: {:?}, from: {:?}",
                iterations,
                decisions.len(),
                position,
                from
            );
        }

        if forward_step(
            &mut current,
            &mut position,
            &mut from,
            &mut decisions,
            start,
        ) {
            if position != start {
                continue;
            }

            if loop_is_complete(&current, start, start_from) {
                break 'search;
            }

            println!("closed loop doesn't cover every pipe, backtracking");
        }

        if !backward_step(&mut current, &mut position, &mut from, &mut decisions) {
            break 'search;
        }
    }

    let _ = write_matrix(&current, "day09-partial.txt");
    matrix_to_string(&current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use itertools::Itertools;

    #[test]
    fn test_part1_1() {
        let input = vec![
            vec!['F', '-', '7', '#', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.'],
            vec!['F', '.', '.', '.', 'F', '.'],
            vec!['L', '.', '.', '7', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '#', '.', '.'],
        ];

        let expected = vec![
            vec!['F', '-', '7', '#', 'F', '7'],
            vec!['L', '.', '.', '.', '.', '.'],
            vec!['F', '.', '.', 'J', 'F', '.'],
            vec!['L', '.', '.', '7', '.', '.'],
            vec!['F', '.', '.', '.', '.', '.'],
            vec!['L', '-', 'J', '#', 'L', 'J'],
        ];

        let mut current = input.clone();

        loop {
            let next = fill_matrix(&current);

            if current == next {
                break;
            }
            current = next;
        }

        assert_eq!(current, expected);
    }

    #[test]
    fn test_part1_2() {
        let input = vec![
            vec!['.', '.', '.', '.', '.', '.', '.', '.', '.', '.'],
            vec!['.', '|', '.', 'F', '.', '.', '|', '.', '.', '.'],
            vec!['.', '.', '|', '.', '.', '.', '.', '-', '.', '.'],
            vec!['.', '.', '.', 'L', '.', 'F', '-', '.', '.', 'J'],
            vec!['L', '.', '.', '.', '#', '.', '.', '.', '-', '.'],
            vec!['.', '.', '.', '.', '.', '-', '.', '.', '.', '|'],
            vec!['.', '.', '7', '#', 'L', '.', '.', '|', '.', '.'],
            vec!['|', '.', '.', '.', '.', '.', '.', '.', '.', '.'],
            vec!['.', '.', '|', '|', '.', '.', '-', '.', '-', '.'],
            vec!['.', '.', '.', '.', '.', '.', '.', '.', '.', '.'],
        ];

        let expected = vec![
            vec!['F', '7', 'F', '-', '.', '.', '.', '.', '.', '7'],
            vec!['|', '|', '|', 'F', '.', '.', '|', 'L', '.', '.'],
            vec!['.', '.', '|', '|', 'F', 'J', 'L', '-', '.', '.'],
            vec!['.', '.', '.', 'L', 'J', 'F', '-', '.', '.', 'J'],
            vec!['L', '.', '.', '7', '#', 'L', '.', '.', '-', '7'],
            vec!['F', '.', '.', 'J', 'F', '-', '.', 'F', '7', '|'],
            vec!['|', 'F', '7', '#', 'L', '.', '.', '|', '|', '|'],
            vec!['|', '|', '|', 'F', '.', '.', '.', 'J', 'L', 'J'],
            vec!['|', '|', '|', '|', '.', '.', '-', '-', '-', '7'],
            vec!['L', 'J', 'L', 'J', 'L', '-', '-', '-', '-', 'J'],
        ];

        let mut current = input.clone();

        loop {
            let next = fill_matrix(&current);

            if current == next {
                break;
            }
            current = next;
        }

        assert_eq!(current, expected);
    }

    #[test]
    fn test_part1_3() {
        let input = vec![
            vec!['F', '7', 'F', '-', '.', '.', '.', '.', '.', '7'],
            vec!['|', '|', '|', 'F', '.', '.', '|', 'L', '.', '.'],
            vec!['.', '.', '|', '|', 'F', 'J', 'L', '-', '.', '.'],
            vec!['.', '.', '.', 'L', 'J', 'F', '-', '.', '.', 'J'],
            vec!['L', '.', '.', '7', '#', 'L', '.', '.', '-', '7'],
            vec!['F', '.', '.', 'J', 'F', '-', '.', 'F', '7', '|'],
            vec!['|', 'F', '7', '#', 'L', '.', '.', '|', '|', '|'],
            vec!['|', '|', '|', 'F', '.', '.', '.', 'J', 'L', 'J'],
            vec!['|', '|', '|', '|', '.', '.', '-', '-', '-', '7'],
            vec!['L', 'J', 'L', 'J', 'L', '-', '-', '-', '-', 'J'],
        ];

        assert_eq!(print_time(&input), 1853455);
    }

    #[test]
    fn test_part1_4() {
        let input = vec![
            vec!['F', '-', '7'],
            vec!['|', '#', '|'],
            vec!['L', '-', 'J'],
        ];

        assert_eq!(print_time(&input), 50104);
    }

    #[test]
    fn test_part1_9() {
        let input = r"
        ..........
        .|.F..|...
        ..|....-..
        ...L.F-..J
        L...#...-.
        .....-...|
        ..7#L..|..
        |.........
        ..||..-.-.
        ..........";

        assert_eq!(part1(input), 1853455);
    }

    #[test]
    fn test_part2_1() {
        let input = r"
        ..........
        .|.F..|...
        ..|....-..
        ...L.F-..J
        L...#...-.
        .....-...|
        ..7#L..|..
        |.........
        ..||..-.-.
        ..........";

        let expected = r"
            F7F-7F7F-7
            |||FJ||L7|
            ||||FJL-J|
            |LJLJF---J
            L--7#L---7
            F--JF-7F7|
            |F7#L7||||
            |||F7|LJLJ
            |||||L---7
            LJLJL----J";

        assert_eq!(
            part2(input),
            expected
                .trim()
                .lines()
                .map(|l| l.trim())
                .into_iter()
                .join("\n")
        );
    }
}
