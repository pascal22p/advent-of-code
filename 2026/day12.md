# Day 12, Part 1 — Recursive Room Composition with Boundary Summaries

# Warning: the solution does not exploit a property of the input

> **This implementation is general. It does not take advantage of a structural property of the input that would allow a shortcut.**

<details>
<summary>What is the property?</summary>

The shortest left-to-right path starts and ends in the middle row of the room.

For the puzzle input, the shortest path has its entry at `(3065533128900, 0)` and its exit at `(3065533128900, 6131066257800)`. The map is 19^10 cells wide, and `3065533128900 = (19^10 - 1) / 2`, so both ends are on the exact middle row.

This appears to happen because only room `T` connects its left and right edges, and `T` appears only in the middle row of the templates. It was inferred from the example and the result. The puzzle statement says nothing about it.

</details>

## What the code does instead

`compose_room` computes the full set of boundary-to-boundary distances at every level and makes no assumptions about the input beyond what the puzzle states.

## Why this matters

- **Performance:** a solution specialised to this input could do much less work.
- **Correctness:** the property belongs to this input, not to the puzzle. A hard-coded shortcut could give a wrong answer on a different layout, so verify it first or keep the general solution as a fallback.

## 1. The problem this code solves

Each room type has two representations:

- **`mundane`**: a concrete grid of walls (`#`) and open cells.
- **`recursive`**: a template whose cells contain room-type identifiers. Replacing every identifier with that room's recursive template produces a larger room; at the deepest level, identifiers resolve to mundane grids.

The task is to find the shortest path from any open cell on the left edge of the fully expanded `T` room to any open cell on its right edge.

Materialising the complete grid is impractical. Each recursive level multiplies the side length by the template side length, so the number of cells grows quadratically with that factor at every level.

The implementation avoids building the expanded grid. Instead, it repeatedly composes compact summaries that preserve exactly the information a surrounding room needs: which positions on the room's boundary are connected, and the shortest distance between each reachable pair.

