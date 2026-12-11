pub fn make_pasword(seed: &str, start: usize, length: usize) -> String {
    let mut hash = String::from(seed);
    let mut i = 0;
    while hash.len() < start + length {
        let append = hash[i..=2 * i]
            .chars()
            .rev()
            .collect::<String>();

        if seed == "abcde" {
            match i {
                0 => assert_eq!(append, "a"),
                1 => assert_eq!(append, "cb"),
                2 => assert_eq!(append, "edc"),
                3 => assert_eq!(append, "caed"),
                _ => {}
            }
        }

        hash.push_str(&append);

        if seed == "abcde" {
            match i {
                0 => assert_eq!(hash, "abcdea"),
                1 => assert_eq!(hash, "abcdeacb"),
                2 => assert_eq!(hash, "abcdeacbedc"),
                3 => assert_eq!(hash, "abcdeacbedccaed"),
                4 => assert_eq!(hash, "abcdeacbedccaedebcae"),
                _ => {}
            }
        }

        i += 1;
    }
    hash[start - 1..(start + length - 1)].to_string()
}

pub fn find_iteration_m(start: usize, seed_length: usize) -> usize {
    // the hash grows by n(n+1)/2 from each iteration n
    let mut n = 0;
    while start >= seed_length + n * (n + 1) / 2 {
        n += 1;
    }
    n
}

pub fn reverse_position(start_position: usize, seed_length: usize) -> usize {
    let mut current = start_position;

    while current >= seed_length {
        let n = find_iteration_m(current, seed_length);

        // Length of the string after step n, and before step n
        let l_n = seed_length + (n + 1) * n / 2;
        let l_n_minus_1 = l_n - n;

        // 0-indexed: the block appended by step n occupies l_n_minus_1 .. l_n - 1
        let pos_in_window = current - l_n_minus_1;

        /*
         * Step n copies the n letters at 0-indexed positions n-1 ..= 2n-2
         * and appends them in reverse.
         *
         *                                          L_n-1          L_n
         * index:        0   1   2   3   4   5   6   7  |  8   9   10
         * string:       a   b   c   d   e   a   c   b  |  e   d   c
         *                       └───window───┘          └──block n──┘
         *                      (n letters starting     (appended, reversed)
         *                       at index n-1 = 2)
         *
         * next = (n - 1)         + n     - 1        - pos_in_block
         *        └ window_start    └ window length  └ reverse the position in the window
         *                                 └ last letter of window
         */
        current = 2 * (n - 1) - pos_in_window;
    }

    current
}

pub fn part1(seed: &str, start: usize, length: usize) -> String {
    make_pasword(seed, start, length)
}

pub fn part2(seed: &str, start: usize, length: usize) -> String {
    let mut password = String::new();

    for pos in (start - 1)..(start + length - 1) {
        let result = reverse_position(pos, seed.len());
        password.push(seed.chars().nth(result).unwrap());
    }

    password
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        assert_eq!(make_pasword("abcde", 60, 8), "dceacbed");
    }

    #[test]
    fn test_part1_2() {
        assert_eq!(find_iteration_m(60, 5), 11);
    }

    #[test]
    fn test_part1_3() {
        assert_eq!(reverse_position(65, 5), 4);
    }

    #[test]
    fn test_part2_1() {
        assert_eq!(part2("abcde", 60, 8), "dceacbed");
    }

    #[test]
    fn test_part2_2() {
        assert_eq!(part2("abcde", 100_000_000_000_060, 8), "edebcaac");
    }
}
