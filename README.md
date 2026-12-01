# RustiksCube

This project aims to prove that every reachable configuration of a 3×3×3 Rubik’s Cube can be solved in at most 20 moves in the half-turn metric. In this metric, every 90°, 180°, or 270° face turn counts as one move.

## The geometry

First we define a right-handed coordinate system:

- X-axis: Left to Right
- Y-axis: Front to Back
- Z-axis: Down to Up

A Rubik's Cube consists of 27 smaller cubes (called cubies) arranged in a 3×3×3 grid.

Cubies have colored stickers on the faces exposed at the cube’s surface.

- The **core cubie** is the only cubie that has no stickers. It is located at the center of the cube and is not visible from the outside.
- The **center cubies** are the 6 cubies that have 1 sticker. They are located at the center of each face of the cube.
- The **edge cubies** are the 12 cubies that have 2 stickers. They are located at the edges of the cube, between the center cubies.
- The **corner cubies** are the 8 cubies that have 3 stickers. They are located at the corners of the cube, between the edge cubies.

Without loss of generality we orient the cube such that its axes align with our coordinate system and the center cubies are colored as follows:

- Left side is Green
- Right side is Blue
- Front side is Red
- Back side is Orange
- Up side is White
- Down side is Yellow

In the Rubik's Cube's solved state, every side of the cube is a single color.

## The mechanics

The faces of the Rubik's Cube can be twisted in 90° increments around the axes of the cube. Each twist rotates a face of the cube and the cubies on that face.

The half-turn metric consists of 18 twists:

- L1, L2, L3 (Left face)
- R1, R2, R3 (Right face)
- F1, F2, F3 (Front face)
- B1, B2, B3 (Back face)
- U1, U2, U3 (Up face)
- D1, D2, D3 (Down face)

where X1 is a 90° clockwise twist of the X face, X2 is a 180° twist of the X face, and X3 is a 270° clockwise twist of the X face, when viewed from outside the cube looking at the X face.

## Cubie positions and orientations

Because the core cubie and the 6 center cubies are fixed, every configuration of the Rubik’s Cube is completely determined by the states of the 20 movable cubies (8 corner cubies and 12 edge cubies).

We label each movable cubie and each physical slot on the cube by the faces they touch in the solved state, and assign each an integer index:

- Edges (0...11):
  - 0: UF, 1: UB, 2: DB, 3: DF (M-slice)
  - 4: UL, 5: UR, 6: DR, 7: DL (S-slice)
  - 8: FL, 9: FR, 10: BR, 11: BL (E-slice)
- Corners (0...7):
  - 0: UFL, 1: UFR, 2: UBL, 3: UBR, 4: DFL, 5: DFR, 6: DBL, 7: DBR

Each movable cubie occupies a unique slot of its own type. In addition to its slot, each cubie can sit in one of multiple possible rotational states.

We define an edge cubie's reference sticker as the White or Yellow (U/D-colored) sticker if it has one, and the Green or Blue (L/R-colored) sticker otherwise. In accordance with this definition, we define a edge slot's reference face as the U or D face if it has a U or D face, and the L or R face otherwise.

An edge cubie has orientation 0 if its reference sticker lies on the reference face of the slot it occupies, and orientation 1 otherwise.

We define a corner cubie's reference sticker as the White or Yellow (U/D-colored) sticker, and a corner slot's reference face as the U or D face.

A corner cubie has orientation 0 if its reference sticker lies on the reference face of the slot it occupies, orientation 1 if a counterclockwise twist (looking at the corner from the outside) would put its reference sticker on the reference face, and orientation 2 if a clockwise twist would do so.

TODO: Is this useful?
Notice that the edge indexing groups the 12 edges into the three orthogonal middle slices: M-slice (0...3), S-slice (4...7), and E-slice (8...11).

## The Cube's state representation at the cubie level

With the above definitions, we can represent the state of the cube at the cubie level as a 4-tuple $(\pi_c, o_c, \pi_e, o_e)$ using a slot-indexed convention:

