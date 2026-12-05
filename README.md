# RustiksCube

This project aims to prove that every reachable configuration of a 3×3×3 Rubik’s Cube can be solved in at most 20 moves in the half-turn metric. In this metric, every 90°, 180°, or 270° face turn counts as one move.

## What is a Rubik's Cube?

A Rubik's Cube is a 3D combination puzzle. It was invented by Ernő Rubik. It consists of a cube made up of smaller cubes, each with colored stickers on its faces. The goal of the puzzle is to manipulate the cube so that each face is a single, uniform color.

## The structure of the cube

The cube consists of 27 smaller cubes arranged in a 3×3×3 grid. We refer to these smaller cubes as **cubies**. The cubies can be classified into three types based on their location and the number of stickers they have (as internal faces have no stickers):

- The **core cubie** has no stickers. It is located at the center of the cube and is not visible from the outside.
- The **center cubies** are the 6 cubies that have 1 sticker. They are located at the center of each face of the cube.
- The **edge cubies** are the 12 cubies that have 2 stickers. They are located at the edges of the cube, between the center cubies.
- The **corner cubies** are the 8 cubies that have 3 stickers. They are located at the corners of the cube, between the edge cubies.

Without loss of generality we orient the cube such that its center cubies face the following directions:

- Green faces left (L)
- Blue faces right (R)
- Red faces front (F)
- Orange faces back (B)
- White faces up (U)
- Yellow faces down (D)

The faces of the Rubik's Cube can be twisted in 90° increments around the axes of the cube. Each twist rotates a face of the cube and the cubies on that face.

The half-turn metric consists of 18 twists:

- L1, L2, L3 (Left face)
- R1, R2, R3 (Right face)
- F1, F2, F3 (Front face)
- B1, B2, B3 (Back face)
- U1, U2, U3 (Up face)
- D1, D2, D3 (Down face)

where X1 is a 90° clockwise twist of the X face, X2 is a 180° twist of the X face, and X3 is a 270° clockwise twist of the X face. Clockwise is defined as looking at the face from the outside of the cube.

With these definitions, we observe:

- The core cubie is fixed in location and orientation. We can ignore it in our model.
- The center cubies are fixed in location, but they can be rotated in place. However since their stickers are symmetric and thus their orientation is irrelevant, we can also ignore them in our model.
- Each edge and corner cubie is uniquely identified by the number and colors of its stickers.
- Edge cubies can be rotated in 2 ways.
- Corner cubies can be rotated in 3 ways.
- Corner cubies can only occupy corner slots.
- Edge cubies can only occupy edge slots.

A slot is a fixed spatial position in the 3×3×3 grid. While cubies move and rotate when faces are turned, slots remain stationary relative to the cube's coordinate system.

Our model of the cube will therefore only need to track the location and orientation of the 20 movable cubies (8 corner cubies and 12 edge cubies).

## The cubie-level representation of the cube

To identify cubies, we assign a unique integer index to each movable cubie based on the colors of its stickers:

- Edges
  - 0: white, red
  - 1: white, orange
  - 2: yellow, orange
  - 3: yellow, red
  - 4: white, blue
  - 5: white, green
  - 6: yellow, green
  - 7: yellow, blue
  - 8: red, blue
  - 9: red, green
  - 10: orange, green
  - 11: orange, blue
- Corners
  - 0: white, red, blue
  - 1: white, red, green
  - 2: white, orange, green
  - 3: white, orange, blue
  - 4: yellow, red, blue
  - 5: yellow, red, green
  - 6: yellow, orange, green
  - 7: yellow, orange, blue

Since corner cubies only occupy corner slots, and edge cubies only occupy edge slots, we can represent the location of the cubies as two separate permutations: one for the edges and one for the corners.

