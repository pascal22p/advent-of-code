use std::collections::HashMap;
use std::hash::Hash;

pub(crate) fn frequency_distribution<A>(characters: impl Iterator<Item = A>) -> HashMap<A, usize>
where
    A: Eq + Hash,
{
    let mut frequencies = HashMap::new();

    for character in characters {
        *frequencies
            .entry(character)
            .or_insert(0) += 1;
    }

    frequencies
}

pub(crate) fn read_matrix(input: &str) -> Vec<Vec<i32>> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.trim()
                .chars()
                .map(|c| i32::from(c == '#'))
                .collect()
        })
        .collect()
}

#[allow(dead_code)]
pub(crate) fn print_matrix(matrix: &[Vec<i32>]) {
    for row in matrix {
        for &col in row {
            print!("{col} ");
        }
        println!();
    }
}
