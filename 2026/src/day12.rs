#![allow(dead_code)]

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque, HashSet};
use std::time::Instant;
use crate::common::read_matrix;

type Room = HashMap<char, HashMap<String, Vec<Vec<char>>>>;

type Position = (usize, usize);
type PathMap = HashMap<(Position, Position), usize>;

#[derive(Debug, Clone, PartialEq)]
struct RoomPaths {
    size: usize,  // size is the side length of the square room represented by the RoomPaths summary.
    openings: Vec<Position>, // This contains the coordinates of all open cells on the room's outer boundary
    distances: PathMap, // which openings are connected, and how far apart
}

// Disjoint-set union (Union-Find).
//
// Maintains a collection of disjoint sets. Each set represents
// one connected component. Two elements can be merged with union(),
// and find() returns the representative of the set containing an element.
//
// Path compression in find() makes future lookups faster by linking
// visited nodes directly to their root.
//
// Union by size keeps the resulting trees shallow by attaching the
// smaller tree below the larger one.
struct UnionFind {
    parent: Vec<usize>, // records the parent of each element in a tree.
    size: Vec<usize>, // records the number of elements in each tree.
}

impl UnionFind {
    fn new(count: usize) -> Self {
        Self {
            parent: (0..count).collect(),
            size: vec![1; count],
        }
    }

    // find the root of a group
    fn find(&mut self, node: usize) -> usize {
        if self.parent[node] != node {
            self.parent[node] = self.find(self.parent[node]);
        }

        self.parent[node]
    }

    fn union(&mut self, a: usize, b: usize) {
        let mut root_a = self.find(a);
        let mut root_b = self.find(b);

        if root_a == root_b {
            return;
        }

        // Union by size.
        if self.size[root_a] < self.size[root_b] {
            std::mem::swap(&mut root_a, &mut root_b);
        }

        self.parent[root_b] = root_a;
        self.size[root_a] += self.size[root_b];
    }
}

// Connectivity information for one child-room type.
//
// Component IDs are local to this room type. Two openings have the
// same ID if they are reachable from one another inside the child room.
//
// opening_set is also retained because checking whether a neighbouring
// child has a matching opening is a frequent operation.
struct ChildConnectivity {
    component_by_opening: HashMap<Position, usize>,
    opening_set: HashSet<Position>,
    component_count: usize,
}

// Connectivity information for the complete parent composition.
//
// child_connectivity contains local component information for each
// child-room type.
//
// child_components[index] contains the local component IDs that belong
// to useful global components for the child instance at template index.
//
// boundary_components contains parent-level boundary positions,
// grouped by global connected component. Only components with at least
// two parent boundary openings are retained.
struct UsefulComponents {
    child_connectivity: HashMap<char, ChildConnectivity>,
    child_components: Vec<HashSet<usize>>,
    boundary_components: Vec<Vec<Position>>,
}

// Determine which boundary openings are connected inside a child room.
//
// RoomPaths.distances contains a pair only when a path exists between
// its two openings. Unioning all these pairs therefore reconstructs
// the connected components without traversing the room's interior.
//
// The resulting component IDs are local to this child-room type.
fn calculate_child_connectivity(paths: &RoomPaths) -> ChildConnectivity {
    let mut opening_ids = HashMap::new();

    for (index, &opening) in paths.openings.iter().enumerate() {
        opening_ids.insert(opening, index);
    }

    let mut union_find = UnionFind::new(paths.openings.len());

    // Every stored distance means that the two openings
    // belong to the same connected component.
    for &(entry, exit) in paths.distances.keys() {
        let a = opening_ids[&entry];
        let b = opening_ids[&exit];

        union_find.union(a, b);
    }

    // Convert Union-Find roots into compact component IDs.
    let mut component_ids = HashMap::new();
    let mut component_by_opening = HashMap::new();

    // Union-Find roots are implementation details and are not guaranteed
    // to be consecutive. Assign compact IDs starting at zero so they can
    // be used as indices in the global Union-Find structure.
    for (index, &opening) in paths.openings.iter().enumerate() {
        let root = union_find.find(index);

        let next_id = component_ids.len();
        let component = *component_ids.entry(root).or_insert(next_id);

        component_by_opening.insert(opening, component);
    }

    ChildConnectivity {
        component_by_opening,
        opening_set: paths.openings.iter().copied().collect(),
        component_count: component_ids.len(),
    }
}

