use crate::common::read_matrix;
use std::collections::{HashMap, VecDeque};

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

pub fn part1(input: &str) -> usize {
    input
        .split("\n\n")
        .map(sum_dist)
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
}
