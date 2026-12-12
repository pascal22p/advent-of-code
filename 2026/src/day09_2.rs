use crate::common::{read_matrix, write_matrix};

// Each pipe shape is represented by a single bit in a u8.
// This allows a cell's possible shapes to be stored as a bitmask.
//
// For example, HORIZONTAL | VERTICAL means that the cell
// can contain either a horizontal or a vertical pipe.

const HORIZONTAL: u8 = 1 << 0; // -
const VERTICAL: u8 = 1 << 1; // |
const L: u8 = 1 << 2; // Up + right
const J: u8 = 1 << 3; // Up + left
const SEVEN: u8 = 1 << 4; // Down + left
const F: u8 = 1 << 5; // Down + right

// Special value representing a wall.
// Unlike zero, WALL is not a contradiction.
const WALL: u8 = 1 << 6;

// Bitmask containing all six possible pipe shapes.
// Used as the initial domain of an empty cell.
const ALL_PIPES: u8 = HORIZONTAL | VERTICAL | L | J | SEVEN | F;

// Each cell contains a bitmask describing its possible pipe shapes.
// A domain with one bit represents a determined pipe.
// A domain with multiple bits represents an unresolved cell.
// Zero represents a contradiction; WALL represents a wall.
type Domains = Vec<Vec<u8>>;

// Converts the input character matrix into a matrix of domains.
//
// Walls become WALL, empty cells receive all six possible shapes,
// and existing pipes retain only their original shape.
//
// Returns an error containing the row, column and invalid character
// if the input contains an unsupported symbol.
fn initial_domains(matrix: &[Vec<char>]) -> Result<Domains, (usize, usize, char)> {
    let mut domains = Vec::with_capacity(matrix.len());

    for (row, line) in matrix.iter().enumerate() {
        let mut domain_row = Vec::with_capacity(line.len());

        for (col, &cell) in line.iter().enumerate() {
            let domain = match cell {
                '#' => WALL,
                '.' => ALL_PIPES,
                '-' => HORIZONTAL,
                '|' => VERTICAL,
                'L' => L,
                'J' => J,
                '7' => SEVEN,
                'F' => F,
                _ => return Err((row, col, cell)),
            };

            domain_row.push(domain);
        }

        domains.push(domain_row);
    }

    Ok(domains)
}

// Each direction has its own bit.
// These bits are separate from the pipe-shape bits above.
const UP: u8 = 1 << 0;
const RIGHT: u8 = 1 << 1;
const DOWN: u8 = 1 << 2;
const LEFT: u8 = 1 << 3;

// Returns the two directions connected by a pipe shape.
//
// The argument must represent exactly one pipe shape,
// not a domain containing multiple possibilities.
fn connections(pipe: u8) -> u8 {
    match pipe {
        HORIZONTAL => LEFT | RIGHT,
        VERTICAL => UP | DOWN,
        L => UP | RIGHT,
        J => UP | LEFT,
        SEVEN => DOWN | LEFT,
        F => DOWN | RIGHT,
        _ => unreachable!("expected a single pipe shape"),
    }
}

// Returns the direction opposite to the supplied direction.
//
// For example, the opposite of RIGHT is LEFT.
// Used to check that neighbouring pipes connect reciprocally.
fn opposite(direction: u8) -> u8 {
    match direction {
        UP => DOWN,
        RIGHT => LEFT,
        DOWN => UP,
        LEFT => RIGHT,
        _ => unreachable!("expected a single direction"),
    }
}

// Checks whether two pipe shapes are compatible when adjacent.
//
// `a` is the pipe in the current cell.
// `b` is the pipe in the neighbouring cell.
// `direction` points from cell `a` towards cell `b`.
//
// Two pipes are compatible when either both connect towards
// each other or neither connects towards the other.
fn compatible(a: u8, b: u8, direction: u8) -> bool {
    let a_connects = connections(a) & direction != 0;
    let b_connects = connections(b) & opposite(direction) != 0;

    a_connects == b_connects
}

