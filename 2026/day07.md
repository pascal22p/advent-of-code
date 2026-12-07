# Advent of Code 2026 — Day 7: Lava Flows

## Algorithm

The puzzle describes a set of 2D locations, each identified by a unique name. Their coordinates are defined through three types of instructions:

- **Absolute coordinates:** `A is at 10606,13707`
- **Relative coordinates:** `B is +17,-161 from A`
- **Midpoint coordinates:** `D is between E and B`

The objective is to determine the coordinates of `SHOVEL` (Part 1) and `X` (Part 2).

Rather than resolving locations one at a time, the solution translates all instructions into a **system of linear equations** and solves the entire system using linear algebra.

### 1. Translate instructions into equations

Each location has two unknowns: its X and Y coordinates.

Every instruction can be represented by one linear equation per axis.

#### Absolute coordinates

For `A is at 10606,13707`:

$$
A_x = 10606
$$

$$
A_y = 13707
$$

#### Relative coordinates

For `B is +17,-161 from A`:

$$
B_x = A_x + 17
$$

$$
B_y = A_y - 161
$$

Rearranging:

$$
B_x - A_x = 17
$$

$$
B_y - A_y = -161
$$

#### Midpoint coordinates

For `D is between E and B`, D is exactly halfway between E and B:

$$
D_x = \frac{E_x + B_x}{2}
$$

$$
D_y = \frac{E_y + B_y}{2}
$$

Rearranging:

$$
D_x - 0.5E_x - 0.5B_x = 0
$$

$$
D_y - 0.5E_y - 0.5B_y = 0
$$

All three instruction types therefore produce linear equations.

### 2. Build the equation system

The equations are collected into two independent systems:

- One system for all X coordinates.
- One system for all Y coordinates.

Both systems share exactly the same variables, representing every location appearing in the instructions.

For example, the sample input produces the following X-coordinate equations:

| Instruction | Equation |
|---|---|
| `A is at 10606,13707` | $A_x = 10606$ |
| `B is +17,-161 from A` | $B_x - A_x = 17$ |
| `C is -91,+60 from D` | $C_x - D_x = -91$ |
| `E is at 10379,13888` | $E_x = 10379$ |
| `G is +0,-0 from H` | $G_x - H_x = 0$ |
| `SHOVEL is between F and C` | $\text{SHOVEL}_x - 0.5F_x - 0.5C_x = 0$ |
| `F is at 9960,13817` | $F_x = 9960$ |
| `D is between E and B` | $D_x - 0.5E_x - 0.5B_x = 0$ |

The Y-coordinate system is constructed in exactly the same way, using the Y components of the instructions.

### 3. Convert equations into matrices

A system of linear equations can be represented as:

$$
A\mathbf{x} = \mathbf{b}
$$

Where:

- $A$ is the coefficient matrix.
- $\mathbf{x}$ contains the unknown coordinates.
- $\mathbf{b}$ contains the constants.

For the X-coordinate example, the variables are ordered as:

$$
\mathbf{x} =
\begin{bmatrix}
A_x & B_x & C_x & D_x & E_x & G_x & H_x & \text{SHOVEL}_x & F_x
\end{bmatrix}^{T}
$$

The resulting augmented matrix is:

$$
\left[
\begin{array}{rrrrrrrrr|r}
1 & 0 & 0 & 0 & 0 & 0 & 0 & 0 & 0 & 10606 \\
-1 & 1 & 0 & 0 & 0 & 0 & 0 & 0 & 0 & 17 \\
0 & 0 & 1 & -1 & 0 & 0 & 0 & 0 & 0 & -91 \\
0 & 0 & 0 & 0 & 1 & 0 & 0 & 0 & 0 & 10379 \\
0 & 0 & 0 & 0 & 0 & 1 & -1 & 0 & 0 & 0 \\
0 & 0 & -0.5 & 0 & 0 & 0 & 0 & 1 & -0.5 & 0 \\
0 & 0 & 0 & 0 & 0 & 0 & 0 & 0 & 1 & 9960 \\
0 & -0.5 & 0 & 1 & -0.5 & 0 & 0 & 0 & 0 & 0
\end{array}
\right]
$$

Each row represents one equation, and each column represents one variable.

The same process constructs the Y-coordinate matrix.

### 4. Solve the systems using Singular Value Decomposition

The puzzle input contains many unrelated instructions. Consequently, the systems can be rectangular, with more variables than equations, or otherwise rank-deficient.

A straightforward matrix inversion is therefore not appropriate: the coefficient matrix is not necessarily square or invertible.

Instead, the solution uses **Singular Value Decomposition (SVD)** through the `nalgebra` library.

For a matrix $A$, SVD decomposes it into:

$$
A = U \Sigma V^T
$$

The decomposition allows the system to be solved even when the matrix is rectangular or does not have full rank.

The implementation uses:

```rust
let svd = a.svd(true, true);
let solution = svd
    .solve(&b, 1e-10)
    .expect("SVD failed");
```

The tolerance `1e-10` determines which singular values are treated as numerically zero.

SVD provides a least-squares solution, and in rank-deficient systems it selects the minimum-norm solution.

This is particularly useful here because unrelated instructions can introduce additional variables without necessarily providing enough independent information to determine every coordinate.

Importantly, the locations of interest must still be uniquely determined by the supplied equations for their coordinates to be reliable.

### 5. Extract the answers

Once both systems have been solved, the resulting vectors contain the coordinates of every variable.

A `HashMap` associates each location name with its corresponding position in the solution vectors.

The final coordinates are obtained by looking up the relevant variable, rounding the floating-point results to the nearest integer, and formatting them as `x,y`.

- **Part 1:** Extract `SHOVEL`.
- **Part 2:** Extract `X`.

## Implementation

The solution is implemented in Rust using:

- [`nalgebra`](https://crates.io/crates/nalgebra) for matrix operations and SVD.
- [`regex`](https://crates.io/crates/regex) for parsing the three instruction formats.
- Standard Rust collections for mapping variable names to matrix positions.

The main processing stages are:

1. Parse instructions into linear equations.
2. Assign a matrix column to each unique variable.
3. Build separate coefficient matrices for X and Y.
4. Solve both systems using SVD.
5. Extract and round the requested coordinates.