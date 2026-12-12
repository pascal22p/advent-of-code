# Solving the Pipe-Repair Puzzle with Constraint Propagation and Backtracking

## 1. The problem

The grid contains fixed pipe characters (`-`, `|`, `L`, `J`, `7`, `F`), walls (`#`) and empty cells (`.`). Each empty cell must be replaced by one of the six pipe shapes, and every pipe has exactly two openings.

The rules are:

- Adjacent cells must agree about their shared edge: if one pipe opens towards its neighbour, the neighbour must open back.
- No pipe may open into a wall or off the edge of the grid.
- The result must be exactly one closed loop passing through every non-wall cell.

This is naturally a [constraint satisfaction problem](https://en.wikipedia.org/wiki/Constraint_satisfaction_problem) (CSP). The solver combines three techniques:

1. **Constraint propagation** removes pipe shapes that cannot work locally.
2. **[Backtracking](https://en.wikipedia.org/wiki/Backtracking) search** explores whatever possibilities remain.
3. **[Graph traversal](https://en.wikipedia.org/wiki/Graph_traversal)** checks the global single-loop requirement.

Two search improvements are layered on top: the minimum-remaining-values (MRV) heuristic for choosing which cell to resolve next, and early rejection of closed loops that can never become the final solution.

### Two ideas used throughout

**Domains only shrink.** Propagation removes possibilities and never adds them back, and an assigned pipe never changes. This one fact justifies why propagation terminates (section 7), why a closed loop can be rejected early (section 9), and why each backtracking branch can work on its own copy of the state (section 10).

**Local versus global constraints.** Neighbouring-cell compatibility can be checked between two cells. The single-loop requirement involves the whole grid and cannot be enforced locally.

## 2. Modelling the puzzle as a CSP

A CSP has variables, a domain of possible values for each variable, and constraints restricting which combinations are allowed.

Here every non-wall cell is a variable whose value is its pipe shape. A fixed pipe has a one-value domain. An empty cell starts with all six shapes. For example, in

```text
F-7
L..
```

the two `.` cells each start with the domain `{-, |, L, J, 7, F}`.

The local constraints say that each cell must agree with each neighbour about their shared edge. The global constraint says that all pipe cells form a single loop.

## 3. Representing domains with bitmasks

A domain is stored as a `u8` used as a set, with one [bit](https://en.wikipedia.org/wiki/Bitwise_operation) per pipe shape:

```rust
const HORIZONTAL: u8 = 1 << 0; // -
const VERTICAL: u8   = 1 << 1; // |
// ... L, J, SEVEN, F occupy bits 2 to 5
const WALL: u8       = 1 << 6;
```

| Shape | Bit | Value |
| --- | --: | --: |
| `-` | 0 | 1 |
| `\|` | 1 | 2 |
| `L` | 2 | 4 |
| `J` | 3 | 8 |
| `7` | 4 | 16 |
| `F` | 5 | 32 |
| Wall | 6 | 64 |

The domain `HORIZONTAL | VERTICAL | F` means the cell may still be `-`, `|` or `F`. The operations used are:

- `a | b` builds a set, and `a & b` finds what two sets share.
- `a & !b` removes the members of `b` from `a`.
- `domain & pipe != 0` tests whether a shape is still possible.
- `domain.count_ones()` counts the remaining possibilities.

With only six shapes, all of this is very cheap.

**Why walls have their own bit.** A wall is `WALL`, not zero. Zero is reserved for an empty domain, which means a contradiction. A wall is a perfectly valid neighbour that merely forbids connections towards it, and `revise` needs to tell the two apart.

## 4. Translating the input

`initial_domains` converts the character grid into a grid of domains: `#` becomes `WALL`, `.` becomes all six shapes, and a fixed pipe becomes its single-bit domain. An unrecognised character produces an error carrying its row, column and value. The function does no solving; it only translates the input into the solver's representation.

## 5. Pipe connections and the compatibility constraint

The four directions are also bits (`UP`, `RIGHT`, `DOWN`, `LEFT`), kept separate from the shape bits. Two small helpers describe the geometry:

- `connections(pipe)` returns the two openings of a single shape. For example `L` opens `UP | RIGHT`, and `7` opens `DOWN | LEFT`.
- `opposite(direction)` returns the direction facing back across an edge. If cell A is immediately left of cell B, A's `RIGHT` edge is B's `LEFT` edge.

Two neighbouring pipes are compatible when they either both connect across the shared edge or both do not:

```rust
fn compatible(a: u8, b: u8, direction: u8) -> bool {
    let a_connects = connections(a) & direction != 0;
    let b_connects = connections(b) & opposite(direction) != 0;
    a_connects == b_connects
}
```

The equality is the whole rule. If both connect, the edge is valid. If neither connects, the edge is also valid. If only one connects, the pipes disagree and the edge is invalid. This is a binary constraint, relating one cell to one neighbour. Walls are handled separately in `revise`: a pipe next to a wall simply must not open towards it.

## 6. `revise`: remove values without neighbour support

The central operation reduces the domain of cell A using the current domain of its neighbour B:

```text
for each pipe still possible in A:
    if no pipe possible in B is compatible with it:
        remove it from A
```

It returns `true` if A's domain changed. This is the idea of [arc consistency](https://en.wikipedia.org/wiki/AC-3_algorithm): a value survives only if the neighbouring variable has at least one supporting value. Unsupported values can never appear in a valid complete assignment, so removing them is always safe.

For a wall neighbour, a shape is supported only if it does not open towards the wall. A cell immediately left of a wall therefore loses `-`, `L` and `F` (all of which open right) and keeps `|`, `J` and `7`.

## 7. `propagate`: repeat revisions until stable

One reduction can enable others, so `propagate` sweeps the grid repeatedly:

```text
repeat:
    changed = false
    for every non-wall cell:
        revise it against its up, right, down and left neighbours
        if its domain is empty: report contradiction
    if nothing changed: stop
```

Missing neighbours at the grid boundary are treated as walls, so no pipe can open outside the grid.

This is a simple fixed-point variant of arc consistency. The classic [AC-3 algorithm](https://en.wikipedia.org/wiki/AC-3_algorithm) does the same job with a work queue of arcs rather than repeated full sweeps (see section 14).

**Termination.** Domains only shrink, and there are finitely many cells with six possibilities each, so after finitely many removals a full sweep changes nothing.

**Why `|=`.** The code uses `changed |= revise(...)` rather than `changed = changed || revise(...)`. With `||`, once `changed` is `true`, Rust's short-circuiting would skip the remaining `revise` calls in that sweep.

**What a fixed point guarantees.** Every remaining possibility has support in each neighbouring domain. It does not mean the puzzle is solved: a cell can keep several shapes that are each locally compatible, while only one combination yields a valid loop.

### A worked example

Take a 2×2 grid in which every cell is unknown:

```text
?? 
??
```

The top-left cell sits on the top and left boundaries, which act as walls, so it cannot open up or left. The only shape opening just down and right is `F`. By the same argument the top-right must be `7`, the bottom-left `L` and the bottom-right `J`. Propagation alone solves it:

```text
F7
LJ
```

In general, propagation resolves cells forced by boundaries, walls and fixed pipes, and leaves the genuinely ambiguous ones for search.

## 8. `select_unresolved_cell`: choosing the next cell with MRV

At a stable state the solver must pick an unresolved cell to branch on. It uses the **minimum remaining values** (MRV) heuristic, also called the most-constrained-variable heuristic: pick the unresolved cell with the smallest domain greater than one.

If the unresolved cells have 5, 2, 4 and 3 possibilities, MRV picks the one with 2. A cell with few options is close to determined, so trying them quickly exposes a contradiction, and if none works the whole branch is rejected without exploring other cells. AIMA chapter 6 discusses MRV in detail.

## 9. `has_premature_closed_loop`: detect impossible branches early

Local propagation cannot see the global single-loop requirement. A partial assignment can already contain a complete closed loop while other cells are still unresolved. For example:

```text
F7#F7
LJ#LJ
```

Each 2×2 block is a closed loop, and the wall between them means they can never join. Any completion of this grid has two loops, so there is no point searching further.

The check is a [depth-first](https://en.wikipedia.org/wiki/Depth-first_search) traversal over the assigned pipes. Starting from each unvisited assigned pipe, it follows connections and counts the component's size. A component is *closed* only if every connection leads to an assigned neighbour that connects back. A connection reaching an unresolved cell leaves the component open, because that cell might still join it. If a component is closed and smaller than the total number of non-wall cells, the branch is impossible.

**Why this is safe.** Every pipe has exactly two openings. Once both openings of every pipe in a component lead to pipes in that same component, nothing in it can attach to anything outside. Future decisions only resolve unresolved cells and never change an assigned pipe (the invariant from section 1), so the component can never become part of a larger loop.

This is an early check of a global constraint. Without it, a doomed branch would only be discovered at a complete assignment.

## 10. `solve`: propagation plus backtracking

```text
solve(domains):
    propagate; fail on contradiction
    fail if a premature closed loop exists
    if no unresolved cell remains: return is_single_loop(domains)
    pick a cell with MRV
    for each pipe still possible in that cell:
        copy the domains and assign the pipe
        if solve(copy) succeeds: keep the copy, return success
    return failure
```

The step that makes this backtracking is the branching loop:

```rust
for pipe in [HORIZONTAL, VERTICAL, L, J, SEVEN, F] {
    if domains[row][col] & pipe == 0 { continue; }

    let mut candidate = domains.clone();
    candidate[row][col] = pipe;

    if solve(&mut candidate, stats, depth + 1) {
        *domains = candidate;
        return true;
    }
}
false
```

The points worth noticing:

- **Propagate before every decision.** An assignment shrinks its neighbours' domains, and those reductions can ripple through the grid. Exhausting the deductions before the next guess avoids exploring alternatives that are already ruled out.
- **Only possible values are tried.** Shapes removed by propagation are skipped.
- **Each branch works on a clone.** If the candidate fails, the original domains are untouched, which is exactly what backtracking needs.
- **Only a successful candidate is copied back.** If every shape fails, `solve` returns `false` and the caller tries its next alternative.

When no unresolved cell remains, every non-wall cell has exactly one shape, and the assignment is accepted only if `is_single_loop` confirms it.

## 11. `is_single_loop`: verifying the final solution

The early closed-loop check is an optimisation, not a replacement for final validation. `is_single_loop` expects every non-wall cell to hold exactly one shape. From the first pipe cell it runs a depth-first traversal, rejecting the assignment if any connection points off the grid, into a wall, or at a neighbour that does not connect back. Afterwards it compares the number of visited cells with the number of non-wall cells.

**Why connectivity implies one loop.** Reciprocal connections plus exactly two openings per pipe mean every cell has degree two in the connection graph. A finite connected graph in which every vertex has degree two is a single [cycle](<https://en.wikipedia.org/wiki/Cycle_(graph_theory)>). Without the connectivity test, the assignment could consist of several separate cycles, one per [connected component](<https://en.wikipedia.org/wiki/Connected_component_(graph_theory)>).

## 12. Putting it together

| Function | Responsibility |
| --- | --- |
| `initial_domains` | Convert input characters into domains of possible shapes |
| `connections`, `opposite` | Describe a pipe's openings and the facing direction |
| `compatible` | Check whether two neighbouring pipes agree |
| `revise` | Remove shapes that have no compatible neighbour |
| `propagate` | Repeat revisions until nothing more can be removed |
| `select_unresolved_cell` | Choose the next cell using MRV |
| `has_premature_closed_loop` | Reject branches that already contain a separate closed loop |
| `solve` | Combine propagation, heuristics and backtracking |
| `is_single_loop` | Verify that every pipe belongs to one connected cycle |
| `solution_matrix` | Convert fully determined domains back into characters |
| `part2` | Run the solver, write the result and return the matrix |

Each technique covers a different gap. Propagation prunes impossible values before every decision. MRV picks the branch most likely to fail fast. Backtracking explores alternatives systematically, with cloning isolating each branch. The premature-loop check enforces an important global consequence before the assignment is complete, and the final connectivity check confirms one cycle rather than several.

The central idea is to avoid guessing unnecessarily: deduce everything that can be deduced, then guess in the most constrained place, and reject contradictions and doomed loops as soon as they appear.

## 13. Limits of the approach

The solver is **complete**: if a solution exists, the search will find it, and if none exists it will exhaust the search space and report failure. It is not guaranteed to be fast. Like any backtracking search over a CSP, the worst case is exponential in the number of cells, and propagation and MRV only improve typical behaviour. The progress output shows how this plays out in practice: a large input can accumulate hundreds of millions of propagation steps across only a few thousand solver calls, because each call sweeps the whole grid.

## Appendix: instrumentation and output

**`SolverStats`.** The solver counts recursive calls, decisions, propagation failures, loop failures, maximum depth and propagation steps, and records the start time. `propagate` prints a progress line every million steps, giving the step count, the current sweep and position, the number of solver calls and the elapsed time. The propagation step count is cumulative across recursive calls. This instrumentation does not affect the constraint rules.

**`solution_matrix`.** Fully determined domains map back to characters (`HORIZONTAL` to `-`, `VERTICAL` to `|`, `SEVEN` to `7`, `WALL` to `#`, and so on). If any cell is unresolved or empty, it returns `None`, since picking an arbitrary value would not give a proven solution.

**`part2`.** It reads the grid, builds the domains, runs `solve`, converts the result with `solution_matrix`, writes it to `day09-result.txt` via `write_matrix`, and returns the matrix. The write error is deliberately ignored with `let _ =`, so a failed file write does not lose the returned result.

**`print_time`.** A helper that computes the puzzle's final numeric answer from the solved grid by weighting each pipe type by its position. It is separate from the solver and not covered here.
