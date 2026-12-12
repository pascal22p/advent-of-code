use crate::common::{read_matrix, write_matrix};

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

pub fn fill_matrix(matrix: &[Vec<char>]) -> Vec<Vec<char>> {
    let mut new_matrix = matrix.to_owned();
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
            new_matrix[0][j] = resolve(matrix[1][j], matrix[0][j + 1], '#', matrix[0][j - 1]);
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
            );
        }
    }

    // first column
    for j in 1..rows - 1 {
        if matrix[j][0] == '.' {
            new_matrix[j][0] = resolve(matrix[j + 1][0], matrix[j][1], matrix[j - 1][0], '#');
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
            );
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
                );
            }
        }
    }

    new_matrix
}

#[allow(clippy::needless_range_loop)]
pub fn print_time(matrix: &[Vec<char>]) -> usize {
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

    let _ = write_matrix(&current, "day09-before.txt");

    print_time(&current)
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