This is a form of **hierarchical shortest-path computation**. It is related to [graph contraction](https://en.wikipedia.org/wiki/Contraction_(graph_theory)) and [separator-based graph methods](https://en.wikipedia.org/wiki/Graph_separator): the interior of a region is abstracted away, while selected boundary states preserve the routes that can pass through the region.

## 2. The key distinction: room types versus room instances

Several parts of the implementation make more sense once these two concepts are kept separate.

### Room type

A room type is identified by a character such as `T`, `t`, `9`, or `2`. There is one reusable summary for each type in:

```rust
HashMap<char, RoomPaths>
```

For example, `child_paths[&'t']` describes the boundary connectivity of a room of type `t` at the current composition level.

### Room instance

A recursive template can contain many occurrences of the same room type. For example:

```text
T t T
9 t 2
T t T
```

There are three occurrences of `t`, but only one `child_paths[&'t']` summary. Each occurrence uses that same local summary, but it occupies a different position in the parent template.

The occurrence is identified by its template coordinates `(row, col)`. The code gives each occurrence its own range of global Union-Find IDs and its own graph-node lookup. Its position in the larger parent is calculated by adding the occurrence's offset:

```rust
(
    row * child_size + local_row,
    col * child_size + local_col,
)
```

So `child_paths` is indexed by **room type**, while `offsets`, `child_components`, `active_openings`, and `node_ids` are indexed by **room occurrence**.

## 3. The summary data structure

The central data type is:

```rust
struct RoomPaths {
    size: usize,
    openings: Vec<Position>,
    distances: PathMap,
}
```

with:

```rust
type Position = (usize, usize);
type PathMap = HashMap<(Position, Position), usize>;
```

The fields mean:

- `size`: the side length of the square room represented by the summary;
- `openings`: every open cell on that room's outer boundary;
- `distances`: shortest internal distances between reachable pairs of boundary openings.

A pair is absent from `distances` when its openings are disconnected. The implementation stores only one ordering of each pair, because all represented paths are undirected.

For example, if openings `A` and `B` are connected by a shortest path of length 12, the map stores either `(A, B) -> 12` or `(B, A) -> 12`, not both.

The summary deliberately says nothing about individual interior cells. Once the boundary-to-boundary distances are known, the next composition level does not need the room's full grid.

## 4. The overall execution in `part1`

The main flow is:

```rust
let rooms = read_rooms(input);

let mut paths: HashMap<char, RoomPaths> = rooms
    .iter()
    .map(|(&room, variants)| {
        (room, calculate_boundary_distances(&variants["mundane"]))
    })
    .collect();

for iteration in 0..=8 {
    paths = rooms
        .keys()
        .map(|&room| (room, compose_room(room, &rooms, &paths)))
        .collect();
}
```

### Initialisation

`read_rooms` parses the input into the `Room` structure. Each room type has its recursive template and mundane grid.

`calculate_boundary_distances` is then called on every mundane grid. The initial `paths` map therefore contains one summary per room type, describing its unexpanded, mundane room.

### Repeated composition

Each iteration creates a new `HashMap<char, RoomPaths>` by composing every room type from the summaries in the previous `paths` map.

This is important: all calls to `compose_room` in one pass receive the same previous-level `paths`. The new map is collected separately and replaces the old map only after the iterator has produced all entries.

The variable `paths` is mutable because its value is replaced at each iteration. The room summaries are not mutated in place; a new summary is calculated for each room type.

**Iteration-count detail:** the range `0..=8` is inclusive, so it executes nine calls to `compose_room`, with iteration labels 0 through 8. The comments in the supplied code say “all eight recursive expansions”, but the Rust range itself performs nine composition passes. If the intended number of passes is eight, the range should be `0..8`. The test named `test_eight_iterations` uses the same inclusive range and therefore also performs nine passes.

After the final pass, `paths[&'T']` represents the final composed `T` room. `part1` selects the minimum stored distance whose endpoints lie on opposite left and right outer edges.

## 5. Creating the initial summaries: BFS

### `calculate_boundary_distances`

This function scans the four edges of a mundane grid and collects every non-wall cell. The top and bottom scans include the corners; the left and right scans exclude them to avoid duplicates.

For every boundary opening, it runs:

```rust
let distances = bfs(map, entry);
```

### `bfs`

`bfs` uses a `VecDeque` as a first-in, first-out queue. Starting at the supplied opening, it visits open cells in the four cardinal directions and records the distance at which each cell is first reached.

Every grid move costs exactly one, so this is an unweighted graph. [Breadth-first search (BFS)](https://en.wikipedia.org/wiki/Breadth-first_search) discovers vertices in nondecreasing distance order; consequently, the first distance recorded for a cell is its shortest distance from the start.

`calculate_boundary_distances` looks up the other boundary openings in the BFS result and stores reachable pairs in `RoomPaths.distances`.

If a mundane room has multiple disconnected open regions, BFS from an opening reaches only the region containing that opening. Openings in different regions therefore have no pair stored between them.

At the end of this initial stage, the composition algorithm needs the recursive templates and these `RoomPaths` summaries. It does not need to expand the mundane grids into a larger map.

## 6. `compose_room`: the composition pipeline

The signature is:

```rust
fn compose_room(
    room: char,
    rooms: &Room,
    child_paths: &HashMap<char, RoomPaths>,
) -> RoomPaths
```

`room` is the type of the parent currently being composed. `rooms[&room]["recursive"]` is its template. `child_paths` contains the previously calculated summary for every child room type.

The function performs these stages:

1. analyse connectivity with a lightweight Union-Find prepass;
2. select the useful openings in each child occurrence;
3. create graph vertices for those openings;
4. add weighted edges for paths inside child rooms;
5. add unit-weight edges between adjacent child rooms;
6. identify graph components that contain at least two parent-boundary openings;
7. run Dijkstra to calculate the parent's boundary-to-boundary distances;
8. return a new `RoomPaths` summary for the parent.

The critical point is that the connectivity prepass runs on the **current parent's recursive template**, using the child summaries supplied from the previous composition level. It does not expand child rooms into cells.

### 6.1 Determine the parent layout and child size

```rust
let template = &rooms[&room]["recursive"];
let rows = template.len();
let cols = template[0].len();
let child_size = child_paths.values().next().unwrap().size;
```

The template gives the arrangement of child-room instances. Each template cell is one child occurrence. `child_size` is the side length represented by each child summary.

The composed parent has side length `rows * child_size` (the code assumes square, compatible room dimensions).

`child_size` is obtained from an arbitrary value in `child_paths`; this relies on every room type having the same summary size at a given iteration.

## 7. Union-Find: finding useful connectivity before allocating the graph

The previous graph-building approach could create a large weighted graph and only afterwards discover that many connected regions could never contribute to the parent's boundary summary.

The new code first performs a connectivity-only pass. It uses **[disjoint-set union](https://en.wikipedia.org/wiki/Disjoint-set_data_structure)**, commonly called **Union-Find**, to merge connected components without storing weighted paths or constructing graph edges.

The companion Union-Find walkthrough explains the `parent` and `size` arrays, path compression, and union by size. The important properties used here are:

- `find(x)` returns the representative (root) of the set containing `x`;
- `union(a, b)` merges the sets containing `a` and `b`;
- path compression makes later lookups faster;
- union by size keeps the trees shallow.

The actual `UnionFind` implementation is:

```rust
struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
}
```

Each element is identified by its array index. Initially every element is its own root. A `union` attaches one root below another, and `find` compresses the path to the root.

There are two distinct Union-Find levels in the prepass.

### 7.1 Local connectivity for each child-room type

`calculate_child_connectivity` receives one `RoomPaths` summary and returns:

```rust
struct ChildConnectivity {
    component_by_opening: HashMap<Position, usize>,
    opening_set: HashSet<Position>,
    component_count: usize,
}
```

The function first assigns an index to each opening in `paths.openings`, then creates a Union-Find with one element per opening.

For every pair in `paths.distances`, it unions the indices of the two endpoints:

```rust
for &(entry, exit) in paths.distances.keys() {
    let a = opening_ids[&entry];
    let b = opening_ids[&exit];
    union_find.union(a, b);
}
```

Why is it valid to union every stored pair? A stored distance means that a path exists between those two openings inside this room. They must therefore belong to the same connected component.

After all pairs have been processed, the function calls `find` for each opening and maps the resulting roots to compact component IDs starting at zero.

The returned fields are:

- `component_by_opening`: maps each local opening coordinate to its local component ID;
- `opening_set`: a set of all local opening coordinates, useful for quick interface checks;
- `component_count`: the number of local components, including components with only one boundary opening.

These component IDs describe the **room type's summary**. They are not yet unique to a physical occurrence in the parent template.

The caller calculates this information once per room type:

```rust
let child_connectivity: HashMap<char, ChildConnectivity> =
    child_paths
        .iter()
        .map(|(&name, paths)| {
            (name, calculate_child_connectivity(paths))
        })
        .collect();
```

If the parent template contains room type `t` in ten places, this local calculation is still done once for `t`. Each of those ten occurrences reuses the result.

### 7.2 Give every child occurrence its own global IDs

The next step is what distinguishes repeated instances of the same type:

```rust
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
```

`index = row * cols + col` converts a two-dimensional template position into a flat occurrence index.

`offsets[index]` is the starting global Union-Find ID range assigned to that occurrence. The range contains one global ID for each local component of its room type.

Suppose the template contains two occurrences of room `t`, and `t` has three local components. The first occurrence might receive global IDs `0, 1, 2`; the second occurrence receives a different range, for example `7, 8, 9` (the exact values depend on earlier template cells).

The local component ID `1` is reusable for both occurrences, but its global IDs differ:

```rust
offsets[first_index]  + 1
offsets[second_index] + 1
```

This is how the prepass keeps repeated physical instances separate while reusing the same room-type connectivity calculation.

The global Union-Find is then created with one element for every local component of every child occurrence:

```rust
let mut union_find = UnionFind::new(total_components);
```

### 7.3 Merge components across child interfaces

The prepass visits each child occurrence and checks only its right and bottom neighbours. This is sufficient because each adjacency is processed once.

For a right-hand neighbour:

- the current child opening must be on its right edge (`c == child_size - 1`);
- the neighbouring child must have an opening on its left edge at the same local row (`(r, 0)`).

If both openings exist, their local component IDs are converted to occurrence-specific global IDs and unioned:

```rust
union_find.union(
    offsets[index] + component_a,
    offsets[right_index] + component_b,
);
```

The below-neighbour case is analogous: the current opening must be on the bottom edge, and the child below must have an opening at `(0, c)`.

The two openings occupy adjacent cells in the expanded parent grid, so crossing between them costs one movement step. The prepass only needs to know that they connect; it does not need to store that weight.

After these unions, the global Union-Find represents connectivity across the entire parent composition. It does so without creating weighted graph vertices or edges.

### 7.4 Identify parent-boundary components

The prepass now examines each opening in every child occurrence. It determines whether that opening lies on the outer boundary of the parent:

```rust
let on_boundary =
    (row == 0 && r == 0)
    || (row == rows - 1 && r == child_size - 1)
    || (col == 0 && c == 0)
    || (col == cols - 1 && c == child_size - 1);
```

For an opening on the parent boundary, the code:

1. obtains the global Union-Find root for its occurrence-specific component;
2. translates its local coordinate into parent coordinates;
3. groups the parent coordinate under that global root.

The coordinate translation is:

```rust
let parent_position = (
    row * child_size + r,
    col * child_size + c,
);
```

For example, if a child occurrence starts at parent coordinate `(10, 15)` and its local opening is `(2, 3)`, the corresponding parent coordinate is `(12, 18)`.

A global component is useful only if it contains at least two openings on the parent's outer boundary. The parent's `RoomPaths` summary stores distances between pairs of parent-boundary openings. A component touching zero or one such opening cannot contribute any pair.

The code therefore retains only roots for which:

```rust
openings.len() >= 2
```

It then builds `child_components[index]`. For each child occurrence, this records every local component whose global root is useful.

This is an important detail: a retained child component does **not** itself have to touch the parent's outer boundary. It may be an intermediate component that connects to another child, which eventually connects to two parent-boundary openings. Removing that intermediate component would break a valid route.

The prepass returns:

```rust
struct UsefulComponents {
    child_connectivity: HashMap<char, ChildConnectivity>,
    child_components: Vec<HashSet<usize>>,
    boundary_components: Vec<Vec<Position>>,
}
```

- `child_connectivity` is the reusable local connectivity for each room type.
- `child_components[index]` identifies the local components to keep for the particular child occurrence at flat template index `index`.
- `boundary_components` groups parent-boundary positions by useful global component. It is also useful for validation and diagnostics; `compose_room` uses the child component selection to build its weighted graph.

This is the key pruning step: entire child-local connected components that cannot connect two parent-boundary openings are excluded before graph allocation.

## 8. Selecting active openings

The prepass identifies which child components can matter. `compose_room` next decides which openings within those components need to become graph vertices.

```rust
let mut active_openings: Vec<HashSet<Position>> =
    vec![HashSet::new(); rows * cols];
```

There is one set per child occurrence, not one set per room type.

For each occurrence, the function examines its summary's openings. It first finds the local component ID:

```rust
let component = connectivity.component_by_opening[&(r, c)];
```

If that component is not in `useful.child_components[index]`, the opening is skipped.

Otherwise, the opening is active if it is either:

1. on the outer boundary of the parent; or
2. on an edge shared with an adjacent child that has a matching opening.

The four interface checks are symmetric:

- right: current `(r, child_size - 1)` matches neighbour `(r, 0)`;
- left: current `(r, 0)` matches neighbour `(r, child_size - 1)`;
- below: current `(child_size - 1, c)` matches neighbour `(0, c)`;
- above: current `(0, c)` matches neighbour `(child_size - 1, c)`.

An opening that is neither on the parent's outer boundary nor connected to a neighbouring child is not needed in the composed graph. It cannot be used to enter or leave this child from the rest of the parent.

Notice the two levels of filtering:

- the Union-Find prepass removes entire local components that cannot contribute to a parent-boundary pair;
- active-opening selection removes individual openings that are not on the parent boundary or a child interface.

## 9. Building the weighted graph

The graph is represented as an [adjacency list](https://en.wikipedia.org/wiki/Adjacency_list):

```rust
Vec<Vec<(usize, usize)>>
```

Each graph node is an active child-local opening. Each adjacency entry stores `(neighbour_node_id, edge_weight)`.

### 9.1 Create a graph node for each active opening

```rust
let mut node_ids: Vec<HashMap<Position, usize>> =
    vec![HashMap::new(); rows * cols];
let mut graph: Vec<Vec<(usize, usize)>> = Vec::new();
```

`node_ids[index]` maps a local opening coordinate to its graph node ID for that particular child occurrence.

This is another place where the code distinguishes repeated occurrences. Two occurrences of the same room type may both have an opening at `(2, 0)`, but they receive different graph node IDs because they are in different `node_ids[index]` maps.

### 9.2 Add paths inside each child

For each child occurrence, the code looks at the room type's precomputed `summary.distances`:

```rust
for (&(entry, exit), &distance) in &summary.distances {
    if let (Some(&a), Some(&b)) = (
        node_ids[index].get(&entry),
        node_ids[index].get(&exit),
    ) {
        add_edge(&mut graph, a, b, distance);
    }
}
```

If both endpoints are active graph nodes, an undirected weighted edge is added with the child's shortest internal distance.

The child interior is not traversed again. Its shortest-path calculation has already been summarised in `RoomPaths` at the previous level.

`add_edge` adds the edge in both directions:

```rust
graph[a].push((b, distance));
graph[b].push((a, distance));
```

### 9.3 Add connections between adjacent children

The graph also needs to represent a single move from one child room into its neighbour.

For each child occurrence, the code checks its right and bottom neighbours. If both sides have matching active openings, it adds an edge of weight `1`.

Only right and bottom are processed because `add_edge` creates an undirected edge. Processing left and above as well would add duplicates.

At this point, the graph represents routes through the parent:

- a weighted edge represents a shortest path inside one child;
- a weight-one edge represents a move across a shared child boundary.

## 10. Extract the parent boundary openings

The graph contains active openings from all child occurrences. The next step identifies which of those nodes lie on the outer boundary of the parent.

The same outer-boundary test used in the prepass is applied. For each matching node, the code stores:

```rust
openings.push((
    row * child_size + r,
    col * child_size + c,
));
boundary_nodes.push(node);
```

The two vectors use matching indices:

- `openings[i]` is the coordinate in the parent room;
- `boundary_nodes[i]` is the graph node representing that opening.

The parent coordinates are not stored in the child summary. They are calculated here from the child occurrence's template position and its local opening coordinate.

## 11. Find graph components and discard those that cannot contribute

The Union-Find prepass has already predicted which global components are useful. The weighted graph is now built from the retained openings and edges.

The code still performs a graph traversal over this actual weighted graph. This identifies its [connected components](https://en.wikipedia.org/wiki/Component_(graph_theory)) and ensures Dijkstra is run only among boundary openings that are connected in the graph.

`boundary_indices[node]` maps a graph node back to the indices of parent-boundary openings represented by it. The code then uses BFS-style traversal with a `VecDeque` to collect graph connected components.

For each graph component, it counts the parent-boundary openings represented by its nodes. Components with fewer than two parent-boundary openings are discarded, because they cannot provide a pairwise distance for the parent summary.

The traversal uses the standard graph-component idea: a component is a maximal set of vertices in which every pair is joined by a path ([connected components](https://en.wikipedia.org/wiki/Component_(graph_theory))). This graph traversal is not redundant with the prepass:

- the prepass is a cheap connectivity filter over local components and interfaces, performed before graph allocation;
- the later traversal checks and groups the actual graph that was constructed, so shortest-path work can be restricted to its connected components.

## 12. Calculate the parent's boundary distances with Dijkstra

For each retained graph component, the code gathers its parent-boundary opening indices. It then runs Dijkstra from each boundary opening and records distances to the later openings in that component.

[Dijkstra's algorithm](https://en.wikipedia.org/wiki/Dijkstra%27s_algorithm) is appropriate because graph edges have non-negative but not necessarily equal weights:

- child-internal edges can have weights greater than one;
- edges between adjacent children have weight one.

BFS would not in general find shortest paths in this weighted graph.

### 12.1 The priority queue

The implementation begins with:

```rust
let mut distances = vec![usize::MAX; graph.len()];
let mut queue = BinaryHeap::new();

distances[start] = 0;
queue.push(Reverse((0, start)));
```

Rust's `BinaryHeap` is a max-heap: by default, the greatest item is popped first. `Reverse` reverses the ordering, so `Reverse((distance, node))` makes the smallest tentative distance come out first. It therefore acts as a min-priority queue.

### 12.2 Relaxing edges

When a node is popped, the code checks whether the queue entry is stale:

```rust
if distance != distances[current] {
    continue;
}
```

A better route to the same node may have been discovered after an older, longer entry was pushed. The stale entry can be ignored.

For every neighbour, the algorithm calculates:

```rust
let new_distance = distance + cost;
```

If this is smaller than the best known distance, it updates the distance and pushes a new queue entry.

This is the standard [Dijkstra algorithm](https://en.wikipedia.org/wiki/Dijkstra%27s_algorithm) for a graph with non-negative edge weights.

### 12.3 Store each boundary pair once

For each source boundary opening, the code stores distances only to later openings in the same component. This avoids storing both `(A, B)` and `(B, A)`.

The resulting `RoomPaths` contains:

- the parent room's side length (`rows * child_size`);
- every open position on the parent's outer boundary;
- the shortest distance between every reachable pair of those openings.

It is the same kind of summary as the initial mundane-room summary, but it describes a much larger recursively composed room.

## 13. Why the composition preserves shortest paths

The summary approach relies on three observations.

### 13.1 A route between child rooms must cross their shared boundary

A path cannot move from one child occurrence to another without leaving one through a boundary opening and entering the next through the matching opening. The weight-one interface edge represents exactly that move.

### 13.2 A route inside a child can be replaced by its shortest summary distance

Suppose a route enters a child through opening `A` and leaves through opening `B`. The child's summary stores the shortest distance between `A` and `B`.

Replacing the route's portion inside that child with the stored shortest path cannot make the overall route longer. Conversely, each stored distance represents a real path inside that child. Therefore, a path in the composed weighted graph corresponds to a valid path in the expanded maze, with the same total length when each weighted edge is interpreted as its child path.

### 13.3 The next level only needs the current room's outer boundary

At the next composition level, the current parent is itself one child room. A larger room can enter or leave it only through its outer boundary. Its internal openings do not need to be exposed any further.

Therefore, preserving shortest distances between the current room's boundary openings is sufficient for the next composition.

Together, these observations explain why the algorithm can compose summaries repeatedly without materialising the full grid.

## 14. The role of the other functions

Not every function in the file is part of the `part1` execution path.

| Function | Purpose | Used by `part1`? |
|---|---|---:|
| `read_rooms` | Parse recursive and mundane room representations. | Yes |
| `bfs` | Find shortest paths in an unweighted grid. | Yes, through summary creation |
| `calculate_boundary_distances` | Create the initial summary for each mundane room. | Yes |
| `calculate_child_connectivity` | Recover local opening components from a `RoomPaths` summary. | Yes, through the prepass |
| `find_useful_boundary_components` | Identify useful components across all child occurrences in the current template. | Yes |
| `compose_room` | Compose one room type from the previous-level child summaries. | Yes |
| `dijkstra` | Find shortest paths in the weighted composition graph. | Yes |
| `add_edge` | Add an undirected weighted graph edge. | Yes |
| `compose_all_rooms` | Convenience wrapper that composes every room type once. | No; tests use it |
| `expand_rooms` | Materialise a small recursive expansion for reference tests. | No |
| `get_char_from_virtual_room` | Retrieve one cell from a virtual expansion without materialising the whole grid. | No |
| `find_connectivity` | Inspect connected components in mundane maps and report edge-to-edge connections. | No |
| `part2` | Placeholder returning zero. | No |

`expand_rooms` and `get_char_from_virtual_room` are useful for validating the recursive layout on small examples. They are not how the main algorithm performs its repeated compositions.

## 15. What the tests validate

The tests cover several different layers of the approach:

- `test_part1_get_char_from_virtual_room` checks individual cells obtained from the virtual recursive representation against a known expanded map.
- `test_part1_expand_rooms` checks that materialising one small expansion produces the expected grid.
- `test_calculate_paths` checks boundary openings and distances for mundane rooms.
- `test_zero_iterations` checks the initial mundane `T` summary.
- `test_one_iteration` checks one call to the composition process.
- `test_two_iterations_reference` compares two summary-composition passes with two explicitly materialised expansions.
- `test_eight_iterations` checks the final expected left-to-right distance for the configured loop.
- `test_union_find_connectivity` compares the parent-boundary pairs grouped by the prepass with the boundary pairs present in the composed `RoomPaths` result.
- `test_part1` checks the actual puzzle input's final answer.

The reference-expansion tests are particularly valuable: they compare the compressed algorithm against a direct grid expansion on a size small enough to materialise.

## 16. Complexity and why the prepass helps

Let:

- `k` be the number of child occurrences in the recursive template;
- `b` be the number of boundary openings in a child summary;
- `v` and `e` be the number of vertices and edges in the filtered weighted graph;
- `p` be the number of parent-boundary openings retained for a useful component.

The initial mundane summaries run BFS from each boundary opening. If a mundane grid has `C` cells and `B` boundary openings, this is approximately `O(B * C)` for a grid, since its number of adjacency edges is linear in its number of cells.

The connectivity prepass performs:

1. local Union-Find construction from each room type's stored reachable opening pairs;
2. a scan of child occurrences and their local components to assign global ID ranges;
3. unions across matching interfaces;
4. a scan of parent-boundary openings to identify global components with at least two boundary openings.

With path compression and union by size, [Union-Find](https://en.wikipedia.org/wiki/Disjoint-set_data_structure) operations have amortised near-constant cost, commonly expressed using the inverse Ackermann function `α(n)`. The prepass is therefore close to linear in the number of local components and interface connections it examines.

The weighted graph is then allocated only for active openings belonging to useful components. Its connected components are found in `O(v + e)`. A binary-heap Dijkstra run costs approximately:

\[
O((v + e)\log v)
\]

The number of Dijkstra runs depends on the number of retained parent-boundary openings. This is why pruning entire irrelevant child components before graph allocation matters: it can reduce both graph memory and the amount of shortest-path work.

The method does not make composition cost independent of the number of openings. The summaries and intermediate graphs can still grow. Its advantage is that it avoids a dependence on the enormous number of cells in the fully expanded maze.

## 17. Summary

The algorithm replaces an enormous recursively expanded grid with a hierarchy of boundary summaries.

1. BFS calculates shortest distances between openings in each mundane room.
2. Each composition pass uses the previous pass's `RoomPaths` summaries as `child_paths`.
3. A local Union-Find calculation finds connected components of openings for each room type.
4. A second, occurrence-specific Union-Find merges those components across matching interfaces in the current parent's recursive template.
5. Components that cannot connect at least two parent-boundary openings are discarded before graph allocation.
6. A weighted graph represents the retained child-internal paths and the one-step moves between adjacent children.
7. Dijkstra calculates shortest distances between the new parent's boundary openings.
8. The new `RoomPaths` summaries become the input to the next composition pass.

The central idea is that **the interior of a room can be discarded once its boundary openings and shortest distances between reachable boundary pairs have been summarised**. Reusing those summaries makes it possible to reason about very large recursive rooms without constructing their full grids.
