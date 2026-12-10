use std::collections::HashMap;
use std::hash::Hash;
use std::{fmt::Display, fs};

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

pub(crate) fn read_matrix(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.trim().chars().collect())
        .collect()
}

#[allow(dead_code)]
pub(crate) fn print_matrix<A: std::fmt::Display>(matrix: &[Vec<A>]) {
    for row in matrix {
        for col in row {
            print!("{} ", col);
        }
        println!();
    }
}

pub fn write_matrix<A: Display>(matrix: &[Vec<A>], path: &str) -> std::io::Result<()> {
    let content = matrix
        .iter()
        .map(|row| {
            row.iter()
                .map(ToString::to_string)
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");

    fs::write(path, content)
}

pub fn matrix_to_string<A: Display>(matrix: &[Vec<A>]) -> String {
    matrix
        .iter()
        .map(|row| {
            row.iter()
                .map(ToString::to_string)
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