// Removes pipe shapes from domain `a` that have no compatible
// possibility in neighbouring domain `b`.
//
// `direction` points from cell `a` towards cell `b`.
//
// A wall only supports shapes that do not connect towards it.
// Otherwise, a shape is supported if at least one possibility
// in `b` has a reciprocal connection.
//
// Returns true if the domain of `a` was modified.
fn revise(a: &mut u8, b: u8, direction: u8) -> bool {
    let original = *a;

    for pipe in [HORIZONTAL, VERTICAL, L, J, SEVEN, F] {
        // Skip shapes that are not currently possible in `a`.
        if original & pipe == 0 {
            continue;
        }

        // Determine whether this shape has at least one
        // compatible possibility in the neighbouring cell.
        let supported = if b == WALL {
            // A wall cannot connect to a pipe.
            connections(pipe) & direction == 0
        } else {
            [HORIZONTAL, VERTICAL, L, J, SEVEN, F]
                .into_iter()
                .any(|other| b & other != 0 && compatible(pipe, other, direction))
        };

        // Remove shapes that have no compatible neighbour.
        if !supported {
            *a &= !pipe;
        }
    }

    // Report whether the domain changed.
    *a != original
}

// Repeatedly applies local compatibility constraints to every cell.
//
// Each cell is revised against its four neighbours.
// Unsupported pipe shapes are removed from its domain.
//
// Propagation continues until no more domains change.
//
// Returns false if a non-wall cell has no remaining possibilities.
// Returns true when a stable state is reached.
//
// Note that a stable state does not necessarily mean the puzzle
// is solved: cells may still have multiple possible pipe shapes.
fn propagate(domains: &mut Domains) -> bool {
    let rows = domains.len();
    let columns = domains[0].len();

    loop {
        let mut changed = false;

        for row in 0..rows {
            for col in 0..columns {
                if domains[row][col] == WALL {
                    continue;
                }

                if domains[row][col] == 0 {
                    return false;
                }

                if row > 0 {
                    let neighbour = domains[row - 1][col];
                    changed |= revise(&mut domains[row][col], neighbour, UP);
                } else {
                    changed |= revise(&mut domains[row][col], WALL, UP);
                }

                if col + 1 < columns {
                    let neighbour = domains[row][col + 1];
                    changed |= revise(&mut domains[row][col], neighbour, RIGHT);
                } else {
                    changed |= revise(&mut domains[row][col], WALL, RIGHT);
                }

                if row + 1 < rows {
                    let neighbour = domains[row + 1][col];
                    changed |= revise(&mut domains[row][col], neighbour, DOWN);
                } else {
                    changed |= revise(&mut domains[row][col], WALL, DOWN);
                }

                if col > 0 {
                    let neighbour = domains[row][col - 1];
                    changed |= revise(&mut domains[row][col], neighbour, LEFT);
                } else {
                    changed |= revise(&mut domains[row][col], WALL, LEFT);
                }

                if domains[row][col] == 0 {
                    return false;
                }
            }
        }

        if !changed {
            return true;
        }
    }
}

#[allow(clippy::needless_range_loop)]
#[must_use]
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

/// Converts solved domains into a character matrix.
///
/// Returns `None` if any cell has not been reduced to a single
/// pipe shape or wall.
fn solution_matrix(domains: &Domains) -> Option<Vec<Vec<char>>> {
    domains
        .iter()
        .map(|row| {
            row.iter()
                .map(|&domain| match domain {
                    HORIZONTAL => Some('-'),
                    VERTICAL => Some('|'),
                    L => Some('L'),
                    J => Some('J'),
                    SEVEN => Some('7'),
                    F => Some('F'),
                    WALL => Some('#'),
                    _ => None,
                })
                .collect()
        })
        .collect()
}