> [!NOTE]
> In mathematics, a [permutation](https://en.wikipedia.org/wiki/Permutation) is a bijective function of a finite set onto itself. In our case, the finite set is the set of all possible positions of the cubies.

To identify cubie orientations, we define a reference sticker for each cubie, and a reference face for each slot as follows:

- The reference sticker is the white or yellow sticker if it has one, and the green or blue sticker otherwise.
- The reference face of a slot is the Up or Down face if the slot has a visible Up or Down face, and the Left or Right face otherwise.

Now we can define the orientation of a cubie as follows:

- An edge cubie has orientation 0 if its reference sticker lies on the reference face of the slot it occupies, and orientation 1 otherwise.
- A corner cubie has orientation 0 if its reference sticker lies on the reference face of the slot it occupies, orientation 1 if a counterclockwise rotation of 120° (looking at the corner from the outside) would put its reference sticker on the reference face, and orientation 2 if a clockwise rotation of 120° would do so.

Thus we can represent the orientation of the cubies as two separate arrays: one for the edges and one for the corners.

In combination, we can represent the state of the cube at the cubie level as a 4-tuple $(\pi_e, o_e, \pi_c, o_c)$ where:

- $\pi_e$ is the **edge permutation**, where $\pi_e[i]$ is the index of the edge cubie currently occupying edge slot $i$ ($0 \le i < 12$).
- $o_e$ is the **edge orientation**, where $o_e[i]$ is the orientation of the edge cubie currently occupying edge slot $i$ ($0 \le i < 12$).
- $\pi_c$ is the **corner permutation**, where $\pi_c[i]$ is the index of the corner cubie currently occupying corner slot $i$ ($0 \le i < 8$).
- $o_c$ is the **corner orientation**, where $o_c[i]$ is the orientation of the corner cubie currently occupying corner slot $i$ ($0 \le i < 8$).

> [!NOTE]
> Mathematically, this 4-tuple is a member of the set $S_{12} \times \mathbb{Z}_2^{12} \times S_8 \times \mathbb{Z}_3^8$, where $S_n$ is the symmetric group of order $n$ and $\mathbb{Z}_m$ is the cyclic group of order $m$.

In the solved state, every cubie occupies its own slot with orientation 0:
- $\pi_e: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]$
- $o_e: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]$
- $\pi_c: [0, 1, 2, 3, 4, 5, 6, 7]$
- $o_c: [0, 0, 0, 0, 0, 0, 0, 0]$

The effect of a twist can be represented as a function that takes a 4-tuple $(\pi_e, o_e, \pi_c, o_c)$ and returns a new 4-tuple $(\pi'_e, o'_e, \pi'_c, o'_c)$. For example, the effect of L1 on the solved state is:
- $\pi'_e: [0, 1, 2, 3, 11, 5, 6, 8, 4, 9, 10, 7]$
- $o'_e: [0, 0, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1]$
- $\pi'_c: [2, 1, 6, 3, 0, 5, 4, 7]$
- $o'_c: [1, 0, 2, 0, 2, 0, 1, 0]$

## Reachability

Not every 4-tuple $(\pi_c, o_c, \pi_e, o_e)$ is reachable by legal face twists. A configuration is reachable if and only if it satisfies three invariants:

- Permutation parity: Corners and edges have the same permutation parity $$\operatorname{sgn}(\pi_c) = \operatorname{sgn}(\pi_e)$$
- Edge orientation sum: The sum of the edge orientations is even $$\sum_{j=0}^{11} o_e[j] \equiv 0 \pmod{2}$$
- Corner orientation sum: The sum of the corner orientations is divisible by 3 $$\sum_{i=0}^{7} o_c[i] \equiv 0 \pmod{3}$$

Together, these invariants reduce the unconstrained cubie space by a factor of $2 \times 3 \times 2 = 12$, giving the number of reachable configurations:$$\frac{8! \cdot 3^8 \cdot 12! \cdot 2^{12}}{12} = 8! \cdot 3^7 \cdot 12! \cdot 2^{10} = 43{,}252{,}003{,}274{,}489{,}856{,}000$$

Permutation parity exists because every 90° twist affects corners and edges in a similar way, it cycles 4 corners and 4 edges, which is an odd permutation.

# TODO: Not relevant?
We observe that every twist induces the same permutation parity on both the edge cubies and the corner cubies (odd for 90° and 270° turns, even for 180° turns), making all 18 twists even permutations of the movable cubies as a whole.

### The states of the Cube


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
