#![allow(clippy::similar_names)]

use nalgebra::{Matrix2, Vector2};
use std::collections::{HashMap, HashSet, VecDeque};

pub fn build_hash_map(input: &str) -> HashMap<usize, HashSet<usize>> {
    let mut map: HashMap<usize, HashSet<usize>> = HashMap::new();
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .for_each(|line| {
            let mut sections = line.trim().split('-');
            let lead_id: usize = sections
                .next()
                .unwrap()
                .parse()
                .unwrap();

            sections
                .next()
                .unwrap()
                .split(',')
                .for_each(|id| {
                    map.entry(lead_id)
                        .or_default()
                        .insert(id.parse().unwrap());
                    map.entry(id.parse().unwrap())
                        .or_default()
                        .insert(lead_id);
                });
        });

    map
}

pub fn find_all_corners(map: &HashMap<usize, HashSet<usize>>) -> Vec<usize> {
    let corners: Vec<usize> = map
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(id, _)| *id)
        .collect();
    assert_eq!(corners.len(), 4, "There should be 4 corners");
    corners
}

fn bfs(graph: &HashMap<usize, HashSet<usize>>, start: usize) -> HashMap<usize, usize> {
    let mut distances = HashMap::new();
    distances.insert(start, 0);
    let mut queue = VecDeque::new();
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        let new_dist = distances[&current] + 1;
        graph[&current]
            .iter()
            .for_each(|neighbour| {
                if !distances.contains_key(neighbour) {
                    queue.push_back(*neighbour);
                    distances.insert(*neighbour, new_dist);
                }
            });
    }
    distances
}

pub fn part1(input: &str) -> usize {
    let map = build_hash_map(input);
    let corners = find_all_corners(&map);
    let distances_from_corners: Vec<_> = corners
        .iter()
        .map(|corner| bfs(&map, *corner))
        .collect();

    map.keys()
        .copied()
        .find(|&id| {
            distances_from_corners
                .iter()
                .map(|distances| distances.get(&id))
                .all(|distance| distance == distances_from_corners[0].get(&id))
        })
        .unwrap()
}

/// Returns (x, y, n) for light `id` in system A, from the BFS distances
/// `d_1`, `d_2`, `d_3` to three corners: origin (0,0), (0,n) and (n,0).
///
///   n = (`d_2` + `d_3`) / 2
///   x = (`d_1` + `d_2` - n) / 2
///   y = (`d_1` - `d_2` + n) / 2
fn grid_coords(
    distances_from_origin: &HashMap<usize, usize>,
    distances_from_x_corner: &HashMap<usize, usize>,
    distances_from_y_corner: &HashMap<usize, usize>,
    id: usize,
) -> (i64, i64, i64) {
    let distances_from_origin_id = i64::try_from(distances_from_origin[&id]).unwrap();
    let distances_from_x_corner_id = i64::try_from(distances_from_x_corner[&id]).unwrap();
    let distances_from_y_corner_id = i64::try_from(distances_from_y_corner[&id]).unwrap();

    #[rustfmt::skip]
    assert_eq!((distances_from_x_corner_id + distances_from_y_corner_id) % 2, 0);
    let n = i64::midpoint(distances_from_x_corner_id, distances_from_y_corner_id);

    #[rustfmt::skip]
    assert_eq!((distances_from_origin_id + distances_from_x_corner_id - n) % 2, 0);
    let x = (distances_from_origin_id + distances_from_x_corner_id - n) / 2;

    #[rustfmt::skip]
    assert_eq!((distances_from_origin_id + n - distances_from_x_corner_id) % 2, 0);
    let y = (distances_from_origin_id + n - distances_from_x_corner_id) / 2;

    (x, y, n)
}

