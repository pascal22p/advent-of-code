use crate::common::read_matrix;

pub fn check_coordinates(
    matrix: &[Vec<i32>],
    mut coordinates: impl Iterator<Item = (usize, usize)>,
) -> bool {
    coordinates.all(|(x, y)| matrix[x][y] == 1)
}

pub fn walk(matrix: &[Vec<i32>], coordinates: &[(usize, usize)]) -> i32 {
    let mut matches = 0;
    let max_x = coordinates
        .iter()
        .map(|(x, _)| x)
        .max()
        .unwrap();
    let max_y = coordinates
        .iter()
        .map(|(_, y)| y)
        .max()
        .unwrap();

    for i in 0..matrix.len() - max_x {
        for j in 0..matrix[0].len() - max_y {
            let translated_coordinates = coordinates
                .iter()
                .map(|(x, y)| (x + i, y + j));

            if check_coordinates(matrix, translated_coordinates) {
                matches += 1;
            }
        }
    }
    matches
}

pub fn generate_squares(size: usize) -> impl Iterator<Item = Vec<(usize, usize)>> {
    (1..size).map(|x| vec![(0, 0), (0, x), (x, 0), (x, x)])
}

pub fn generate_vector(i: usize) -> impl Iterator<Item = (usize, usize)> {
    (1..i).flat_map(move |x| {
        (1..i)
            .filter(move |&y| x + y < i)
            .map(move |y| (x, y))
    })
}

pub fn read_matrix_into_i32(input: &str) -> Vec<Vec<i32>> {
    read_matrix(input)
        .into_iter()
        .map(|row| {
            row.into_iter()
                .map(|col| i32::from(col == '#'))
                .collect::<Vec<i32>>()
        })
        .collect::<Vec<Vec<i32>>>()
}

pub fn part1(input: &str) -> i32 {
    let matrix = read_matrix_into_i32(input);

    generate_squares(matrix.len())
        .map(|corners| walk(&matrix, &corners))
        .sum()
}

pub fn square_coordinates(dx: usize, dy: usize) -> Vec<(usize, usize)> {
    vec![(dy, 0), (dx + dy, dy), (dx, dy + dx), (0, dx)]
}

pub fn part2(input: &str) -> i32 {
    let matrix = read_matrix_into_i32(input);

    part1(input)
        + generate_vector(matrix.len())
            .map(|(dx, dy)| {
                let corners = square_coordinates(dx, dy);
                if corners
                    .iter()
                    .all(|&(x, y)| x < matrix.len() && y < matrix[0].len())
                {
                    walk(&matrix, &corners)
                } else {
                    0
                }
            })
            .sum::<i32>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = r"
        #...#
        .....
        .....
        .....
        #...#";

    const INPUT2: &str = r"
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#";

    const INPUT3: &str = r"
        #####
        #####
        #####
        #####
        #####";

    const INPUT4: &str = r"
        .#...
        ....#
        .....
        #....
        ...#.";

    const INPUT5: &str = r"
        ....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....";

    const INPUT6: &str = r"
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..";

    const INPUT7: &str = r"
        #######
        #######
        #######
        #######
        #######
        #######
        #######";

    #[test]
    fn test_part1_1() {
        assert_eq!(part1(INPUT1), 1);
    }

    #[test]
    fn test_part1_2() {
        assert_eq!(part1(INPUT2), 1);
    }

    #[test]
    fn test_part1_3() {
        assert_eq!(part1(INPUT3), 30);
    }

    #[test]
    fn test_part1_5() {
        let matrix = read_matrix_into_i32(INPUT1);
        let coordinates: Vec<(usize, usize)> = vec![(0, 0), (0, 4), (4, 0), (4, 4)];
        assert_eq!(walk(&matrix, &coordinates), 1);
    }

    #[test]
    fn test_part1_6() {
        let matrix = read_matrix_into_i32(INPUT1);
        let coordinate = vec![(0, 0), (0, 4), (4, 0), (4, 4)].into_iter();
        assert!(check_coordinates(&matrix, coordinate));
    }

    #[test]
    fn test_part2_2() {
        assert_eq!(
            generate_vector(5).collect::<Vec<_>>(),
            vec![(1, 1), (1, 2), (1, 3), (2, 1), (2, 2), (3, 1)]
        );
    }

    #[test]
    fn test_part2_3() {
        assert_eq!(part2(INPUT7), 196);
    }

    #[test]
    fn test_part2_4() {
        assert_eq!(part2(INPUT4), 1);
    }

    #[test]
    fn test_part2_5() {
        assert_eq!(part2(INPUT5), 1);
    }

    #[test]
    fn test_part2_6() {
        assert_eq!(part2(INPUT6), 6);
    }

    #[test]
    fn test_part2_7() {
        assert_eq!(part2(INPUT2), 5);
    }
}
