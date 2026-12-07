# Advent of Code 2026 --- Day 6: Obscured Airfield

The input describes an **undirected graph**: each light is a vertex, and
each wire is an edge connecting two orthogonally adjacent lights.

The key observation is that shortest-path distances in this grid are
**Manhattan distances**. By measuring distances from the four corners,
we can recover the grid's geometry even though its orientation is
unknown.

## Part 1 --- Find the centre light

1.  Build the undirected graph from the wire connections.
2.  Find the four corners. In a square grid, each corner has exactly two
    neighbours.
3.  Run breadth-first search (BFS) from each corner to calculate the
    distance to every light.
4.  Find the light whose distance from all four corners is the same.

That light is the centre of the grid.

## Part 2 --- Find the coordinates of light 2026

### Recover temporary grid coordinates

Choose an arbitrary corner as the origin $(0,0)$. The opposite corner is
$(n,n)$, and the two adjacent corners are $(0,n)$ and $(n,0)$.

For a light at $(x,y)$, its Manhattan distances from these three corners
are:

$$
d_1 = x + y, \qquad d_2 = x + n - y, \qquad d_3 = n - x + y
$$

Solving these equations gives:

$$
n = \frac{d_2 + d_3}{2}
$$

$$
x = \frac{d_1 + d_2 - n}{2}, \qquad y = \frac{d_1 - d_2 + n}{2}
$$

Use these formulas to recover the temporary coordinates of lights **1,
2, 3 and 2026**. Write $\mathbf{a}_k$ for the temporary coordinates of
light $k$ in system A.

### Determine the orientation and position

The puzzle provides the required coordinates $\mathbf{b}_k$ of three
known lights in system B:

| Light | Required coordinates |
|-------|----------------------|
| 1     | (47, 30)             |
| 2     | (29, 59)             |
| 3     | (56, 35)             |

The three corresponding points define the transformation from the
temporary coordinate system A to the required system B:

$$
\mathbf{b} = R\mathbf{a} + \mathbf{t}
$$

Subtract point 1 from points 2 and 3 to eliminate the translation.
Arrange the resulting two vectors as columns of matrices $P$ (system A)
and $Q$ (system B):

$$
P = \begin{bmatrix} \mathbf{a}_2 - \mathbf{a}_1 & \mathbf{a}_3 - \mathbf{a}_1 \end{bmatrix}, \qquad
Q = \begin{bmatrix} \mathbf{b}_2 - \mathbf{b}_1 & \mathbf{b}_3 - \mathbf{b}_1 \end{bmatrix}
$$

Then:

$$
Q = RP
$$

Therefore, the rotation/reflection matrix is:

$$
R = QP^{-1}
$$

The translation vector is then recovered using the first point:

$$
\mathbf{t} = \mathbf{b}_1 - R\mathbf{a}_1
$$

Apply the transformation to the temporary coordinates of light 2026:

$$
\mathbf{b}_{2026} = R\mathbf{a}_{2026} + \mathbf{t}
$$

The result gives its coordinates in the required orientation.

## Key techniques

-   **Graph representation:** adjacency lists for undirected
    connections.
-   **BFS:** shortest-path distances, equivalent to Manhattan distances
    on this grid.
-   **Geometry:** recover coordinates from distances to three corners.
-   **Linear algebra:** use three known point correspondences to
    determine rotation/reflection and translation.