/// Selects the unresolved cell with the fewest possible pipe shapes.
fn select_unresolved_cell(domains: &Domains) -> Option<(usize, usize)> {
    let mut selected = None;
    let mut smallest_domain = u32::MAX;

    for (row, line) in domains.iter().enumerate() {
        for (col, &domain) in line.iter().enumerate() {
            if domain == WALL {
                continue;
            }

            let possibilities = domain.count_ones();

            if possibilities > 1 && possibilities < smallest_domain {
                smallest_domain = possibilities;
                selected = Some((row, col));
            }
        }
    }

    selected
}

fn has_premature_closed_loop(domains: &Domains) -> bool {
    let rows = domains.len();
    let columns = domains[0].len();

    let pipe_count = domains
        .iter()
        .flatten()
        .filter(|&&domain| domain != WALL)
        .count();

    let mut visited = vec![vec![false; columns]; rows];

    let directions = [
        (UP, -1isize, 0isize),
        (RIGHT, 0, 1),
        (DOWN, 1, 0),
        (LEFT, 0, -1),
    ];

    for row in 0..rows {
        for col in 0..columns {
            let domain = domains[row][col];

            // Only start traversals from assigned pipes.
            if domain == WALL || domain.count_ones() != 1 || visited[row][col] {
                continue;
            }

            let mut stack = vec![(row, col)];
            let mut component_size = 0;
            let mut closed = true;

            while let Some((current_row, current_col)) = stack.pop() {
                if visited[current_row][current_col] {
                    continue;
                }

                visited[current_row][current_col] = true;
                component_size += 1;

                let pipe = domains[current_row][current_col];
                let pipe_connections = connections(pipe);

                for &(direction, dr, dc) in &directions {
                    if pipe_connections & direction == 0 {
                        continue;
                    }

                    let next_row = current_row.cast_signed() + dr;
                    let next_col = current_col.cast_signed() + dc;

                    if next_row < 0
                        || next_col < 0
                        || next_row >= rows.cast_signed()
                        || next_col >= columns.cast_signed()
                    {
                        closed = false;
                        continue;
                    }

                    let next_row = next_row.cast_unsigned();
                    let next_col = next_col.cast_unsigned();
                    let neighbour = domains[next_row][next_col];

                    // An unresolved cell might still connect to this pipe.
                    if neighbour == WALL || neighbour.count_ones() != 1 {
                        closed = false;
                        continue;
                    }

                    // The neighbouring pipe must connect back.
                    if connections(neighbour) & opposite(direction) == 0 {
                        closed = false;
                        continue;
                    }

                    if !visited[next_row][next_col] {
                        stack.push((next_row, next_col));
                    }
                }
            }

            if closed && component_size < pipe_count {
                return true;
            }
        }
    }

    false
}

/// Finds a valid assignment of pipe shapes using backtracking.
fn solve(domains: &mut Domains) -> bool {
    if !propagate(domains) {
        return false;
    }

    if has_premature_closed_loop(domains) {
        return false;
    }

    let Some((row, col)) = select_unresolved_cell(domains) else {
        return is_single_loop(domains);
    };

    for pipe in [HORIZONTAL, VERTICAL, L, J, SEVEN, F] {
        if domains[row][col] & pipe == 0 {
            continue;
        }

        let mut candidate = domains.clone();
        candidate[row][col] = pipe;

        if solve(&mut candidate) {
            *domains = candidate;
            return true;
        }
    }

    false
}

