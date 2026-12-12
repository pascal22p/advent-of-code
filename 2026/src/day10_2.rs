use crate::common::read_matrix;
use crate::day10::find_locations;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

type Position = (usize, usize);
type State = Vec<Position>;

pub fn move_robots(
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

fn heuristic(state: &State, distances: &[HashMap<Position, usize>]) -> Option<usize> {
    // Each robot has its own distance map.
    // We take the maximum because all robots move simultaneously.
    //
    // If a position is not in its robot's distance map,
    // that robot cannot reach its shelter.
    // calculate the distance from shelter for all robots independently
    // The maximum distance is the minimum you can achieve using a synchronous move
    state
        .iter()
        .zip(distances)
        .map(|(position, distances)| distances.get(position).copied())
        .collect::<Option<Vec<_>>>()?
        .into_iter()
        .max()
}

// Returns the shortest instruction sequence, if one exists.
#[allow(clippy::needless_pass_by_value)]
#[allow(clippy::question_mark)]
#[allow(clippy::manual_let_else)]
fn astar_all(map: &[Vec<char>], starts: Vec<Position>, ends: Vec<Position>) -> Option<String> {
    // --------------------------------------------------
    // 1. Precompute individual distances to each shelter
    // --------------------------------------------------

    // Run BFS from each shelter.
    // Because ordinary grid movement is reversible, this gives
    // the shortest distance from every position to that shelter.
    //
    // IMPORTANT: starts[i] and ends[i] must belong to the
    // same section (the same robot).
    let distances: Vec<HashMap<Position, usize>> = ends
        .iter()
        .map(|&end| bfs(map, end))
        .collect();

    // --------------------------------------------------
    // 2. Initialise A*
    // --------------------------------------------------

    // Possible instructions and their corresponding characters.
    let directions = [((0, 1), 'R'), ((0, -1), 'L'), ((1, 0), 'D'), ((-1, 0), 'U')];

    // A BinaryHeap retrieves the element with the highest priority first.
    // Reverse makes it behave as a min-heap, retrieving the lowest value first.
    //
    // Each entry contains:
    // (estimated total cost (f = g + h), actual cost (g), state)
    let mut queue: BinaryHeap<Reverse<(usize, usize, State)>> = BinaryHeap::new();

    // g_score stores the actual cost of reaching each state from the starting state.
    let mut g_score: HashMap<State, usize> = HashMap::new();

    // For each state, remember:
    // (previous state, instruction used to reach it).
    let mut came_from: HashMap<State, (State, char)> = HashMap::new();

    // Initial state.
    // let start_h = heuristic(&starts, &distances)?; is equivalent to the below:
    let start_h = match heuristic(&starts, &distances) {
        Some(value) => value,
        None => return None,
    };

    g_score.insert(starts.clone(), 0);
    queue.push(Reverse((start_h, 0, starts)));

    // --------------------------------------------------
    // 3. Main A* loop
    // --------------------------------------------------

    while let Some(Reverse((_, distance, currents))) = queue.pop() {
        // A state may have been inserted more than once.
        // Ignore entries that no longer represent the best path.
        // If the distance in the heap is not the currently recorded best distance, skip it.
        if g_score.get(&currents) != Some(&distance) {
            continue;
        }

        // Have all robots reached their own shelters?
        if currents
            .iter()
            .zip(&ends)
            .all(|(a, b)| a == b)
        {
            // Reconstruct the instruction sequence.
            let mut instructions = Vec::new();
            let mut current = currents;

            while let Some((previous, instruction)) = came_from.remove(&current) {
                instructions.push(instruction);
                current = previous;
            }

            instructions.reverse();

            return Some(instructions.into_iter().collect());
        }

        // Try all four possible broadcast instructions.
        for (direction, instruction) in directions {
            // Move every robot simultaneously.
            let next = move_robots(map, &currents, direction);

            // One more instruction has been executed.
            let tentative_g = distance + 1;

            // Check whether we have found a better path to this state.
            let is_better = g_score
                .get(&next)
                .is_none_or(|&previous_g| tentative_g < previous_g);

            if !is_better {
                continue;
            }

            // Calculate the heuristic for the new state.
            let Some(h) = heuristic(&next, &distances) else {
                // At least one robot cannot reach its shelter.
                continue;
            };

            // Remember the better path.
            g_score.insert(next.clone(), tentative_g);

            came_from.insert(next.clone(), (currents.clone(), instruction));

            // A* priority = actual cost + estimated remaining cost.
            let f_score = tentative_g + h;

            queue.push(Reverse((f_score, tentative_g, next)));
        }
    }

    // No solution exists.
    None
}

#[allow(dead_code)]
fn validate_instructions(
    map: &[Vec<char>],
    starts: &[Position],
    ends: &[Position],
    instructions: &str,
) -> bool {
    let mut currents = starts.to_vec();

    for instruction in instructions.chars() {
        let direction = match instruction {
            'R' => (0, 1),
            'L' => (0, -1),
            'D' => (1, 0),
            'U' => (-1, 0),
            _ => return false,
        };

        currents = move_robots(map, &currents, direction);
    }

    currents == ends
}

pub fn part2(input: &str) -> usize {
    input
        .split("\n\n")
        .map(|block| {
            let map = read_matrix(block);
            let starts = find_locations(&map, '@');
            let ends = find_locations(&map, 'S');
            let result = astar_all(&map, starts.clone(), ends.clone());

            match result {
                None => panic!("No solution found"),
                Some(instructions) => {
                    assert!(validate_instructions(&map, &starts, &ends, &instructions));
                    instructions.len()
                }
            }
        })
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part2_1() {
        let input = vec![
            "#########################################################################"
                .chars()
                .collect(),
            "#@..#.#@#...#@....#@..#.#@....#@..#.#@....#@#...#@....#@....#@....#@....#"
                .chars()
                .collect(),
            "#.###.#.###.#####.#.#.#.#.###.#.###.#.#####.#.#.#.###.#####.#.#.###.###.#"
                .chars()
                .collect(),
            "#...#.#.#...#...#.#.#.#.#...#.#.....#.....#...#.#.#...#.#...#.#...#.#...#"
                .chars()
                .collect(),
            "###.#.#.#.#.#.#.#.#.###.###.###.#####.###.#####.#.#.#.#.#.#.#####.#.#.###"
                .chars()
                .collect(),
            "#....S#...#S#.#..S#....S#....S#....S#.#..S#....S#.#.#S#...#S#....S#.#..S#"
                .chars()
                .collect(),
            "#########################################################################"
                .chars()
                .collect(),
        ];

        let starts = vec![
            (1, 1),
            (1, 7),
            (1, 13),
            (1, 19),
            (1, 25),
            (1, 31),
            (1, 37),
            (1, 43),
            (1, 49),
            (1, 55),
            (1, 61),
            (1, 67),
        ];
        let ends = vec![
            (5, 5),
            (5, 11),
            (5, 17),
            (5, 23),
            (5, 29),
            (5, 35),
            (5, 41),
            (5, 47),
            (5, 53),
            (5, 59),
            (5, 65),
            (5, 71),
        ];

        if let Some(instructions) = astar_all(&input, starts.clone(), ends.clone()) {
            println!("Instructions: {instructions}");
            println!("Minimum: {}", instructions.len());

            assert!(validate_instructions(&input, &starts, &ends, &instructions));
        } else {
            println!("No solution found");
            assert!(false, "No solution found");
        }
    }

    #[test]
    fn test_part2_2() {
        let input = vec![
            "#########################"
                .chars()
                .collect(),
            "#@..#...#@....#.#@......#"
                .chars()
                .collect(),
            "#.#.#.#.#.#####.#.#.#####"
                .chars()
                .collect(),
            "#.#...#.#.#.....#.#.....#"
                .chars()
                .collect(),
            "#.#######.#.###.#.#####.#"
                .chars()
                .collect(),
            "#...#...#.#...#.#.#...#.#"
                .chars()
                .collect(),
            "#.#.#.###.###.#.#.###.#.#"
                .chars()
                .collect(),
            "#.#....S#.....#S#...#..S#"
                .chars()
                .collect(),
            "#########################"
                .chars()
                .collect(),
        ];

        let starts = vec![(1, 1), (1, 9), (1, 17)];
        let ends = vec![(7, 7), (7, 15), (7, 23)];

        if let Some(instructions) = astar_all(&input, starts, ends) {
            println!(
                "Instructions (solution): {instructions} (RRRLDLLDDDDRRDDRRRRUULLLUURRRRDDDD)"
            );
            println!("Minimum: {}", instructions.len());
            assert_eq!(instructions.len(), 34);
        } else {
            println!("No solution found");
            assert!(false, "No solution found");
        }
    }
}
