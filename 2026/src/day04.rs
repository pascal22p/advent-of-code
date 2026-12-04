use itertools::Itertools;

#[allow(dead_code)]
const COLOURS: [char; 6] = ['r', 'g', 'b', 'y', 'o', 'v'];

pub fn find_minimum_pattern(barcode: &str) -> String {
    let chars: Vec<char> = barcode.chars().collect();

    // Try pattern lengths in ascending order.
    // The first valid pattern we find is therefore the shortest one.
    for length in 1..=chars.len() {
        // Split the barcode into chunks of the candidate pattern length.
        // Each chunk represents one repetition of the pattern.
        // The last chunk may be shorter if the barcode length isn't
        // an exact multiple of the candidate length.
        let chunks: Vec<&[char]> = chars.chunks(length).collect();

        // Check each position (column) independently across all chunks.
        // A valid pattern requires all non-'?' characters in a column
        // to agree. '?' acts as a wildcard and can match any character.
        //
        // For example, with chunks ["ab?", "a?c", "abc"]:
        //
        //   a a a  -> a
        //   b ? b  -> b
        //   ? c c  -> c
        //
        // The resulting pattern would be "abc".
        let columns: Vec<Vec<char>> = (0..length)
          .map(|i| {
              chunks
                .iter()
                // Get the character at position i from each chunk.
                // get() also handles the potentially shorter last chunk.
                .filter_map(|chunk| chunk.get(i))
                // Ignore wildcards: they don't constrain the pattern.
                .filter(|&&c| c != '?')
                .copied()
                // Keep only distinct characters.
                // If more than one remains, this position is a conflict.
                .unique()
                .collect()
          })
          .collect();

        // The candidate length is valid if every column contains
        // at most one distinct non-wildcard character.
        if columns.iter().all(|col: &Vec<char>| col.len() <= 1) {
            // Reconstruct the pattern:
            // - Use the only known character if one exists.
            // - Use '?' if the position was entirely wildcard characters.
            return columns
              .iter()
              .map(|col| col.first().copied().unwrap_or('?'))
              .collect()
        } else {
            // At least one position contains conflicting characters.
            // Try the next longer candidate pattern.
            continue
        }
    }

    String::new()
}

pub fn part1(input: &str) -> i32 {
    let _total = input.lines().count();

    input
      .lines()
      .filter(|line| !line.trim().is_empty())
      .enumerate()
      .map(|(_index, line)| {
          let pattern = find_minimum_pattern(line.trim());
          //println!("{}/{}: Barcode: {}, pattern: {}", index + 1, total, line.trim(), pattern);
          pattern.len() as i32
      })
      .sum()
}

pub fn part2(input: &str) -> i32 {
    let long_barcode = input.lines().map(|l| l.trim()).collect::<String>();

    find_minimum_pattern(long_barcode.trim()).len() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(dead_code)]
    const INPUT1: &str = r"
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???";

    const INPUT2: &str = r"
    rro??
    ?g
    ?g???
    ??r?????
    ??g?
    ??
    yy?v?o
    ???v
    b?g??
    ?y??v?or
    ????r?o
    ??
    ?????
    ?r??v?r";

    #[test]
    fn test_part1_11() {
        assert_eq!(find_minimum_pattern("rog???v"), "rog???v");
    }

    #[test]
    fn test_part1_12() {
        assert_eq!(find_minimum_pattern("??b?????"), "b");
    }

    #[test]
    fn test_part1_13() {
        assert_eq!(find_minimum_pattern("rgbrgbrgbr"), "rgb");
    }

    #[test]
    fn test_part1_21() {
        assert_eq!(part1(INPUT1), 16);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT2), 16);
    }
}