pub fn part2(input: &str) -> String {
    /*
     * Recover temporary grid coordinates.
     *
     * Distances calculated in part1 are Manhattan distances. Part1 measured the
     * distance from each of the 4 corners to every light, so there are 4
     * equations per light. Three of them are enough to recover its coordinates.
     *
     * n is the size of the grid. For a light at (x, y), the distances from the
     * corners are:
     *
     *   d_1 = x + y                  from (0,0)
     *   d_2 = x + n - y              from (0,n)
     *   d_3 = n - x + y              from (n,0)
     *   d_4 = 2n - x - y             from (n,n)   (not needed)
     *
     * Solving the first three gives:
     *
     *   n = (d_2 + d_3) / 2
     *   x = (d_1 + d_2 - n) / 2
     *   y = (d_1 - d_2 + n) / 2
     */

    let map = build_hash_map(input);
    let corners = find_all_corners(&map);

    // Choose an arbitrary corner as the origin (0, 0). I.e. the first one.
    let origin = corners.first().unwrap();
    let distances_from_origin = bfs(&map, *origin); // d_1

    // Find the corner opposite the origin (the greatest distance)
    // and the origin itself (the smallest distance).
    let corner_distances = corners
        .iter()
        .map(|&corner| (corner, distances_from_origin[&corner]))
        .collect::<Vec<(usize, usize)>>();
    let min_distance_node = corner_distances
        .iter()
        .min_by_key(|(_, dist)| dist)
        .unwrap()
        .0;
    let max_distance_node = corner_distances
        .iter()
        .max_by_key(|(_, dist)| dist)
        .unwrap()
        .0;

    // The two remaining corners are adjacent to the origin: (0,n) and (n,0).
    // They define the axes. Their order is arbitrary, but must remain
    // consistent throughout the coordinate calculation.
    let remaining: Vec<_> = corners
        .iter()
        .filter(|&&corner| corner != min_distance_node && corner != max_distance_node)
        .copied()
        .collect();

    assert_eq!(remaining.len(), 2, "Only 2 corners should remain");

    // Calculate distances from the two adjacent corners.
    let distances_from_x_corner = bfs(&map, remaining[0]); // d_2
    let distances_from_y_corner = bfs(&map, remaining[1]); // d_3

    // Calculate the temporary coordinates a_k of lights 1, 2 and 3 in system A.
    // There is no need to recalculate n for each light. It is done as a sanity check.
    let (x_1, y_1, n_1) = grid_coords(
        &distances_from_origin,
        &distances_from_x_corner,
        &distances_from_y_corner,
        1,
    );
    let (x_2, y_2, n_2) = grid_coords(
        &distances_from_origin,
        &distances_from_x_corner,
        &distances_from_y_corner,
        2,
    );
    let (x_3, y_3, n_3) = grid_coords(
        &distances_from_origin,
        &distances_from_x_corner,
        &distances_from_y_corner,
        3,
    );
    // Recover the temporary coordinates a_2026 of the light we need to transform.
    let (x_2026, y_2026, n_2026) = grid_coords(
        &distances_from_origin,
        &distances_from_x_corner,
        &distances_from_y_corner,
        2026,
    );

    //println!("n: {n_1}, x: {x_1}, y: {y_1}");
    //println!("n: {n_2}, x: {x_2}, y: {y_2}");
    //println!("n: {n_3}, x: {x_3}, y: {y_3}");
    //println!("n: {n_2026}, x: {x_2026}, y: {y_2026}");

    assert!(n_1 == n_2 && n_1 == n_3 && n_1 == n_2026);

    /*
     * Determine the orientation and position.
     *
     * We now have the temporary coordinates a_k of the 3 known lights in
     * system A. The puzzle gives the required coordinates b_k of the same
     * lights in system B.
     *
     * We want the transformation from the coordinate system A to B:
     *
     *   b = R * a + t
     *
     * R is a 2x2 matrix representing rotation and/or reflection.
     * t is a 2D translation vector.
     *
     * Subtracting light 1 from lights 2 and 3 eliminates the translation,
     * leaving two vectors in each system that can be used to find R.
     */

    // P contains the two vectors from light 1 to lights 2 and 3 in system A.
    // Each column is one vector:
    //
    //   P = [ a_2 - a_1, a_3 - a_1 ]
    #[rustfmt::skip]
    let p = Matrix2::new(
        x_2 - x_1, x_3 - x_1,
        y_2 - y_1, y_3 - y_1,
    ).cast::<f64>();

    // Q contains the equivalent vectors in system B:
    //
    //   Q = [ b_2 - b_1, b_3 - b_1 ]
    //
    // The required coordinates b_k of the known lights are:
    //   Light 1: (47, 30)
    //   Light 2: (29, 59)
    //   Light 3: (56, 35)
    #[rustfmt::skip]
    let q = Matrix2::new(
        29.0 - 47.0, 56.0 - 47.0,
        59.0 - 30.0, 35.0 - 30.0,
    );

    // Q = R * P, therefore:
    //
    //   R = Q * P^-1
    //
    // R transforms vectors from system A into system B.
    let r_float = q * p.try_inverse().unwrap();

    assert!(
        r_float
            .iter()
            .all(|x| (x - x.round()).abs() < 1e-5),
        "{r_float} is not an integer matrix"
    );

    assert!((r_float.transpose() * r_float - Matrix2::identity()).norm() < 1e-5);

    // Recover the translation vector using light 1:
    //
    //   b_1 = R * a_1 + t
    //   t   = b_1 - R * a_1
    //
    // This ensures that light 1 maps exactly to (47, 30).
    let a_1 = Vector2::new(x_1, y_1).cast::<f64>();
    let b_1 = Vector2::new(47.0, 30.0).cast::<f64>();
    let t = b_1 - r_float * a_1;

    // Apply the transformation to light 2026:
    //
    //   b_2026 = R * a_2026 + t
    //
    // The result is the light's position in system B.
    let a_2026 = Vector2::new(x_2026, y_2026).cast::<f64>();
    let b_2026 = r_float * a_2026 + t;

    // puzzle is working on integers only
    assert!(
        (b_2026[0] - b_2026[0].round()).abs() < 1e-5,
        "{} is not an integer",
        b_2026[0]
    );
    assert!(
        (b_2026[1] - b_2026[1].round()).abs() < 1e-5,
        "{} is not an integer",
        b_2026[1]
    );

    format!("{},{}", b_2026[0], b_2026[1])
}

