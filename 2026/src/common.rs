use std::collections::HashMap;
use std::hash::Hash;

pub(crate) fn frequency_distribution<A>(characters: impl Iterator<Item = A>) -> HashMap<A, usize>
where
    A: Eq + Hash,
{
    let mut frequencies = HashMap::new();

    for character in characters {
        *frequencies.entry(character).or_insert(0) += 1;
    }

    frequencies
}