// Identify the child components that can contribute to a path between
// two or more openings on the parent room's outer boundary.
//
// This is a connectivity-only prepass. It avoids constructing the
// weighted graph for components that cannot contribute to the parent's
// boundary-to-boundary distance summary.
//
// First, each child instance receives a range of global Union-Find IDs,
// one for each of its local connected components. Then matching openings
// between adjacent child instances cause their corresponding components
// to be merged.
//
// A global component is useful only if it contains at least two
// parent-boundary openings.
fn find_useful_boundary_components(
    room: char,
    rooms: &Room,
    child_paths: &HashMap<char, RoomPaths>,
) -> UsefulComponents {
    let start = Instant::now();

    let template = &rooms[&room]["recursive"];
    let rows = template.len();
    let cols = template[0].len();

    let child_size = child_paths.values().next().unwrap().size;

    // Calculate connectivity once for each child room type.
    let child_connectivity: HashMap<char, ChildConnectivity> =
      child_paths
        .iter()
        .map(|(&name, paths)| {
            (name, calculate_child_connectivity(paths))
        })
        .collect();

    // Assign a range of global Union-Find IDs to every child instance.
    let mut offsets = vec![0; rows * cols];
    let mut total_components = 0;

    for row in 0..rows {
        for col in 0..cols {
            let index = row * cols + col;
            let child = template[row][col];

            offsets[index] = total_components;
            total_components += child_connectivity[&child].component_count;
        }
    }

    println!(
        "Room {room}: Union-Find nodes = {total_components}, elapsed = {:.2?}",
        start.elapsed()
    );

    let mut union_find = UnionFind::new(total_components);

    // Merge local components when two child instances share an opening.
    //
    // The matching coordinates are on opposite sides of the shared edge.
    // Since the openings are adjacent cells in the expanded grid, they
    // are connected by one movement step.
    for row in 0..rows {
        for col in 0..cols {
            let index = row * cols + col;
            let child = template[row][col];
            let connectivity = &child_connectivity[&child];

            // Connect to the child on the right.
            if col + 1 < cols {
                let right_index = index + 1;
                let right_child = template[row][col + 1];
                let right_connectivity = &child_connectivity[&right_child];

                for &(r, c) in &connectivity.opening_set {
                    if c != child_size - 1 {
                        continue;
                    }

                    let matching = (r, 0);

                    if let Some(&component_a) =
                      connectivity.component_by_opening.get(&(r, c))
                    {
                        if let Some(&component_b) =
                          right_connectivity.component_by_opening.get(&matching)
                        {
                            union_find.union(
                                offsets[index] + component_a,
                                offsets[right_index] + component_b,
                            );
                        }
                    }
                }
            }

            // Connect to the child below.
            if row + 1 < rows {
                let below_index = index + cols;
                let below_child = template[row + 1][col];
                let below_connectivity = &child_connectivity[&below_child];

                for &(r, c) in &connectivity.opening_set {
                    if r != child_size - 1 {
                        continue;
                    }

                    let matching = (0, c);

                    if let Some(&component_a) =
                      connectivity.component_by_opening.get(&(r, c))
                    {
                        if let Some(&component_b) =
                          below_connectivity.component_by_opening.get(&matching)
                        {
                            union_find.union(
                                offsets[index] + component_a,
                                offsets[below_index] + component_b,
                            );
                        }
                    }
                }
            }
        }
    }

    // Translate each child-local boundary opening into parent coordinates.
    // Use the global Union-Find root so openings connected through several
    // different child instances are grouped together.
    let mut boundary_components: HashMap<usize, Vec<Position>> =
      HashMap::new();

    for row in 0..rows {
        for col in 0..cols {
            let index = row * cols + col;
            let child = template[row][col];
            let connectivity = &child_connectivity[&child];

            for (&(r, c), &component) in
                &connectivity.component_by_opening
            {
                let on_boundary =
                  (row == 0 && r == 0)
                    || (row == rows - 1 && r == child_size - 1)
                    || (col == 0 && c == 0)
                    || (col == cols - 1 && c == child_size - 1);

                if !on_boundary {
                    continue;
                }

                let root =
                  union_find.find(offsets[index] + component);

                let parent_position = (
                    row * child_size + r,
                    col * child_size + c,
                );

                boundary_components
                  .entry(root)
                  .or_default()
                  .push(parent_position);
            }
        }
    }

    // Keep only global components containing at least two
    // parent boundary openings.
    let useful_roots: HashSet<usize> = boundary_components
      .iter()
      .filter_map(|(&root, openings)| {
          (openings.len() >= 2).then_some(root)
      })
      .collect();

    let useful_boundary_components: Vec<Vec<Position>> =
      boundary_components
        .into_iter()
        .filter_map(|(root, openings)| {
            useful_roots.contains(&root).then_some(openings)
        })
        .collect();

    // For every child instance, record which of its local components
    // belong to a useful global component.
    let mut child_components = vec![HashSet::new(); rows * cols];

    for row in 0..rows {
        for col in 0..cols {
            let index = row * cols + col;
            let child = template[row][col];
            let connectivity = &child_connectivity[&child];

            for &component in connectivity.component_by_opening.values() {
                let root =
                  union_find.find(offsets[index] + component);

                if useful_roots.contains(&root) {
                    child_components[index].insert(component);
                }
            }
        }
    }

    println!(
        "Room {room}: {} useful components, {} boundary openings, elapsed = {:.2?}",
        useful_boundary_components.len(),
        useful_boundary_components.iter().map(Vec::len).sum::<usize>(),
        start.elapsed()
    );

    UsefulComponents {
        child_connectivity,
        child_components,
        boundary_components: useful_boundary_components,
    }
}

