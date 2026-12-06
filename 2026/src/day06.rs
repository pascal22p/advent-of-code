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
        graph
            .get(&current)
            .unwrap()
            .iter()
            .for_each(|neighbour| {
                if !distances.contains_key(neighbour) {
                    queue.push_back(*neighbour);
                    distances.insert(*neighbour, distances[&current] + 1);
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

pub fn part2(input: &str) -> String {
    /*
     * From the distances how to get coordinates.
     * Distances calculated in part1 are called Manhattan distances. d = x + y
     * Part1 calculated distances from 4 corners foe each point so 4 equations
     * Using the distances from multiple corners we can derive the coordinate any node.
     *
     * n is the size of the grid
     * d1 = x1 + y1 from (origin 0,0) => d1 = x + y
     * d2 = x2 + y2 from (0,n) corner => d2 = x + n - y
     * d3 = x3 + y3 from (origin n,0) corner => d3 = n - x + y
     * d4 = x4 + y4 from (origin n,n) corner => d4 = n - x + n - y = 2n - x - y
     *
     * Using the first 3 we can derive x, y and n =>
     * x = (d1 + d2 - n) / 2
     * y = (d1 - d2 + n) / 2
     * n = (d2 + d3) / 2
     */

    let map = build_hash_map(input);
    let corners = find_all_corners(&map);

    // Choose an arbitrary corner as the origin (0, 0). I.e. the first one.
    let origin = corners.first().unwrap();
    let distances_from_origin = bfs(&map, *origin); // d1

    // Find the corner opposite the origin (the greatest distance)
    // and the origin itself (the smallest distance).
    let corner_distances = corners
        .iter()
        .map(|&corner| {
            (
                corner,
                *distances_from_origin
                    .get(&corner)
                    .unwrap(),
            )
        })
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

    // The two remaining corners are adjacent to the origin.
    // They define the positive X and Y axes. Their order is arbitrary,
    // but must remain consistent throughout the coordinate calculation.
    let remaining: Vec<_> = corners
        .iter()
        .filter(|&&corner| corner != min_distance_node && corner != max_distance_node)
        .copied()
        .collect();

    assert_eq!(remaining.len(), 2, "Only 2 corners should remain");

    // Calculate distances from the two adjacent corners.
    let distances_from_x_corner = bfs(&map, remaining[0]); // d2
    let distances_from_y_corner = bfs(&map, remaining[1]); // d3

    // Calculate the grid coordinates of the three known lights.
    // These are the coordinates in system A.
    // There is no need to recalculate n for each point. It was done for sanity check.
    #[rustfmt::skip]
    #[allow(clippy::cast_precision_loss)]
    let n1 = f64::midpoint(distances_from_x_corner[&1] as f64, distances_from_y_corner[&1] as f64);
    #[rustfmt::skip]
    #[allow(clippy::cast_precision_loss)]
    let x1 = (*distances_from_origin.get(&1).unwrap() as f64 + *distances_from_x_corner.get(&1).unwrap() as f64 - n1) / 2.0;
    #[rustfmt::skip]
    #[allow(clippy::cast_precision_loss)]
    let y1 = (*distances_from_origin.get(&1).unwrap() as f64 + n1 - *distances_from_x_corner.get(&1).unwrap() as f64) / 2.0;

    #[rustfmt::skip]
    #[allow(clippy::cast_precision_loss)]
    let n2 = f64::midpoint(distances_from_x_corner[&2] as f64, distances_from_y_corner[&2] as f64);
    #[rustfmt::skip]
    #[allow(clippy::cast_precision_loss)]
    let x2 = (*distances_from_origin.get(&2).unwrap() as f64 + *distances_from_x_corner.get(&2).unwrap() as f64 - n2) / 2.0;
    #[rustfmt::skip]
    #[allow(clippy::cast_precision_loss)]
    let y2 = (*distances_from_origin.get(&2).unwrap() as f64 + n2 - *distances_from_x_corner.get(&2).unwrap() as f64) / 2.0;

    #[rustfmt::skip]
    #[allow(clippy::cast_precision_loss)]
    let n3 = f64::midpoint(distances_from_x_corner[&3] as f64, distances_from_y_corner[&3] as f64);
    #[rustfmt::skip]
    #[allow(clippy::cast_precision_loss)]
    let x3 = (*distances_from_origin.get(&3).unwrap() as f64 + *distances_from_x_corner.get(&3).unwrap() as f64 - n3) / 2.0;
    #[rustfmt::skip]
    #[allow(clippy::cast_precision_loss)]
    let y3 = (*distances_from_origin.get(&3).unwrap() as f64 + n3 - *distances_from_x_corner.get(&3).unwrap() as f64) / 2.0;

    // Recover the coordinates of the light we need to transform.
    #[rustfmt::skip]
    #[allow(clippy::cast_precision_loss)]
    let n4 = f64::midpoint(distances_from_x_corner[&2026] as f64, distances_from_y_corner[&2026] as f64);
    #[rustfmt::skip]
    #[allow(clippy::cast_precision_loss)]
    let x4 = (*distances_from_origin.get(&2026).unwrap() as f64 + *distances_from_x_corner.get(&2026).unwrap() as f64 - n4) / 2.0;
    #[rustfmt::skip]
    #[allow(clippy::cast_precision_loss)]
    let y4 = (*distances_from_origin.get(&2026).unwrap() as f64 + n4 - *distances_from_x_corner.get(&2026).unwrap() as f64) / 2.0;

    //println!("n: {n1}, x: {x1}, y: {y1}");
    //println!("n: {n2}, x: {x2}, y: {y2}");
    //println!("n: {n3}, x: {x3}, y: {y3}");
    //println!("n: {n4}, x: {x4}, y: {y4}");

    assert!((n1 - n2).abs() < f64::EPSILON && (n1 - n3).abs() < f64::EPSILON && (n1 - n4).abs() < f64::EPSILON);

    /*
     * We now have three corresponding coordinates of the 3 known point from the grid (coordinate system A).
     * We have the coordinates for the same points in a second coordinate B from the puzzle input
     *
     * The 3 points form 2 vectors. They can be used to calculate the linear transformation to transform A to B.
     *
     * We want to find a transformation:
     *
     *   B = R * A + t
     *
     * R is a 2x2 matrix representing rotation and/or reflection.
     * t is a 2D translation vector.
     */

    // P contains the two vectors from point 1 to points 2 and 3
    // in coordinate system A. These vectors form the basis we transform.
    //
    // Each column represents one vector:
    //   P = [ point2 - point1, point3 - point1 ]
    #[rustfmt::skip]
    let p = Matrix2::new(
        x2 - x1, x3 - x1,
        y2 - y1, y3 - y1,
    );

    // Q contains the equivalent vectors in coordinate system B.
    // The three known correspondences are:
    //   Light 1: (47, 30)
    //   Light 2: (29, 59)
    //   Light 3: (56, 35)
    #[rustfmt::skip]
    let q = Matrix2::new(
        29.0 - 47.0, 56.0 - 47.0,
        59.0 - 30.0, 35.0 - 30.0,
    );

    // P inverse allows us to solve Q = R * P for R:
    //
    //   R = Q * inverse(P)
    //
    // R therefore transforms vectors from system A into system B.
    let r = q * p.try_inverse().unwrap();

    assert!((r.transpose() * r - Matrix2::identity()).norm() < 1e-5);

    // Calculate the translation vector using the first correspondence:
    //
    //   B1 = R * A1 + t
    //   t  = B1 - R * A1
    //
    // This ensures that point 1 maps exactly to (47, 30).
    let a1 = Vector2::new(x1, y1);
    let b1 = Vector2::new(47.0, 30.0);
    let t = b1 - r * a1;

    // Apply the transformation to point 4:
    //
    //   B4 = R * A4 + t
    //
    // The result is the light's position in coordinate system B.
    let a4 = Vector2::new(x4, y4);
    let result = r * a4 + t;

    // puzzle is working on integers only
    assert!(
        (result[0] - result[0].round()).abs() < 1e-5,
        "{} is not an integer",
        result[0]
    );
    assert!(
        (result[1] - result[1].round()).abs() < 1e-5,
        "{} is not an integer",
        result[1]
    );

    format!("{},{}", result[0], result[1])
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