/// Checks whether all pipe cells belong to one connected loop.
///
/// This function expects every non-wall domain to contain exactly
/// one pipe shape.
fn is_single_loop(domains: &Domains) -> bool {
    let rows = domains.len();
    let columns = domains[0].len();

    // Find the first pipe cell.
    let Some(start) = domains
        .iter()
        .enumerate()
        .find_map(|(row, line)| {
            line.iter()
                .position(|&domain| domain != WALL)
                .map(|col| (row, col))
        })
    else {
        return false;
    };

    let mut visited = vec![vec![false; columns]; rows];
    let mut stack = vec![start];
    let mut visited_count = 0;

    let directions = [
        (UP, -1isize, 0isize),
        (RIGHT, 0, 1),
        (DOWN, 1, 0),
        (LEFT, 0, -1),
    ];

    while let Some((row, col)) = stack.pop() {
        if visited[row][col] {
            continue;
        }

        visited[row][col] = true;
        visited_count += 1;

        let pipe = domains[row][col];
        let pipe_connections = connections(pipe);

        for &(direction, dr, dc) in &directions {
            if pipe_connections & direction == 0 {
                continue;
            }

            let next_row = row.cast_signed() + dr;
            let next_col = col.cast_signed() + dc;

            // A connection must never point outside the grid.
            if next_row < 0
                || next_col < 0
                || next_row >= rows.cast_signed()
                || next_col >= columns.cast_signed()
            {
                return false;
            }

            let next_row = next_row.cast_unsigned();
            let next_col = next_col.cast_unsigned();

            let neighbour = domains[next_row][next_col];

            // A connection cannot point into a wall.
            if neighbour == WALL {
                return false;
            }

            // The neighbour must connect back.
            if connections(neighbour) & opposite(direction) == 0 {
                return false;
            }

            if !visited[next_row][next_col] {
                stack.push((next_row, next_col));
            }
        }
    }

    // Every non-wall cell must have been reached.
    let pipe_count = domains
        .iter()
        .flatten()
        .filter(|&&domain| domain != WALL)
        .count();

    visited_count == pipe_count
}

