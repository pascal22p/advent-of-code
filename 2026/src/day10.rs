use crate::common::read_matrix;
use std::collections::{HashMap, HashSet, VecDeque};

fn bfs(map: &[Vec<char>], start: (usize, usize)) -> HashMap<(usize, usize), usize> {
    let mut distances = HashMap::new();
    distances.insert(start, 0);
    let mut queue = VecDeque::new();
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        let new_dist = distances[&current] + 1;
        if current.0 > 0
            && map[current.0 - 1][current.1] != '#'
            && !distances.contains_key(&(current.0 - 1, current.1))
        {
            queue.push_back((current.0 - 1, current.1));
            distances.insert((current.0 - 1, current.1), new_dist);
        }
        if current.1 > 0
            && map[current.0][current.1 - 1] != '#'
            && !distances.contains_key(&(current.0, current.1 - 1))
        {
            queue.push_back((current.0, current.1 - 1));
            distances.insert((current.0, current.1 - 1), new_dist);
        }
        if current.1 < map[0].len() - 1
            && map[current.0][current.1 + 1] != '#'
            && !distances.contains_key(&(current.0, current.1 + 1))
        {
            queue.push_back((current.0, current.1 + 1));
            distances.insert((current.0, current.1 + 1), new_dist);
        }
        if current.0 < map.len() - 1
            && map[current.0 + 1][current.1] != '#'
            && !distances.contains_key(&(current.0 + 1, current.1))
        {
            queue.push_back((current.0 + 1, current.1));
            distances.insert((current.0 + 1, current.1), new_dist);
        }
    }
    distances
}

#[allow(clippy::needless_range_loop)]
pub fn find_locations(map: &[Vec<char>], symbol: char) -> Vec<(usize, usize)> {
    let mut result = Vec::new();
    for i in 0..map.len() {
        for j in 0..map[0].len() {
            if map[i][j] == symbol {
                result.push((i, j));
            }
        }
    }
    result
}

pub fn sum_dist(input: &str) -> usize {
    let map = read_matrix(input);
    //print_matrix(&map);
    let ends = find_locations(&map, 'S');
    //println!("ends: {ends:?}");
    let distances = find_locations(&map, '@')
        .into_iter()
        .map(|start| {
            let result = bfs(&map, start);

            *result
                .iter()
                .find(|(loc, _)| ends.contains(loc))
                .map(|(_, dist)| {
                    //println!("loc: {loc:?}. dist: {dist}");
                    dist
                })
                .unwrap()
        });
    //println!("distance: {distances:?}");
    distances.sum::<usize>()
}

pub fn move_robot(
    map: &[Vec<char>],
    robots: &[(usize, usize)],
    direction: (isize, isize),
) -> Vec<(usize, usize)> {
    robots
        .iter()
        .map(|&(row, col)| {
            let next_row = row.cast_signed() + direction.0;
            let next_col = col.cast_signed() + direction.1;

            if next_row < 0 || next_col < 0 {
                return (row, col);
            }

            let next = (next_row.cast_unsigned(), next_col.cast_unsigned());

            if map[next.0][next.1] == '#' {
                (row, col)
            } else {
                next
            }
        })
        .collect()
}

fn bfs_all(
    map: &[Vec<char>],
    starts: Vec<(usize, usize)>,
    ends: Vec<(usize, usize)>,
) -> Option<usize> {
    let ends: HashSet<_> = ends.into_iter().collect();

    let mut visited = HashSet::new();
    visited.insert(starts.clone());

    let mut queue = VecDeque::new();
    queue.push_back((starts, 0));

    let directions = [(0, 1), (0, -1), (1, 0), (-1, 0)];

    //let start_time = std::time::Instant::now();
    //let mut i = 0;

    while let Some((currents, distance)) = queue.pop_front() {
        //i += 1;
        //if i % 1_000_000 == 0 {
        //    println!(
        //        "I: {i}, queue: {}, visited: {}, elapsed: {:?}",
        //        queue.len(),
        //        visited.len(),
        //        start_time.elapsed()
        //    );
        //}

        if currents
            .iter()
            .all(|position| ends.contains(position))
        {
            return Some(distance);
        }

        for direction in directions {
            let next = move_robot(map, &currents, direction);

            if visited.insert(next.clone()) {
                queue.push_back((next, distance + 1));
            }
        }
    }

    None
}

pub fn part1(input: &str) -> usize {
    input
        .split("\n\n")
        .map(sum_dist)
        .product()
}