pub fn read_rooms<'a>(input: &'a str) -> Room {
    let mut rooms = HashMap::new();

    for room in input.split("\n\n\n") {
        let block: Vec<&str> = room.split("\n\n").collect();
        let name = block[0][6..7].chars().next().unwrap();
        let recursive = read_matrix(block[1]);
        let mundane = read_matrix(block[2]);
        rooms.insert(name, HashMap::from([("recursive".to_string(), recursive), ("mundane".to_string(), mundane)]));
    }

    rooms
}

pub fn get_char_from_virtual_room(rooms: &Room, loc: (usize, usize), depth: usize) -> char {
    let origin = rooms.get(&'T').unwrap().get("recursive").unwrap();
    let template_rows = origin.len();
    let template_columns = origin[0].len();

    let mut previous = loc;
    let mut locals = Vec::new();

    for _ in 0..=depth {
        locals.push((previous.0 % template_rows, previous.1 % template_columns));
        previous = (previous.0 / template_rows, previous.1 / template_columns);
    }

    let (mundane_local, recursive_locals) = locals.split_first().expect("locals was empty");

    let room_name = recursive_locals.iter().rev().fold(origin[previous.0][previous.1], |current, local| {
        rooms
          .get(&current)
          .and_then(|room| room.get("recursive"))
          .expect("missing room or recursive entry")[local.0][local.1]
    });

    rooms
      .get(&room_name)
      .and_then(|room| room.get("mundane"))
      .expect("missing room or recursive entry")
      [mundane_local.0][mundane_local.1]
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


fn find_connectivity(rooms: &Room) -> HashMap<char, Vec<(String, usize)>> {
    let mut result = HashMap::new();

    for (&name, room_data) in rooms {
        let map = room_data.get("mundane").unwrap();
        let height = map.len();
        let width = map[0].len();

        let mut visited = HashMap::new();
        let mut connections = Vec::new();

        for row in 0..height {
            for col in 0..width {
                let start = (row, col);

                if map[row][col] == '#' || visited.contains_key(&start) {
                    continue;
                }

                let distances = bfs(map, start);

                visited.extend(
                    distances.iter().map(|(&position, &distance)| {
                        (position, distance)
                    }),
                );

                let edges = [
                    ('T', distances.keys()
                      .filter(|&&(r, _)| r == 0)
                      .copied()
                      .collect::<Vec<_>>()),
                    ('R', distances.keys()
                      .filter(|&&(_, c)| c == width - 1)
                      .copied()
                      .collect::<Vec<_>>()),
                    ('B', distances.keys()
                      .filter(|&&(r, _)| r == height - 1)
                      .copied()
                      .collect::<Vec<_>>()),
                    ('L', distances.keys()
                      .filter(|&&(_, c)| c == 0)
                      .copied()
                      .collect::<Vec<_>>()),
                ];

                let edges: Vec<_> = edges
                  .into_iter()
                  .filter(|(_, positions)| !positions.is_empty())
                  .collect();

                for i in 0..edges.len() {
                    for j in i + 1..edges.len() {
                        let (edge_a, positions_a) = &edges[i];
                        let (edge_b, positions_b) = &edges[j];

                        let mut shortest = usize::MAX;

                        for &position in positions_a {
                            let distances = bfs(map, position);

                            for &target in positions_b {
                                if let Some(&distance) = distances.get(&target) {
                                    shortest = shortest.min(distance);
                                }
                            }
                        }

                        if shortest != usize::MAX {
                            connections.push((
                                format!("{edge_a}{edge_b}"),
                                shortest,
                            ));
                        }
                    }
                }
            }
        }

        result.insert(name, connections);
    }

    result
}

fn expand_rooms(rooms: &Room, current: &Room) -> Room {
    rooms
      .iter()
      .map(|(&name, representations)| {
          let recursive = &representations["recursive"];

          let child_size = current
            .values()
            .next()
            .unwrap()["mundane"]
            .len();

          let expanded = recursive
            .iter()
            .flat_map(|row| {
                (0..child_size).map(move |sub_row| {
                    row.iter()
                      .flat_map(|room_name| {
                          current[room_name]["mundane"][sub_row].clone()
                      })
                      .collect::<Vec<char>>()
                })
            })
            .collect::<Vec<Vec<char>>>();

          (
              name,
              HashMap::from([("mundane".to_string(), expanded)]),
          )
      })
      .collect()
}

fn calculate_boundary_distances(
    map: &[Vec<char>],
) -> RoomPaths {
    let height = map.len();
    let width = map[0].len();

    let mut entries = Vec::new();

    for col in 0..width {
        if map[0][col] != '#' {
            entries.push((0, col));
        }
        if map[height - 1][col] != '#' {
            entries.push((height - 1, col));
        }
    }

    for row in 1..height - 1 {
        if map[row][0] != '#' {
            entries.push((row, 0));
        }
        if map[row][width - 1] != '#' {
            entries.push((row, width - 1));
        }
    }

    println!(
        "Map: {}x{}, boundary entries: {}",
        height,
        width,
        entries.len()
    );
    println!("{entries:?}");

    let mut paths = HashMap::new();

    for (i, &entry) in entries.iter().enumerate() {
        let distances = bfs(map, entry);

        for &exit in entries.iter().skip(i + 1) {
            if let Some(&distance) = distances.get(&exit) {
                paths.insert((entry, exit), distance);
            }
        }
    }

    println!(
        "Entries: {}, reachable pairs: {}",
        entries.len(),
        paths.len()
    );

    RoomPaths {
        size: height,
        openings: entries,
        distances: paths,
    }
}

fn add_edge(
    graph: &mut [Vec<(usize, usize)>],
    a: usize,
    b: usize,
    distance: usize,
) {
    graph[a].push((b, distance));
    graph[b].push((a, distance));
}

// Calculate shortest distances from one graph node to every reachable
// node. Edge weights are non-negative, so Dijkstra's algorithm applies.
//
// Reverse turns Rust's max-heap into a min-priority queue, ensuring
// that the node with the smallest tentative distance is processed first.
fn dijkstra(
    graph: &[Vec<(usize, usize)>],
    start: usize,
) -> Vec<usize> {
    let mut distances = vec![usize::MAX; graph.len()];
    let mut queue = BinaryHeap::new();

    distances[start] = 0;
    queue.push(Reverse((0, start)));

    while let Some(Reverse((distance, current))) = queue.pop() {
        if distance != distances[current] {
            continue;
        }

        for &(next, cost) in &graph[current] {
            let new_distance = distance + cost;

            if new_distance < distances[next] {
                distances[next] = new_distance;
                queue.push(Reverse((new_distance, next)));
            }
        }
    }

    distances
}



fn compose_room(
    room: char,
    rooms: &Room,
    child_paths: &HashMap<char, RoomPaths>,
) -> RoomPaths {
    let start = Instant::now();

    println!("Room {room}: starting composition");

    let template = &rooms[&room]["recursive"];

    let rows = template.len();
    let cols = template[0].len();

    let child_size = child_paths.values().next().unwrap().size;

    // Run the connectivity prepass before allocating the weighted graph.
    // This lets us discard entire child components that cannot contribute
    // to a pair of parent-boundary openings.
    let useful = find_useful_boundary_components(room, rooms, child_paths);
    let child_connectivity = &useful.child_connectivity;

    // Keep only openings on the parent boundary or connecting
    // to an adjacent child room.
    let mut active_openings: Vec<HashSet<Position>> =
      vec![HashSet::new(); rows * cols];

    for row in 0..rows {
        if row % 100 == 0 {
            println!("Room {room}: selecting openings, row {row}/{rows}");
        }

        for col in 0..cols {
            let index = row * cols + col;
            let child = template[row][col];
            let summary = &child_paths[&child];
            let connectivity = &child_connectivity[&child];
            let useful_components = &useful.child_components[index];

            for &(r, c) in &summary.openings {
                let component = connectivity.component_by_opening[&(r, c)];

                if !useful_components.contains(&component) {
                    continue;
                }
                let on_parent_boundary =
                  (row == 0 && r == 0)
                    || (row == rows - 1 && r == child_size - 1)
                    || (col == 0 && c == 0)
                    || (col == cols - 1 && c == child_size - 1);

                let connects_right =
                  col + 1 < cols
                    && c == child_size - 1
                    && child_connectivity[&template[row][col + 1]]
                    .opening_set
                    .contains(&(r, 0));

                let connects_left =
                  col > 0
                    && c == 0
                    && child_connectivity[&template[row][col - 1]]
                    .opening_set
                    .contains(&(r, child_size - 1));

                let connects_below =
                  row + 1 < rows
                    && r == child_size - 1
                    && child_connectivity[&template[row + 1][col]]
                    .opening_set
                    .contains(&(0, c));

                let connects_above =
                  row > 0
                    && r == 0
                    && child_connectivity[&template[row - 1][col]]
                    .opening_set
                    .contains(&(child_size - 1, c));

                if on_parent_boundary
                  || connects_right
                  || connects_left
                  || connects_below
                  || connects_above
                {
                    active_openings[index].insert((r, c));
                }
            }
        }
    }

    let active_count: usize =
      active_openings.iter().map(HashSet::len).sum();

    println!(
        "Room {room}: active openings = {active_count}, elapsed = {:.2?}",
        start.elapsed()
    );

    // Create graph vertices.
    let mut node_ids: Vec<HashMap<Position, usize>> =
      vec![HashMap::new(); rows * cols];

    let mut graph: Vec<Vec<(usize, usize)>> = Vec::new();

    for index in 0..rows * cols {
        if index % 100_000 == 0 {
            println!(
                "Room {room}: creating nodes {index}/{}",
                rows * cols
            );
        }

        for &opening in &active_openings[index] {
            let node = graph.len();
            node_ids[index].insert(opening, node);
            graph.push(Vec::new());
        }
    }

    println!(
        "Room {room}: graph nodes = {}, elapsed = {:.2?}",
        graph.len(),
        start.elapsed()
    );

    // Add internal shortest paths.
    for row in 0..rows {
        for col in 0..cols {
            let index = row * cols + col;
            let child = template[row][col];
            let summary = &child_paths[&child];

            for (&(entry, exit), &distance) in &summary.distances {
                if let (Some(&a), Some(&b)) = (
                    node_ids[index].get(&entry),
                    node_ids[index].get(&exit),
                ) {
                    add_edge(&mut graph, a, b, distance);
                }
            }
        }
    }

    // Connect adjacent child rooms.
    for row in 0..rows {
        for col in 0..cols {
            let index = row * cols + col;

            if col + 1 < cols {
                let right_index = index + 1;

                for (&(r, c), &node) in &node_ids[index] {
                    if c == child_size - 1 {
                        if let Some(&other) =
                          node_ids[right_index].get(&(r, 0))
                        {
                            add_edge(&mut graph, node, other, 1);
                        }
                    }
                }
            }

            if row + 1 < rows {
                let below_index = index + cols;

                for (&(r, c), &node) in &node_ids[index] {
                    if r == child_size - 1 {
                        if let Some(&other) =
                          node_ids[below_index].get(&(0, c))
                        {
                            add_edge(&mut graph, node, other, 1);
                        }
                    }
                }
            }
        }
    }

    let edge_count: usize =
      graph.iter().map(Vec::len).sum::<usize>() / 2;

    println!(
        "Room {room}: graph edges = {edge_count}, elapsed = {:.2?}",
        start.elapsed()
    );

    // Collect parent boundary openings and their graph nodes.
    let mut openings = Vec::new();
    let mut boundary_nodes = Vec::new();

    for row in 0..rows {
        for col in 0..cols {
            let index = row * cols + col;

            for (&(r, c), &node) in &node_ids[index] {
                let on_boundary =
                  (row == 0 && r == 0)
                    || (row == rows - 1 && r == child_size - 1)
                    || (col == 0 && c == 0)
                    || (col == cols - 1 && c == child_size - 1);

                if on_boundary {
                    openings.push((
                        row * child_size + r,
                        col * child_size + c,
                    ));
                    boundary_nodes.push(node);
                }
            }
        }
    }

    println!(
        "Room {room}: parent boundary openings = {}, elapsed = {:.2?}",
        boundary_nodes.len(),
        start.elapsed()
    );

    // Map each graph node to its parent boundary opening index.
    let mut boundary_indices: Vec<Vec<usize>> =
      vec![Vec::new(); graph.len()];

    for (index, &node) in boundary_nodes.iter().enumerate() {
        boundary_indices[node].push(index);
    }

    // Find connected components.
    let mut visited = vec![false; graph.len()];
    let mut components = Vec::new();

    for node in 0..graph.len() {
        if node % 1_000_000 == 0 {
            println!(
                "Room {room}: component scan {}/{}, elapsed = {:.2?}",
                node,
                graph.len(),
                start.elapsed()
            );
        }

        if visited[node] {
            continue;
        }

        let mut component = Vec::new();
        let mut queue = VecDeque::new();

        visited[node] = true;
        queue.push_back(node);

        while let Some(current) = queue.pop_front() {
            component.push(current);

            for &(next, _) in &graph[current] {
                if !visited[next] {
                    visited[next] = true;
                    queue.push_back(next);
                }
            }
        }

        let boundary_count: usize = component
          .iter()
          .map(|&node| boundary_indices[node].len())
          .sum();

        if boundary_count >= 2 {
            components.push(component);
        }
    }

    println!(
        "Room {room}: {} useful components, elapsed = {:.2?}",
        components.len(),
        start.elapsed()
    );

    // Calculate shortest distances only within useful components.
    let mut distances = HashMap::new();
    let dijkstra_start = Instant::now();

    for (component_index, component) in components.iter().enumerate() {
        let component_boundary: Vec<usize> = component
          .iter()
          .flat_map(|&node| boundary_indices[node].iter().copied())
          .collect();

        println!(
            "Room {room}: component {}/{}, nodes = {}, boundary openings = {}",
            component_index + 1,
            components.len(),
            component.len(),
            component_boundary.len()
        );

        for (i, &source_index) in component_boundary.iter().enumerate() {
            if i % 100 == 0 {
                println!(
                    "Room {room}: Dijkstra {}/{}, elapsed = {:.2?}",
                    i,
                    component_boundary.len(),
                    dijkstra_start.elapsed()
                );
            }

            let shortest = dijkstra(&graph, boundary_nodes[source_index]);

            for &target_index in component_boundary.iter().skip(i + 1) {
                let distance = shortest[boundary_nodes[target_index]];

                if distance != usize::MAX {
                    distances.insert(
                        (
                            openings[source_index],
                            openings[target_index],
                        ),
                        distance,
                    );
                }
            }
        }
    }

    println!(
        "Room {room}: nodes={}, edges={}, openings={}, distances={}, total={:.2?}",
        graph.len(),
        edge_count,
        openings.len(),
        distances.len(),
        start.elapsed()
    );

    RoomPaths {
        size: rows * child_size,
        openings,
        distances,
    }
}


#[allow(dead_code)]
fn compose_all_rooms(
    rooms: &Room,
    child_paths: &HashMap<char, RoomPaths>,
) -> HashMap<char, RoomPaths> {
    let mut result = HashMap::new();

    for &room in rooms.keys() {
        let paths = compose_room(room, rooms, child_paths);
        result.insert(room, paths);
    }

    result
}

pub fn part1(input: &str) -> usize {
    let rooms = read_rooms(input);

    // Initial level: calculate boundary distances using mundane maps.
    let mut paths: HashMap<char, RoomPaths> = rooms
      .iter()
      .map(|(&room, variants)| {
          (
              room,
              calculate_boundary_distances(&variants["mundane"]),
          )
      })
      .collect();

    // Perform all eight recursive expansions.
    for iteration in 0..=8 {
        let start = Instant::now();
        println!("Starting iteration {iteration}");

        paths = rooms
          .keys()
          .map(|&room| (room, compose_room(room, &rooms, &paths)))
          .collect();

        println!(
            "Completed iteration {iteration}: T room size = {}, elapsed = {:.2?}",
            paths[&'T'].size,
            start.elapsed()
        );
    }

    // Find the shortest distance from any left boundary opening
    // to any right boundary opening.
    let final_room = &paths[&'T'];
    let last_column = final_room.size - 1;

    let (distance, a, b) = final_room
      .distances
      .iter()
      .filter_map(|(&(a, b), &distance)| {
          if a.1 == 0 && b.1 == last_column {
              Some((distance, a, b))
          } else if b.1 == 0 && a.1 == last_column {
              // The pair is stored the other way round, so swap it.
              Some((distance, b, a))
          } else {
              None
          }
      })
      .min()
      .unwrap();
    println!("entry: {:?}, exit: {:?}", a, b);
    distance
}

pub fn part2(_input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use std::time::Instant;
    use super::*;

    const INPUT: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;


    const INPUT2: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

#...#
....#
..#..
#...#
#....


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

...##
#...#
..#..
#..##
...##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

#..##
###.#
.....
#.###
##...


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#....
.....
##..#
##...
"#;

    #[test]
    fn test_part1_get_char_from_virtual_room() {
        let expected = r"##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
###.##..###..###..#####.####.##..###..#####.####.####.##..###..#####.#
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#.#####..###..###..##.####.#####..###..##.####.####.#####..###..##.###
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##..###..###..####.###..##..###..###..####..##..###..###..###..####..#
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#..###..###..###.####..####..###..###..##..####..###..###..###..##..##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##..##..####..###..###..##..###..###..####..##..###..###..###..####..#
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#..####..##..###..###..####..###..###..##..####..###..###..###..##..##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##..####.###..##..#####.####.###..##..###..###..#####.###..##..###..##
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#..###.####..####..##.####.####..####..###..###..##.####..####..###..#
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
###.###..###..####.###..##..#####.##..###..#####.##..#####.##..###..##
..#....#....#....#....#....#....#....#....#....#....#....#....#....#..
#.####..###..###.####..####..##.#####..###..##.#####..##.#####..###..#
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##
##.####.####.####.####.####.####.####.####.####.####.####.####.####.##";

        let rooms = read_rooms(INPUT);
        let expected_map = read_matrix(expected);


        for i in 0..expected_map.len() {
            for j in 0..expected_map[0].len() {
                assert_eq!(get_char_from_virtual_room(&rooms, (i, j), 8), expected_map[i][j], "Error at location ({i}, {j})");
            }
        }
    }

    #[test]
    fn test_part1_expand_rooms() {
        let rooms = read_rooms(INPUT);
        let expanded = expand_rooms(&rooms, &rooms);

        let expected = r"##.####.####.####.####.##
###.##..####..###..####.#
..#....#....#....#....#..
#.#####..##..###..###.###
##.####.####.####.####.##
##.####.####.####.####.##
#..#####.##..#####.###..#
..#....#....#....#....#..
##..##.#####..##.####..##
##.####.####.####.####.##
##.####.####.####.####.##
##..###..###..##..####..#
..#....#....#....#....#..
#...##...##..####..##...#
##.####.####.####.####.##
##.####.####.####.####.##
##..###..###..##..#####.#
..#....#....#....#....#..
#..###..###..####..##.###
##.####.####.####.####.##
##.####.####.####.####.##
###.####.###..####.###..#
..#....#....#....#....#..
#.####.####..###.####..##
##.####.####.####.####.##";

        let expected_map = read_matrix(expected);
        let actual = &expanded[&'T']["mundane"];

        assert_eq!(actual, &expected_map);
    }

    #[test]
    fn test_part2_1() {
        let input = "";
        assert_eq!(part2(input), 0);
    }

    #[test]
    fn test_find_connectivity() {
        let input = read_rooms(INPUT);
        let expected: HashMap<char, Vec<(String, usize)>> = HashMap::from([
            ('t', vec![("TR".to_string(), 4), ("BL".to_string(), 4)]),
            ('T', vec![
                ("TR".to_string(), 4),
                ("TB".to_string(), 6),
                ("TL".to_string(), 8),
                ("RB".to_string(), 4),
                ("RL".to_string(), 6),
                ("BL".to_string(), 4),
            ]),
            ('2', vec![("TL".to_string(), 4), ("RB".to_string(), 4)]),
            ('9', vec![]),
        ]);

        let conn = find_connectivity(&input);
        assert_eq!(conn, expected)
    }

    #[test]
    fn test_calculate_paths() {
        let input = read_rooms(INPUT);

        let rooms = expand_rooms(&input, &input);

        let expected_all = HashMap::from([
            (
                'T', // replace with the real room key
                RoomPaths {
                    size: 25,
                    openings: vec![
                        (0, 2), (24, 2), (0, 7), (24, 7), (0, 12), (24, 12), (0, 17), (24, 17), (0, 22), (24, 22),
                        (2, 0), (2, 24), (7, 0), (7, 24), (12, 0), (12, 24), (17, 0), (17, 24), (22, 0), (22, 24),
                    ],
                    distances: HashMap::from([
                        (((12, 0), (12, 24)), 40),
                    ]),
                },
            ),
            (
                't', // replace with the real room key
                RoomPaths {
                    size: 25,
                    openings: vec![
                        (0, 2), (24, 2), (0, 7), (24, 7), (0, 12), (24, 12), (0, 17), (24, 17), (0, 22), (24, 22),
                        (2, 0), (2, 24), (7, 0), (7, 24), (12, 0), (12, 24), (17, 0), (17, 24), (22, 0), (22, 24),
                    ],
                    distances: HashMap::from([
                        (((24, 12), (12, 0)), 24),
                        (((0, 12), (12, 24)), 24),
                    ]),
                },
            ),
            (
                '9', // replace with the real room key
                RoomPaths {
                    size: 25,
                    openings: vec![
                        (0, 2), (24, 2), (0, 7), (24, 7), (0, 12), (24, 12), (0, 17), (24, 17), (0, 22), (24, 22),
                        (2, 0), (2, 24), (7, 0), (7, 24), (12, 0), (12, 24), (17, 0), (17, 24), (22, 0), (22, 24)
                    ],
                    distances: HashMap::from([]),
                },
            ),
        ]);

        for (name, expected) in &expected_all {
            let actual = calculate_boundary_distances(&rooms[name]["mundane"]);
            assert_eq!(&actual, expected, "room {name}");
        }
    }

    #[test]
    fn test_eight_iterations() {
        let rooms = read_rooms(INPUT);

        // Initial level: calculate boundary distances using mundane maps.
        let mut paths: HashMap<char, RoomPaths> = rooms
          .iter()
          .map(|(&room, variants)| {
              (
                  room,
                  calculate_boundary_distances(&variants["mundane"]),
              )
          })
          .collect();

        // Perform all eight recursive expansions.
        for iteration in 0..=8 {
            let start = Instant::now();
            println!("Starting iteration {iteration}");

            paths = rooms
              .keys()
              .map(|&room| (room, compose_room(room, &rooms, &paths)))
              .collect();

            println!(
                "Completed iteration {iteration}: T room size = {}, elapsed = {:.2?}",
                paths[&'T'].size,
                start.elapsed()
            );
        }

        // Find the shortest distance from any left boundary opening
        // to any right boundary opening.
        let final_room = &paths[&'T'];
        let last_column = final_room.size - 1;

        let shortest = final_room
          .distances
          .iter()
          .filter_map(|(&(a, b), &distance)| {
              let left_to_right =
                (a.1 == 0 && b.1 == last_column)
                  || (b.1 == 0 && a.1 == last_column);

              left_to_right.then_some(distance)
          })
          .min();

        assert_eq!(shortest, Some(19_472_200));
    }

    #[test]
    fn test_zero_iterations() {
        let rooms = read_rooms(INPUT);

        // Initial level: calculate boundary distances using mundane maps.
        let paths: HashMap<char, RoomPaths> = rooms
          .iter()
          .map(|(&room, variants)| {
              (
                  room,
                  calculate_boundary_distances(&variants["mundane"]),
              )
          })
          .collect();

        // No recursive expansions.

        // Find the shortest distance from any left boundary opening
        // to any right boundary opening.
        let final_room = &paths[&'T'];
        let last_column = final_room.size - 1;

        let shortest = final_room
          .distances
          .iter()
          .filter_map(|(&(a, b), &distance)| {
              let left_to_right =
                (a.1 == 0 && b.1 == last_column)
                  || (b.1 == 0 && a.1 == last_column);

              left_to_right.then_some(distance)
          })
          .min();

        // Replace with the expected distance for the initial mundane T room.
        assert_eq!(shortest, Some(6));
    }

    #[test]
    fn test_one_iteration() {
        let rooms = read_rooms(INPUT);

        // Initial level: calculate boundary distances using mundane maps.
        let mut paths: HashMap<char, RoomPaths> = rooms
          .iter()
          .map(|(&room, variants)| {
              (
                  room,
                  calculate_boundary_distances(&variants["mundane"]),
              )
          })
          .collect();

        // Perform one recursive expansion.
        let start = Instant::now();
        println!("Starting iteration 1");

        paths = rooms
          .keys()
          .map(|&room| (room, compose_room(room, &rooms, &paths)))
          .collect();

        println!(
            "Completed iteration 1: T room size = {}, elapsed = {:.2?}",
            paths[&'T'].size,
            start.elapsed()
        );

        // Find the shortest distance from any left boundary opening
        // to any right boundary opening.
        let final_room = &paths[&'T'];
        let last_column = final_room.size - 1;

        let shortest = final_room
          .distances
          .iter()
          .filter_map(|(&(a, b), &distance)| {
              let left_to_right =
                (a.1 == 0 && b.1 == last_column)
                  || (b.1 == 0 && a.1 == last_column);

              left_to_right.then_some(distance)
          })
          .min();

        assert_eq!(shortest, Some(40));
    }

    #[test]
    fn test_two_iterations_reference() {
        let rooms = read_rooms(INPUT2);

        let once = expand_rooms(&rooms, &rooms);
        let twice = expand_rooms(&rooms, &once);

        for row in &twice[&'T']["mundane"] {
            println!("{}", row.iter().collect::<String>());
        }

        let expected = calculate_boundary_distances(&twice[&'T']["mundane"]);

        let last_column = expected.size - 1;

        let shortest = expected
          .distances
          .iter()
          .filter_map(|(&(a, b), &distance)| {
              let left_to_right =
                (a.1 == 0 && b.1 == last_column)
                  || (b.1 == 0 && a.1 == last_column);

              left_to_right.then_some(distance)
          })
          .min()
          .unwrap();

        let mut paths: HashMap<char, RoomPaths> = rooms
          .iter()
          .map(|(&room, variants)| {
              (
                  room,
                  calculate_boundary_distances(&variants["mundane"]),
              )
          })
          .collect();

        paths = compose_all_rooms(&rooms, &paths);
        paths = compose_all_rooms(&rooms, &paths);

        let actual = &paths[&'T'];
        let last_column = actual.size - 1;

        let actual_shortest = actual
          .distances
          .iter()
          .filter_map(|(&(a, b), &distance)| {
              let left_to_right =
                (a.1 == 0 && b.1 == last_column)
                  || (b.1 == 0 && a.1 == last_column);

              left_to_right.then_some(distance)
          })
          .min()
          .unwrap();

        assert_eq!(actual_shortest, shortest);
    }

    /* Very very slow
    #[test]
    fn test_three_iterations_reference() {
        let rooms = read_rooms(INPUT2);

        // Materialise three recursive expansions.
        let once = expand_rooms(&rooms, &rooms);
        let twice = expand_rooms(&rooms, &once);
        let thrice = expand_rooms(&rooms, &twice);

        let expected =
          calculate_boundary_distances(&thrice[&'T']["mundane"]);

        let last_column = expected.size - 1;

        let shortest = expected
          .distances
          .iter()
          .filter_map(|(&(a, b), &distance)| {
              let left_to_right =
                (a.1 == 0 && b.1 == last_column)
                  || (b.1 == 0 && a.1 == last_column);

              left_to_right.then_some(distance)
          })
          .min()
          .unwrap();

        let actual_shortest = part1(INPUT2);

        assert_eq!(actual_shortest, shortest);
    }
    */

    #[test]
    fn test_union_find_connectivity() {
        let rooms = read_rooms(INPUT);

        let mut paths: HashMap<char, RoomPaths> = rooms
          .iter()
          .map(|(&room, variants)| {
              (
                  room,
                  calculate_boundary_distances(&variants["mundane"]),
              )
          })
          .collect();

        for _ in 0..=2 {
            let next = rooms
              .keys()
              .map(|&room| {
                  (room, compose_room(room, &rooms, &paths))
              })
              .collect();

            paths = next;
        }

        for &room in rooms.keys() {
            let components =
              find_useful_boundary_components(room, &rooms, &paths);

            let expected = &compose_room(room, &rooms, &paths);

            let actual_pairs: HashSet<(Position, Position)> = components
              .boundary_components
              .iter()
              .flat_map(|component| {
                  component.iter().enumerate().flat_map(
                      move |(i, &a)| {
                          component.iter().skip(i + 1).map(
                              move |&b| (a, b),
                          )
                      },
                  )
              })
              .collect();

            let expected_pairs: HashSet<(Position, Position)> =
              expected.distances.keys().copied().collect();

            assert_eq!(
                actual_pairs, expected_pairs,
                "Connectivity mismatch for room {room}"
            );
        }
    }

    #[test]
    fn test_part1() {
        let result = part1(include_str!("../inputs/day12.txt"));
        assert_eq!(result, 882507599436548);
    }
}