- Corner permutation $\pi_c \in S_8$: $\pi_c[i]$ is the index of the corner cubie currently occupying corner slot $i$ ($0 \le i < 8$).
- Corner orientation $o_c \in \mathbb{Z}_3^8$: $o_c[i] \in \{0, 1, 2\}$ is the orientation of the corner cubie currently occupying corner slot $i$.
- Edge permutation $\pi_e \in S_{12}$: $\pi_e[i]$ is the index of the edge cubie currently occupying edge slot $i$ ($0 \le i < 12$).
- Edge orientation $o_e \in \mathbb{Z}_2^{12}$: $o_e[i] \in \{0, 1\}$ is the orientation of the edge cubie currently occupying edge slot $i$.

In the solved (identity) state, every cubie occupies its own slot with orientation 0:

$$\pi_c[i] = i, \quad o_c[i] = 0, \quad \pi_e[j] = j, \quad o_e[j] = 0$$

The solved state of the cube is represented as follows:
- edge locations: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]
- edge orientations: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
- corner locations: [0, 1, 2, 3, 4, 5, 6, 7]
- corner orientations: [0, 0, 0, 0, 0, 0, 0, 0]

The effect of a twist on the cube's state can be represented as a permutation of the cubies and a change in their orientations.
L1 turns the cube from the solved state to the following state:
- edge locations: [0, 1, 2, 3, 5, 7, 6, 4, 8, 9, 10, 11]
- edge orientations: [0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0]
- corner locations: [0, 1, 2, 3, 5, 7, 6, 4]
- corner orientations: [0, 0, 0, 0, 1, 1, 0, 2]

## Reachability

Not every 4-tuple $(\pi_c, o_c, \pi_e, o_e)$ is reachable by legal face twists. A configuration is reachable if and only if it satisfies three invariants:

- Permutation parity: Corners and edges have the same permutation parity $$\operatorname{sgn}(\pi_c) = \operatorname{sgn}(\pi_e)$$
- Edge orientation sum: The sum of the edge orientations is even $$\sum_{j=0}^{11} o_e[j] \equiv 0 \pmod{2}$$
- Corner orientation sum: The sum of the corner orientations is divisible by 3 $$\sum_{i=0}^{7} o_c[i] \equiv 0 \pmod{3}$$

Together, these invariants reduce the unconstrained cubie space by a factor of $2 \times 3 \times 2 = 12$, giving the number of reachable configurations:$$\frac{8! \cdot 3^8 \cdot 12! \cdot 2^{12}}{12} = 8! \cdot 3^7 \cdot 12! \cdot 2^{10} = 43{,}252{,}003{,}274{,}489{,}856{,}000$$

Permutation parity exists because every 90° twist affects corners and edges in a similar way, it cycles 4 corners and 4 edges, which is an odd permutation.

# TODO: Not relevant?
We observe that every twist induces the same permutation parity on both the edge cubies and the corner cubies (odd for 90° and 270° turns, even for 180° turns), making all 18 twists even permutations of the movable cubies as a whole.

## Modeling the Cube at the cubie level

Given our choice of orienting the cube, the core and center cubies are fixed and we don't need to model them.

We model the edge and corner cubies via their location and orientation.

### The states of the Cube



### Edge Cubies

Each edge has orientation 0 or 1.
For edges with a U/D-colored sticker, this is the primary sticker. For edges without a U/D-colored sticker, the L/R-colored sticker is the primary sticker.
An edge that is part of the U or D face, has orientation 0 if its primary sticker is in the U or D face. Otherwise its orientation is 1.
An edge that is not part of the U or D face, has orientation 0 if its primary sticker is in the L or R face. Otherwise its orientation is 1.

### Corner Cubies

Each corner cubie:

- occupies one of 8 positions
- has 3 possible orientations

In the solved state, corners are numbered as follows:

| Index | Position |
| ----- | -------- |
| 0     | UFL      |
| 1     | UFR      |
| 2     | UBL      |
| 3     | UBR      |
| 4     | DFL      |
| 5     | DFR      |
| 6     | DBL      |
| 7     | DBR      |

Each corner has orientation 0 or 1 or 2.
A corner has orientation 0 if its U/D-colored sticker is in the U or D face.
A corner has orientation 1 if a counterclockwise twist (looking at the corner) would put its U/D-colored sticker in the U or D face.
A corner has orientation 2 if a clockwise twist (looking at the corner) would put its U/D-colored sticker in the U or D face.

## Getting Started

To build and run this project, you'll need Rust installed on your system.