#[allow(dead_code)]
pub fn part2(input: &str) -> usize {
    input
        .split("\n\n")
        .map(|block| {
            let map = read_matrix(block);
            let starts = find_locations(&map, '@');
            let ends = find_locations(&map, 'S');
            let result = bfs_all(&map, starts, ends).unwrap();
            //println!("result: {result}");
            result
        })
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        let input = r"
            #########################
            #@..#...#@....#.#@......#
            #.#.#.#.#.#####.#.#.#####
            #.#...#.#.#.....#.#.....#
            #.#######.#.###.#.#####.#
            #...#...#.#...#.#.#...#.#
            #.#.#.###.###.#.#.###.#.#
            #.#....S#.....#S#...#..S#
            #########################";
        assert_eq!(sum_dist(input), 48);
    }

    #[test]
    fn test_part1_2() {
        let input = r"
            ###################
            #@#...#@....#@....#
            #.#.#.#.###.#.#####
            #...#.#.#.#.#.#...#
            #.#####.#.#.#.#.#.#
            #....S#...#S#...#S#
            ###################";
        assert_eq!(sum_dist(input), 28);
    }

    #[test]
    fn test_part1_3() {
        let input = r"
            ###################
            #@#...#@....#@....#
            #.#.#.#.###.#.#####
            #...#.#.#.#.#.#...#
            #.#####.#.#.#.#.#.#
            #....S#...#S#...#S#
            ###################

            #########################
            #@..#.#@....#@..#.#@....#
            #.###.#.#####.#.#.#####.#
            #.....#.#...#.#.#.#.#...#
            #####.#.#.###.###.#.#.###
            #....S#....S#....S#....S#
            #########################

            #########################
            #@..#...#@....#.#@......#
            #.#.#.#.#.#####.#.#.#####
            #.#...#.#.#.....#.#.....#
            #.#######.#.###.#.#####.#
            #...#...#.#...#.#.#...#.#
            #.#.#.###.###.#.#.###.#.#
            #.#....S#.....#S#...#..S#
            #########################";
        assert_eq!(part1(input), 48384);
    }
    /*
        #[test]
        fn test_part2_1() {
            let input = r"
            ###################
            #@#...#@....#@....#
            #.#.#.#.###.#.#####
            #...#.#.#.#.#.#...#
            #.#####.#.#.#.#.#.#
            #....S#...#S#...#S#
            ###################

            #########################
            #@..#.#@....#@..#.#@....#
            #.###.#.#####.#.#.#####.#
            #.....#.#...#.#.#.#.#...#
            #####.#.#.###.###.#.#.###
            #....S#....S#....S#....S#
            #########################

            #########################
            #@..#...#@....#.#@......#
            #.#.#.#.#.#####.#.#.#####
            #.#...#.#.#.....#.#.....#
            #.#######.#.###.#.#####.#
            #...#...#.#...#.#.#...#.#
            #.#.#.###.###.#.#.###.#.#
            #.#....S#.....#S#...#..S#
            #########################";

            assert_eq!(part2(input), 0);
        }
    */
    #[test]
    fn test_part2_2() {
        let input = vec![
            vec![
                '#', '#', '#', '#', '#', '#', '#', '#', '#', '#', '#', '#', '#', '#', '#', '#',
                '#', '#', '#',
            ],
            vec![
                '#', '@', '#', '.', '.', '.', '#', '@', '.', '.', '.', '.', '#', '@', '.', '.',
                '.', '.', '#',
            ],
            vec![
                '#', '.', '#', '.', '#', '.', '#', '.', '#', '#', '#', '.', '#', '.', '#', '#',
                '#', '#', '#',
            ],
            vec![
                '#', '.', '.', '.', '#', '.', '#', '.', '#', '.', '#', '.', '#', '.', '#', '.',
                '.', '.', '#',
            ],
            vec![
                '#', '.', '#', '#', '#', '#', '#', '.', '#', '.', '#', '.', '#', '.', '#', '.',
                '#', '.', '#',
            ],
            vec![
                '#', '.', '.', '.', '.', 'S', '#', '.', '.', '.', '#', 'S', '#', '.', '.', '.',
                '#', 'S', '#',
            ],
            vec![
                '#', '#', '#', '#', '#', '#', '#', '#', '#', '#', '#', '#', '#', '#', '#', '#',
                '#', '#', '#',
            ],
        ];

        let starts = vec![(1, 1), (1, 7), (1, 13)];
        let ends = vec![(5, 5), (5, 11), (5, 17)];

        assert_eq!(bfs_all(&input, starts, ends), Some(21));
    }

    /*
    #[test]
    fn test_part2_3() {
        let input = vec![
            "#########################################################################".chars().collect(),
            "#@..#.#@#...#@....#@..#.#@....#@..#.#@....#@#...#@....#@....#@....#@....#".chars().collect(),
            "#.###.#.###.#####.#.#.#.#.###.#.###.#.#####.#.#.#.###.#####.#.#.###.###.#".chars().collect(),
            "#...#.#.#...#...#.#.#.#.#...#.#.....#.....#...#.#.#...#.#...#.#...#.#...#".chars().collect(),
            "###.#.#.#.#.#.#.#.#.###.###.###.#####.###.#####.#.#.#.#.#.#.#####.#.#.###".chars().collect(),
            "#....S#...#S#.#..S#....S#....S#....S#.#..S#....S#.#.#S#...#S#....S#.#..S#".chars().collect(),
            "#########################################################################".chars().collect(),
        ];
        let starts = vec![(1, 1), (1, 7), (1, 13), (1, 19), (1, 25), (1, 31), (1, 37), (1, 43), (1, 49), (1, 55), (1, 61), (1, 67)];
        let ends = vec![(5, 5), (5, 11), (5, 17), (5, 23), (5, 29), (5, 35), (5, 41), (5, 47), (5, 53), (5, 59), (5, 65), (5, 71)];

        assert_eq!(bfs_all(&input, starts, ends), Some(0));
    }
     */
}
