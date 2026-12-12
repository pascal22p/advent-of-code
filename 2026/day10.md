# Solving the Multiple-Robot Broadcast Puzzle with A\*

This document explains the Rust implementation in detail, including the
graph-search problem it models, the algorithms it uses, why
[A\*](https://en.wikipedia.org/wiki/A*_search_algorithm) is
appropriate, and how the main data structures fit together.

## 1. The problem being solved

The map is a grid:

- `#` is a wall.
- `.` (and other non-`#` cells) are traversable.
- `@` marks a robot's starting position.
- `S` marks a shelter.

There are several robots, each in its own section of the map. One
instruction is broadcast to every robot at the same time:

- `R`: attempt to move right.
- `L`: attempt to move left.
- `D`: attempt to move down.
- `U`: attempt to move up.

A robot moves one cell if the destination is not a wall. If the
destination is a wall, that robot stays where it is. The instruction is
still consumed.

The objective is to find the **shortest common instruction string** that
puts every robot in its corresponding shelter at the same time.

This is not the same as finding a [shortest path](https://en.wikipedia.org/wiki/Shortest_path_problem)
for each robot independently. The robots cannot choose their instructions
separately: at each step, they all receive the same direction.

## 2. Model the puzzle as a graph-search problem

A [graph](https://en.wikipedia.org/wiki/Graph_%28discrete_mathematics%29)
consists of:

- [vertices](https://en.wikipedia.org/wiki/Vertex_%28graph_theory%29)
  (or *states*), and
- edges (possible transitions between states).

For this puzzle, a state must contain the position of every robot:

```rust
type Position = (usize, usize);
type State = Vec<Position>;
```

For example:

```rust
let state: State = vec![
    (1, 1),  // robot 1
    (1, 9),  // robot 2
    (1, 17), // robot 3
];
```

The order is significant. The first position always belongs to robot 1,
the second to robot 2, and so on. Do not sort this vector: doing so
would lose the correspondence between robots and their shelters.

There is one graph vertex for every possible combination of robot
positions. An edge exists from one state to another when one broadcast
instruction is applied.

There are at most four outgoing transitions from a state: `R`, `L`, `D`,
and `U`.

The goal state is the ordered vector of shelter positions:

```rust
currents == ends
```

This representation is sometimes called a
[**product state space**](https://en.wikipedia.org/wiki/State_space_%28computer_science%29):
it combines the state of each individual robot into one joint state.

### Why the state space can become large

If robot $i$ has $p_i$ possible positions in its section, the theoretical
number of combined states is the product:

$$
p_1 \times p_2 \times \cdots \times p_n
$$

For example, twelve robots with seventeen possible positions each give:

$$
17^{12} = 582{,}622{,}237{,}229{,}761
$$

Not all these combinations necessarily need to be visited, but the
number illustrates why an uninformed search can become impractical.

## 3. `move_robots`: defining the graph's transitions

```rust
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
```

This function applies one broadcast instruction to every robot.

For each robot:

1. Add the direction offset to its row and column.
2. If the resulting coordinate is negative, leave the robot in place.
3. Otherwise, inspect the destination cell.
4. If it is a wall, leave the robot in place.
5. Otherwise, move the robot to the destination.

The result is a new `State`, with the same robot ordering as the input.

The direction is represented using signed integers because moving up or
left requires subtracting from a coordinate. The positions themselves
use `usize`, which cannot represent negative numbers.

**Map-boundary assumption:** this implementation checks negative
coordinates but does not check whether a positive row or column is
beyond the map dimensions. It therefore relies on the map being enclosed
by walls so that a robot cannot attempt to move outside the map. If that
assumption is not guaranteed, explicit upper-bound checks should be
added before indexing `map`.

This function defines the edges of the search graph. The search
algorithm does not need to know the grid details; it only needs to ask
for the next state after an instruction.

## 4. `bfs`: calculate individual shortest distances

```rust
fn bfs(
    map: &[Vec<char>],
    start: (usize, usize),
) -> HashMap<(usize, usize), usize> {
    let mut distances = HashMap::new();
    distances.insert(start, 0);

    let mut queue = VecDeque::new();
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        let new_dist = distances[&current] + 1;

        // Check up, left, right and down.
        // For each traversable, not-yet-visited neighbour:
        //     add it to the queue
        //     record its distance as new_dist
        // [The four neighbour checks are shown in the source code.]

    }

    distances
}
```

The actual implementation contains four explicit neighbour checks, one
for each grid direction. Each check:

- makes sure the neighbour is inside the map;
- makes sure it is not a wall;
- makes sure it has not already been visited;
- adds it to the [queue](https://en.wikipedia.org/wiki/Queue_%28abstract_data_type%29)
  and records its distance.

This is **[Breadth-First Search (BFS)](https://en.wikipedia.org/wiki/Breadth-first_search)**.

### Why BFS finds shortest paths here

BFS explores an unweighted graph in layers:

- first all vertices at distance 0;
- then all vertices at distance 1;
- then all vertices at distance 2;
- and so on.

Every move between adjacent traversable cells costs exactly one step.
Therefore, BFS discovers each reachable cell at its minimum number of
moves from the start.

The queue is a [`VecDeque`](https://en.wikipedia.org/wiki/Double-ended_queue)
because BFS needs [first-in, first-out](https://en.wikipedia.org/wiki/FIFO_%28computing_and_electronics%29)
behaviour:

```rust
queue.push_back(next);
let current = queue.pop_front();
```

A cell is inserted into `distances` when it is first discovered. That
also serves as the visited set: `distances.contains_key(&position)`
tells us whether the cell has already been visited.

For a grid with $V$ traversable cells and $E$ neighbour connections, BFS
takes:

$$
O(V + E)
$$

(see [big O notation](https://en.wikipedia.org/wiki/Big_O_notation)).

For a [four-neighbour grid](https://en.wikipedia.org/wiki/Von_Neumann_neighborhood),
$E$ is proportional to $V$, so this is effectively
[linear](https://en.wikipedia.org/wiki/Time_complexity#Linear_time) in the
number of traversable cells.

### Why run BFS from each shelter?

The code calls:

```rust
let distances: Vec<HashMap<Position, usize>> = ends
    .iter()
    .map(|&end| bfs(map, end))
    .collect();
```

This creates one distance map per robot, starting from that robot's
shelter.

Ordinary grid movement is reversible: if two cells are adjacent and
traversable, moving from the first to the second is possible, and moving
back is also possible. Consequently, the BFS distance from a shelter to
a cell is also the shortest ordinary walking distance from that cell
back to the shelter.

Each map answers a question such as:

> If robot 2 is currently at `(row, col)`, how many ordinary grid moves
> would it need to reach robot 2's shelter, if it could choose its own
> directions?

These individual distance maps are used by the A\* heuristic. They are
not themselves the solution to the broadcast problem.

**Important ordering requirement:** `distances[i]` is built from
`ends[i]`, and is later used for `state[i]`. Thus `starts[i]`,
`ends[i]`, and `distances[i]` must all refer to the same robot and
section. The `find_locations` function must preserve a consistent
ordering for starts and shelters.

## 5. `heuristic`: estimate the remaining work

```rust
fn heuristic(
    state: &State,
    distances: &[HashMap<Position, usize>],
) -> Option<usize> {
    state
        .iter()
        .zip(distances)
        .map(|(position, distances)| distances.get(position).copied())
        .collect::<Option<Vec<_>>>()?
        .into_iter()
        .max()
}
```

A\* search uses a
[heuristic function](https://en.wikipedia.org/wiki/Heuristic_%28computer_science%29),
conventionally written as $h(n)$, to estimate the cost from a state to
the goal.

For each robot, the function looks up its current position in that
robot's individual distance map.

For example, the distances might be:

| Robot | Individual distance to its shelter |
| ----- | ---------------------------------: |
| 1     |                                  5 |
| 2     |                                  8 |
| 3     |                                  3 |

The heuristic returns:

$$
h(\text{state}) = \max(5, 8, 3) = 8
$$

It uses the **maximum**, not the sum.

### Why take the maximum?

All robots move simultaneously, using one shared instruction per step.

If robot 1 needs at least 5 moves and robot 2 needs at least 8 moves,
the group needs at least 8 instructions. It does not need 13
instructions, because the robots can make progress at the same time.

The maximum individual shortest-path distance is therefore a
[lower bound](https://en.wikipedia.org/wiki/Upper_and_lower_bounds)
on the number of remaining broadcast instructions.

It may underestimate the true remaining cost. For example, the robots
may need conflicting directions at some points, so the shared
instruction sequence may take longer than the longest individual route.
Underestimating is acceptable for A\*; overestimating could cause it to
miss the shortest solution.

### Why does the function return `Option<usize>`?

This expression:

```rust
distances.get(position).copied()
```

returns `Some(distance)` if the position exists in the robot's distance
map, or `None` if it does not. (This is Rust's version of an
[option type](https://en.wikipedia.org/wiki/Option_type).)

The collection:

```rust
.collect::<Option<Vec<_>>>()?
```

collects all the lookups into a vector. When collecting an iterator of
`Option` values into `Option<Vec<_>>`:

- if every lookup is `Some`, the result is
  `Some(vector_of_distances)`;
- if any lookup is `None`, the result is `None`.

The `?` operator then returns `None` from `heuristic` immediately in
that case.

A missing position means that the robot's current cell is not reachable
from its assigned shelter in the ordinary grid. Such a state cannot lead
to the goal, so A\* can discard it.

Finally:

```rust
.into_iter().max()
```

returns the largest individual distance. `max()` itself returns an
`Option` because an empty iterator has no maximum.

### Why this heuristic is admissible

A heuristic is
**[admissible](https://en.wikipedia.org/wiki/Admissible_heuristic)** if it
never overestimates the actual minimum cost to reach the goal.

For every robot, the individual BFS distance is a lower bound on the
number of broadcast instructions required: one instruction can move that
robot by at most one grid cell, or leave it in place.

The largest of those lower bounds is also a lower bound on the number of
instructions needed by the whole group.

Therefore:

$$
h(\text{state}) = \max_i \, d_i(\text{position}_i)
$$

is admissible.

It is also **[consistent](https://en.wikipedia.org/wiki/Consistent_heuristic)**
for these transitions. In one broadcast step, each robot either stays in
place or moves to an adjacent traversable cell. Its individual distance
to its shelter can therefore change by at most one. Taking the maximum
across robots preserves the consistency inequality:

$$
h(s) \leq 1 + h(s')
$$

for a transition from state $s$ to state $s'$.

Consistency is useful because it means the estimated remaining cost
behaves well as the search moves from one state to another.

## 6. A\*: combine the cost so far with the estimated cost remaining

A\* is a [best-first](https://en.wikipedia.org/wiki/Best-first_search)
graph-search algorithm. It prioritises states using:

$$
f(n) = g(n) + h(n)
$$

where:

- $g(n)$ is the actual cost from the start to the current state;
- $h(n)$ is the estimated cost from the current state to a goal;
- $f(n)$ is the estimated total cost of a solution path through that
  state.

In this puzzle, every instruction costs one, so `g_score` is the number
of instructions already executed.

A\* chooses the state with the smallest `f_score` to explore next. With
an admissible heuristic, and the usual graph-search bookkeeping that
allows a better path to update a state, A\* returns an optimal
(shortest) path when it removes a goal state from the priority queue.

### 6.1 The priority queue: `BinaryHeap` and `Reverse`

```rust
let mut queue: BinaryHeap<Reverse<(usize, usize, State)>> =
    BinaryHeap::new();
```

A Rust `BinaryHeap` is a [max-heap](https://en.wikipedia.org/wiki/Binary_heap)
implementing a [priority queue](https://en.wikipedia.org/wiki/Priority_queue):
by default, `pop()` returns the greatest element according to the
element's ordering.

A\* needs the smallest `f_score` first. `Reverse` reverses the ordering,
making the heap behave as a min-heap.

Each entry is:

```text
(f_score, g_score, state)
```

Rust compares [tuples](https://en.wikipedia.org/wiki/Tuple)
[lexicographically](https://en.wikipedia.org/wiki/Lexicographic_order):

1. compare `f_score`;
2. if equal, compare `g_score`;
3. if both are equal, compare `state`.

Because of `Reverse`, the smallest tuple is popped first. The second and
third fields provide deterministic tie-breaking; A\*'s main priority is
the first field, `f_score`.

### 6.2 `g_score`: best actual cost found so far

```rust
let mut g_score: HashMap<State, usize> = HashMap::new();
```

For each state, `g_score` stores the smallest number of instructions
found so far to reach it. (`HashMap` is a
[hash table](https://en.wikipedia.org/wiki/Hash_table).)

The initial state costs zero:

```rust
g_score.insert(starts.clone(), 0);
```

When a state is reached through another instruction, the tentative cost
is:

```rust
let tentative_g = distance + 1;
```

The algorithm checks whether this is a better route:

```rust
let is_better = g_score
    .get(&next)
    .is_none_or(|&previous_g| tentative_g < previous_g);
```

This is true if:

- `next` has not been reached before; or
- the new route is cheaper than the previously recorded route.

If the state has already been reached at an equal or lower cost, the new
route is not useful and is ignored.

This prevents the search from repeatedly exploring the same state
through paths that are no better than one already found.

### 6.3 `came_from`: remember how to reconstruct the answer

```rust
let mut came_from: HashMap<State, (State, char)> = HashMap::new();
```

A\* needs to find the goal state, but the puzzle asks for the
instruction sequence, not just the cost.

For every improved route to a state, `came_from` records:

- the previous state;
- the instruction used to get from that previous state to this state.

For example:

```text
state C <- (state B, 'R')
state B <- (state A, 'D')
state A <- (start,   'L')
```

When the goal is reached, the code follows these links backwards,
collecting the instructions. It then reverses them to obtain the forward
sequence.

This is a standard **predecessor-map/path reconstruction** technique
used in graph-search algorithms (compare the path-recovery step in
[Dijkstra's algorithm](https://en.wikipedia.org/wiki/Dijkstra%27s_algorithm)).

## 7. The A\* initialisation

```rust
let start_h = match heuristic(&starts, &distances) {
    Some(value) => value,
    None => return None,
};

g_score.insert(starts.clone(), 0);
queue.push(Reverse((start_h, 0, starts)));
```

The initial state has:

$$
g(\text{start}) = 0
$$

Therefore:

$$
f(\text{start}) = 0 + h(\text{start}) = h(\text{start})
$$

The start state is inserted into the priority queue with that priority.

The `match` handles the possibility that the heuristic cannot find a
distance for one of the starting positions. In that case, the function
returns `None`.

The shorter equivalent is:

```rust
let start_h = heuristic(&starts, &distances)?;
```

Here `?` returns from `astar_all` if the heuristic returns `None`.

## 8. The main A\* loop

```rust
while let Some(Reverse((_, distance, currents))) = queue.pop() {
    // ...
}
```

Each iteration removes the currently highest-priority heap entry.
Because the entries are wrapped in `Reverse`, this is the entry with the
lowest tuple, and therefore the lowest `f_score`.

The first tuple field is written as `_` because the loop does not need
to use the popped `f_score` again. It uses the actual cost (`distance`)
and state (`currents`).

### 8.1 Ignore outdated heap entries

```rust
if g_score.get(&currents) != Some(&distance) {
    continue;
}
```

A `BinaryHeap` does not update or remove an old entry when `g_score` is
improved.

For example, the same state might have been inserted twice:

| Heap entry   | `g_score` when inserted |
| ------------ | ----------------------: |
| Older route  |                      10 |
| Better route |                       7 |

The `g_score` map now contains 7. The heap still contains the old entry
with cost 10.

When that old entry is eventually popped, this check compares its cost
with the current best known cost. Since `Some(&10)` is not equal to
`Some(&7)`, the entry is skipped.

Only an entry whose `distance` exactly matches the currently recorded
best cost is processed.

This is often called
**[lazy deletion](https://en.wikipedia.org/wiki/Lazy_deletion)**: obsolete
entries are left in the priority queue and discarded when popped, instead
of trying to find and remove them from the heap.

### 8.2 Check whether the goal has been reached

```rust
if currents
    .iter()
    .zip(&ends)
    .all(|(a, b)| a == b)
{
    // Reconstruct the instruction sequence.
}
```

This checks every robot against its corresponding shelter.

The use of `zip` preserves the robot-to-shelter correspondence:

- robot 1 must be at shelter 1;
- robot 2 must be at shelter 2;
- and so on.

The condition is not merely that every robot happens to be on some
shelter.

When the goal is popped from the priority queue, the code reconstructs
the path:

```rust
let mut instructions = Vec::new();
let mut current = currents;

while let Some((previous, instruction)) = came_from.remove(&current) {
    instructions.push(instruction);
    current = previous;
}

instructions.reverse();

return Some(instructions.into_iter().collect());
```

The predecessor links are followed from goal to start, so the collected
instructions are in reverse order. `reverse()` fixes that. Finally, the
characters are collected into a `String`.

### 8.3 Expand the current state

```rust
for (direction, instruction) in directions {
    let next = move_robots(map, &currents, direction);
    let tentative_g = distance + 1;
    // ...
}
```

The algorithm tries all four possible broadcast instructions.

Each one produces a neighbouring state in the combined state graph. Each
transition costs one instruction, so its tentative actual cost is the
current distance plus one.

### 8.4 Keep only an improved route

```rust
let is_better = g_score
    .get(&next)
    .is_none_or(|&previous_g| tentative_g < previous_g);

if !is_better {
    continue;
}
```

If this route is not better than the best route already recorded for
`next`, there is no reason to add it to the queue.

Otherwise, the algorithm calculates the heuristic:

```rust
let Some(h) = heuristic(&next, &distances) else {
    continue;
};
```

If a robot's position is absent from its distance map, the state cannot
reach the goal and is discarded.

The improved route is then recorded:

```rust
g_score.insert(next.clone(), tentative_g);
came_from.insert(next.clone(), (currents.clone(), instruction));
```

And its priority is calculated:

```rust
let f_score = tentative_g + h;
queue.push(Reverse((f_score, tentative_g, next)));
```

This is the central A\* calculation:

$$
f(\text{next}) = g(\text{next}) + h(\text{next})
$$

The queue will later choose the state with the lowest estimated total
cost.

## 9. Why not use ordinary BFS for the combined problem?

BFS would also find a shortest instruction sequence because every
instruction has the same cost.

The difference is how it chooses the next state:

- BFS explores states in order of the number of instructions already
  used.
- A\* explores states in order of actual cost so far plus estimated
  remaining cost.

BFS is [uninformed](https://en.wikipedia.org/wiki/Search_algorithm#Uninformed_search):
it does not know whether a state is geographically close to the goal.

A\* uses the individual BFS distance maps to prioritise states that
appear more promising.

A\* does not change the set of possible states or transitions. It
changes the order in which the search explores them.

A\* is not guaranteed to visit fewer states on every input. Its
performance depends on how informative the heuristic is. In this puzzle,
the maximum individual distance is a useful lower bound, but it cannot
capture every conflict caused by the shared instructions.

## 10. `validate_instructions`: independently simulate the result

```rust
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
```

This function replays the proposed instruction string from the original
starting positions.

It returns `true` only if:

1. every instruction is recognised;
2. every instruction is applied to all robots;
3. the final ordered vector of positions exactly equals the ordered
   vector of shelters.

This is a useful correctness check for the reconstructed path. It
verifies that the instructions reach the required goal, but it does
**not** independently prove that the path is shortest.

## 11. `part2`: run each input block and combine the answers

```rust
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
                    assert!(validate_instructions(
                        &map,
                        &starts,
                        &ends,
                        &instructions
                    ));
                    instructions.len()
                }
            }
        })
        .product()
}
```

The input is split into separate map blocks. For each block:

1. `read_matrix` converts the text into a grid.
2. `find_locations` finds all robot starts (`@`).
3. `find_locations` finds all shelters (`S`).
4. `astar_all` searches for a shortest common instruction sequence.
5. `validate_instructions` checks the returned sequence.
6. The length of the sequence is returned.

Finally, `.product()` multiplies the lengths for all blocks.

This last step follows the puzzle's required aggregation rule; it is
separate from the graph-search algorithm itself.

## 12. Complexity and practical considerations

Let:

- $V_i$ be the number of traversable cells in robot $i$'s section;
- $E_i$ be the number of adjacent-cell connections in that section;
- $N$ be the number of combined states actually explored by A\*;
- $R$ be the number of robots.

### Precomputation

One BFS is run per shelter. Its cost is:

$$
O(V_i + E_i)
$$

Across all robots, the total is:

$$
O\left(\sum_i (V_i + E_i)\right)
$$

The distance maps require storage proportional to the total number of
reachable cells across the sections.

### A\* search

Each expanded combined state tries four instructions. Creating a next
state examines all robots, so one transition costs approximately $O(R)$,
excluding [hash-table](https://en.wikipedia.org/wiki/Hash_table) costs.

The search may explore up to a very large fraction of the product state
space. The exact number depends on the map and on how effectively the
heuristic guides the search.

The `g_score`, `came_from`, and priority queue all store combined
states, so memory use can also become substantial.

### A useful optimisation distinction

The individual BFS runs are relatively cheap. The difficult part is the
combined search over joint robot positions.

Improving the heuristic can reduce the number of combined states
explored. Reducing the cost of `move_robots` or cloning states can
reduce the cost per explored state. These are different kinds of
optimisation.

## 13. The overall algorithm in one view

```text
Read a map
    |
Find the ordered robot starts and shelters
    |
Run BFS from each shelter
    |
Build the initial combined state
    |
Insert it into the A* priority queue
    |
    v
Pop the state with the lowest f = g + h
    |
Is it the goal?
    | yes
    +----> Reconstruct and return the instruction string
    |
    no
    |
Try R, L, D and U
    |
For each resulting joint state:
    - discard it if a robot cannot reach its shelter
    - discard it if it is not a better route
    - otherwise record its predecessor and cost
    - insert it with priority g + h
    |
Repeat until a goal is found or the queue is empty
```

In short: **BFS precomputes exact individual grid distances; A\* uses
the maximum of those distances as an admissible estimate to search the
much larger combined state space; and `came_from` reconstructs the
shortest shared instruction sequence.**