#[must_use]
#[allow(clippy::missing_panics_doc)]
pub fn part2(input: &str) -> Vec<Vec<char>> {
    let matrix = read_matrix(input);

    let mut domains = initial_domains(&matrix).expect("Invalid input");

    assert!(solve(&mut domains), "No solution found");

    let result = solution_matrix(&domains).expect("Solver returned unresolved cells");
    let _ = write_matrix(&result, "day09-result.txt");
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_grid(input: &str) -> Vec<Vec<char>> {
        input
            .lines()
            .map(|line| line.chars().collect())
            .collect()
    }

    #[test]
    fn test_initial_domains() {
        let input = read_grid(
            "F-7#F7\n\
             L.....\n\
             F..JF.\n\
             L..7..\n\
             F.....\n\
             L-J#LJ",
        );

        let domains = initial_domains(&input).unwrap();

        assert_eq!(domains.len(), 6);
        assert!(domains.iter().all(|row| row.len() == 6));

        // Existing pipes have exactly one possibility.
        assert_eq!(domains[0][0], F);
        assert_eq!(domains[0][1], HORIZONTAL);
        assert_eq!(domains[0][2], SEVEN);

        // Walls have no possible pipes.
        assert_eq!(domains[0][3], WALL);

        // Empty cells initially have all six possibilities.
        assert_eq!(domains[1][1], ALL_PIPES);
        assert_eq!(domains[1][2], ALL_PIPES);
    }

    #[test]
    fn test_every_pipe_has_a_distinct_bit() {
        let pipes = [HORIZONTAL, VERTICAL, L, J, SEVEN, F];

        for (i, &pipe) in pipes.iter().enumerate() {
            assert_eq!(pipe.count_ones(), 1);

            for &other in pipes.iter().skip(i + 1) {
                assert_eq!(pipe & other, 0);
            }
        }

        assert_eq!(ALL_PIPES.count_ones(), 6);
    }

    #[test]
    fn test_invalid_character() {
        let input = read_grid("F-X");

        assert_eq!(initial_domains(&input), Err((0, 2, 'X')));
    }

    #[test]
    fn test_pipe_connections() {
        assert_eq!(connections(HORIZONTAL), LEFT | RIGHT);
        assert_eq!(connections(VERTICAL), UP | DOWN);
        assert_eq!(connections(L), UP | RIGHT);
        assert_eq!(connections(J), UP | LEFT);
        assert_eq!(connections(SEVEN), DOWN | LEFT);
        assert_eq!(connections(F), DOWN | RIGHT);
    }

    #[test]
    fn test_every_pipe_has_two_connections() {
        for pipe in [HORIZONTAL, VERTICAL, L, J, SEVEN, F] {
            assert_eq!(connections(pipe).count_ones(), 2);
        }
    }

    #[test]
    fn test_compatible_neighbouring_pipes() {
        // Horizontal connection.
        assert!(compatible(HORIZONTAL, HORIZONTAL, RIGHT));
        assert!(compatible(F, J, RIGHT));

        // No vertical connection on either side.
        assert!(compatible(VERTICAL, VERTICAL, RIGHT));
        assert!(compatible(J, L, RIGHT));

        // Vertical connection.
        assert!(compatible(VERTICAL, VERTICAL, DOWN));
        assert!(compatible(F, J, DOWN));

        // No horizontal connection on either side.
        assert!(compatible(VERTICAL, VERTICAL, RIGHT));
        assert!(compatible(J, L, RIGHT));
    }

    #[test]
    fn test_incompatible_neighbouring_pipes() {
        // Only the left pipe connects right.
        assert!(!compatible(HORIZONTAL, VERTICAL, RIGHT));

        // Only the right pipe connects left.
        assert!(!compatible(VERTICAL, HORIZONTAL, RIGHT));

        // Only the upper pipe connects down.
        assert!(!compatible(VERTICAL, HORIZONTAL, DOWN));

        // Only the lower pipe connects up.
        assert!(!compatible(HORIZONTAL, VERTICAL, DOWN));
    }

    #[test]
    fn test_revise_removes_unsupported_shapes() {
        let mut a = F | J;
        let b = J;

        assert!(revise(&mut a, b, RIGHT));
        assert_eq!(a, F);
    }

    #[test]
    fn test_revise_keeps_supported_shapes() {
        let mut a = HORIZONTAL | VERTICAL;
        let b = HORIZONTAL | VERTICAL;

        assert!(!revise(&mut a, b, RIGHT));
        assert_eq!(a, HORIZONTAL | VERTICAL);
    }

    #[test]
    fn test_revise_removes_all_unsupported_shapes() {
        let mut a = HORIZONTAL;
        let b = VERTICAL;

        assert!(revise(&mut a, b, RIGHT));
        assert_eq!(a, 0);
    }

    #[test]
    fn test_revise_does_not_modify_b() {
        let mut a = F | L;
        let b = J;

        revise(&mut a, b, RIGHT);

        assert_eq!(b, J);
    }

    #[test]
    fn test_propagate_fixed_pipes() {
        let mut domains = vec![vec![F, SEVEN], vec![L, J]];

        assert!(propagate(&mut domains));
    }

    #[test]
    fn test_propagate_contradiction() {
        let mut domains = vec![vec![F, VERTICAL]];

        assert!(!propagate(&mut domains));
    }

    #[test]
    fn test_propagate_determines_middle_cell() {
        let mut domains = vec![vec![F, ALL_PIPES, SEVEN], vec![L, HORIZONTAL, J]];

        assert!(propagate(&mut domains));

        assert_eq!(domains[0][1], HORIZONTAL);
    }

    #[test]
    fn test_propagate_example() {
        let input = ["F-7#F7", "L.....", "F..JF.", "L..7..", "F.....", "L-J#LJ"];

        let matrix: Vec<Vec<char>> = input
            .iter()
            .map(|line| line.chars().collect())
            .collect();

        let mut domains = initial_domains(&matrix).unwrap();

        assert!(propagate(&mut domains));

        // Every fixed pipe must remain unchanged.
        for (row, line) in matrix.iter().enumerate() {
            for (col, &cell) in line.iter().enumerate() {
                if cell != '.' && cell != '#' {
                    assert_eq!(
                        domains[row][col],
                        initial_domains(&matrix).unwrap()[row][col]
                    );
                }
            }
        }

        // Every non-wall cell must retain at least one possibility.
        for row in &domains {
            for &domain in row {
                assert_ne!(domain, 0);
            }
        }
    }

    #[test]
    fn test_propagate_example2() {
        let input = [
            "F7F-.....7",
            "|||F..|L..",
            "..||FJL-..",
            "...LJF-..J",
            "L..7#L..-7",
            "F..JF-.F7|",
            "|F7#L..|||",
            "|||F...JLJ",
            "||||..---7",
            "LJLJL----J",
        ];

        let matrix: Vec<Vec<char>> = input
            .iter()
            .map(|line| line.chars().collect())
            .collect();

        let mut domains = initial_domains(&matrix).unwrap();

        assert!(propagate(&mut domains));

        // Every fixed pipe must remain unchanged.
        for (row, line) in matrix.iter().enumerate() {
            for (col, &cell) in line.iter().enumerate() {
                if cell != '.' && cell != '#' {
                    assert_eq!(
                        domains[row][col],
                        initial_domains(&matrix).unwrap()[row][col]
                    );
                }
            }
        }

        // Every non-wall cell must retain at least one possibility.
        for row in &domains {
            for &domain in row {
                assert_ne!(domain, 0);
            }
        }
    }

    #[test]
    fn test_revise_against_wall() {
        let mut a = ALL_PIPES;

        assert!(revise(&mut a, WALL, RIGHT));

        assert_eq!(a, VERTICAL | J | SEVEN);
    }

    #[test]
    fn test_solution_matrix() {
        let domains = vec![vec![F, HORIZONTAL, SEVEN, WALL], vec![L, VERTICAL, J, F]];

        assert_eq!(
            solution_matrix(&domains),
            Some(vec![vec!['F', '-', '7', '#'], vec!['L', '|', 'J', 'F'],])
        );
    }

    #[test]
    fn test_solution_matrix_with_unresolved_cell() {
        let domains = vec![vec![F, ALL_PIPES]];

        assert_eq!(solution_matrix(&domains), None);
    }

    #[test]
    fn test_part2() {
        let input = r"
      F-7#F7
      L.....
      F..JF.
      L..7..
      F.....
      L-J#LJ";

        let expected = r"
      F-7#F7
      L7|FJ|
      FJLJFJ
      L7F7L7
      FJ|L7|
      L-J#LJ";

        let result = part2(input);

        assert_eq!(result, read_matrix(expected));
    }

    #[test]
    fn test_propagate_boundaries() {
        let mut domains = vec![vec![ALL_PIPES, ALL_PIPES], vec![ALL_PIPES, ALL_PIPES]];

        assert!(propagate(&mut domains));

        assert_eq!(domains, vec![vec![F, SEVEN], vec![L, J],]);
    }

    #[test]
    fn test_single_loop_accepts_one_loop() {
        let domains = vec![vec![F, SEVEN], vec![L, J]];

        assert!(is_single_loop(&domains));
    }

    #[test]
    fn test_single_loop_rejects_two_loops() {
        let domains = vec![vec![F, SEVEN, WALL, F, SEVEN], vec![L, J, WALL, L, J]];

        assert!(!is_single_loop(&domains));
    }

    #[test]
    fn test_premature_closed_loop() {
        let domains = vec![vec![F, SEVEN, WALL, F, SEVEN], vec![L, J, WALL, L, J]];

        assert!(has_premature_closed_loop(&domains));
    }

    #[test]
    fn test_complete_loop_is_not_premature() {
        let domains = vec![vec![F, SEVEN], vec![L, J]];

        assert!(!has_premature_closed_loop(&domains));
    }
}