To install Rust, follow the instructions at [rustup.rs](https://rustup.rs/).

### Building the Project

```bash
cargo build --release
```

### Solving cube states

To solve a file, run
```bash
cargo run --release --bin rubikscube <file>
```

The file is expected to contain a space-separated sequence of twists on each line of the file. Each line is interpreted as the sequence of twists that are applied to a solved cube. The result is interpreted as an input cube state.

This project comes with multiple files:

- `test_pos_small.txt` contains 1'000 input sequences. Containing:
  - 1 empty sequence
  - all 18 1-twist sequences
  - all 18*18 2-twist sequences
  - the [superflip](https://en.wikipedia.org/wiki/Superflip) sequence
  - the rest are randomly generated sequences
- `test_pos_10k.txt` contains 10'000 randomly generated sequences
- `test_pos_100k.txt` contains 100'000 randomly generated sequences
- `test_pos_1000k.txt` contains 1000'000 randomly generated sequences

To run them, run
```bash
cargo run --release --bin rubikscube test_pos_small.txt
cargo run --release --bin rubikscube test_pos_10k.txt
cargo run --release --bin rubikscube test_pos_100k.txt
cargo run --release --bin rubikscube test_pos_1000k.txt
```

Here's an example output of `test_pos_100k.txt` on an AMD Ryzen 9 9950X3D 16-Core Processor with HT and DDR5 RAM with 4x 32-bit channels at 3600 MT/s.
```
Total time taken: 30.7557862s
Average time per solve: 307.557µs
Phase 1: 443’308’238
Phase 2: 48’126’967
Phase 1 dst: 366’404’317
Phase 2 dst: 53’535’633
Corner dst: 95’107’772
Corner cuts: 28’776’954 (30.26%)
Twists: 442’683’682
Slack cuts: 4’252’291
```

Here's an example output of `test_pos_1000k.txt`
```
Total time taken: 306.6161887s
Average time per solve: 306.616µs
Phase 1: 4’413’210’006
Phase 2: 481’014’779
Phase 1 dst: 3’647’064’504
Phase 2 dst: 535’087’348
Corner dst: 944’285’944
Corner cuts: 285’130’723 (30.20%)
Twists: 4’406’961’429
Slack cuts: 42’431’134
```

### Running Benchmarks

To run the benchmark, execute
```bash
cargo run --release --bin benchmark
```

Here's an example output of an AMD Ryzen 9 9950X3D 16-Core Processor with DDR5 RAM at 3600 MT/s
```
Twister initialized in 0.003 seconds
SubsetTwister initialized in 0.001 seconds
SubsetIndex initialized in 0.660 seconds
nth_permutation (len 4)       39.9 ns
nth_permutation (len 8)       69.0 ns
nth_combination (12, 4)       51.4 ns
permutation_index (len 4)      5.1 ns
permutation_index (len 8)      9.5 ns
encode (base 2)               13.4 ns
encode (base 3)               11.4 ns
decode (base 2)               42.0 ns
decode (base 3)               34.7 ns
Corners twist                 27.6 ns
Corners conjugated_by         65.7 ns
Corners from_indices         108.5 ns
Corners prm_index              7.3 ns
Corners ori_index              5.3 ns
Edges twist                   28.0 ns
Edges conjugated_by           75.2 ns
Edges from_indices           368.2 ns
Edges from_subset_indices     62.9 ns
Edges x_loc_prm_index         30.8 ns
Edges y_loc_prm_index         31.6 ns
Edges z_loc_prm_index         31.5 ns
Edges xy_prm_index            26.9 ns
Edges ori_index                4.2 ns
SubsetCube twisted            14.4 ns
SubsetCube from_index         20.0 ns
SubsetCube index               0.6 ns
Cube twisted                   8.8 ns
Cube from_corner_index        28.7 ns
Cube from_coset_index         29.0 ns
Cube corner_index              0.7 ns
Cube subset_cube              10.2 ns
Cube coset_index               0.8 ns
Corners distance               4.4 ns
Coset distance                13.2 ns
Subset distance               53.2 ns
TwoPhaseSolver phase_2      2216.2 ns
```

### Running the GUI

To run the graphical user interface, execute
```bash
cargo run --release --bin gui
```

### Running Tests

```bash
cargo test --release
```