#[cfg(test)]
mod tests {
    use super::*;
    use itertools::Itertools;
    use std::sync::LazyLock;

    #[allow(dead_code)]
    const INPUT1: &str = r"
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3";

    static GRAPH: LazyLock<HashMap<usize, HashSet<usize>>> = LazyLock::new(|| {
        HashMap::from([
            (6, HashSet::from([9, 8, 5, 1])),
            (1, HashSet::from([6, 4, 3])),
            (4, HashSet::from([1, 9])),
            (2, HashSet::from([9, 5])),
            (9, HashSet::from([2, 4, 6])),
            (5, HashSet::from([6, 2, 7])),
            (8, HashSet::from([3, 7, 6])),
            (7, HashSet::from([8, 5])),
            (3, HashSet::from([1, 8])),
        ])
    });

    #[test]
    fn test_part1_1() {
        assert_eq!(build_hash_map(INPUT1), GRAPH.clone());
    }

    #[test]
    fn test_part1_2() {
        assert_eq!(
            find_all_corners(&GRAPH.clone())
                .into_iter()
                .sorted()
                .collect::<Vec<usize>>(),
            vec![4, 2, 7, 3]
                .into_iter()
                .sorted()
                .collect::<Vec<usize>>()
        );
    }

    #[test]
    fn test_part1_3() {
        let distances: HashMap<usize, usize> = HashMap::from([
            (5, 3),
            (7, 4),
            (8, 3),
            (6, 2),
            (2, 2),
            (4, 0),
            (9, 1),
            (1, 1),
            (3, 2),
        ]);

        assert_eq!(bfs(&GRAPH.clone(), 4), distances);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT1), 6);
    }
}
