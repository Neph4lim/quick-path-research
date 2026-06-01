# Domain Estimates: N-Puzzle And Rubik's Cube

## Purpose

This note tests the PAPR idea on simple state-space planning domains rather than geometric pathfinding.

The goal is not to claim that PAPR immediately solves these puzzles well. The goal is to estimate whether the theory has a useful shape:

```text
find a rough solution
freeze or preserve some structure
repair smaller subproblems exactly
repeat with larger or different repair windows
```

In puzzles, the equivalent of a path is a sequence of moves. A repair replaces a move subsequence by a shorter subsequence with the same endpoints, or by a sequence that preserves selected already-good variables.

## 1. Generic Variable-Blocking Estimate

Suppose a state is described by `m` variables, each with about `q` possible values. A brute-force search over all variables has rough state volume:

```text
S_full = q^m
```

If `k` variables are fixed, blocked, or already solved and must remain solved, the reduced search volume is:

```text
S_reduced = q^{m-k}
```

The reduction factor is:

```text
S_full / S_reduced = q^k
```

This is the optimistic reason variable blocking is attractive. Every blocked variable can multiply the feasible exact-search depth.

But the estimate hides three hard facts:

- puzzle variables are coupled by legal moves,
- preserving solved variables can make the remaining subproblem harder,
- the shortest path may require temporarily breaking a solved variable.

So the right interpretation is:

```text
blocking variables reduces state volume but may also reduce maneuverability.
```

This is analogous to anchor constraints in path repair.

## 2. N-Puzzle State-Space Estimate

Consider the 15-puzzle: 15 numbered tiles plus one blank on a 4x4 board.

The reachable state count is:

```text
16! / 2 = 10,461,394,944,000
```

Suppose `k` tiles are locked in their solved positions and the remaining tiles plus blank are searched exactly. A rough remaining state count is:

```text
(16 - k)! / 2
```

This is approximate because puzzle parity and blank constraints need careful handling, but it is good enough for order-of-magnitude analysis.

| Locked tiles `k` | Approx states left | Reduction factor |
| ---: | ---: | ---: |
| 0 | 10,461,394,944,000 | 1 |
| 1 | 653,837,184,000 | 16 |
| 2 | 43,589,145,600 | 240 |
| 4 | 239,500,800 | 43,680 |
| 6 | 1,814,400 | 5,765,760 |
| 8 | 20,160 | 518,918,400 |
| 10 | 360 | 29,059,430,400 |
| 12 | 12 | 871,782,912,000 |

This shows why decomposition methods are powerful in sliding puzzles. Locking only 4 tiles reduces the brute state volume by about:

```text
4.37e4
```

Locking 8 tiles reduces it by about:

```text
5.19e8
```

## 3. What PAPR Means For N-Puzzle

There are two possible repair interpretations.

### 3.1 Path-Interval Repair

Given a candidate solution:

```text
P = move_1, move_2, ..., move_L
```

choose intervals:

```text
(i, j)
```

and exactly solve the shortest move sequence from state `P_i` to state `P_j`.

This is close to the original PAPR definition.

Guarantee:

If the replacement is exact and no longer than the original interval, total solution length cannot increase.

Risk:

The endpoints may be far apart in puzzle distance even when their move interval is short, because the original sequence may include wasteful loops or detours.

### 3.2 Variable-Preserving Repair

Choose a set of solved or valuable variables to preserve:

```text
B = {locked tiles}
```

and repair using only paths that keep `B` fixed.

This creates a constrained exact search:

```text
ShortestPath(state_a, state_b | preserve B)
```

This can massively reduce search volume, but it can also block the optimal solution.

This is the puzzle analogue of anchor bias:

```text
fixed anchors in pathfinding ~= fixed solved pieces in puzzles
```

## 4. Rubik's Cube State-Space Estimate

The 3x3 Rubik's Cube has:

```text
43,252,003,274,489,856,000
```

reachable states, approximately:

```text
4.33e19
```

A useful decomposition is:

- 8 corners: permutation and orientation,
- 12 edges: permutation and orientation,
- global parity and orientation constraints.

Ignoring the final global constraints for a first-order estimate, fixing one specific cubie in position and orientation gives roughly:

```text
corner fixed: about 8 * 3 = 24x reduction
edge fixed:   about 12 * 2 = 24x reduction
```

More generally:

```text
fix c corners: approximately (8! / (8-c)!) * 3^c
fix e edges:   approximately (12! / (12-e)!) * 2^e
```

reduction factor.

Example estimates:

| Fixed pieces | Approx reduction | Approx states left |
| --- | ---: | ---: |
| 1 corner | 24 | 1.80e18 |
| 2 corners | 504 | 8.58e16 |
| 4 corners | 136,080 | 3.18e14 |
| 4 edges | 190,080 | 2.28e14 |
| 4 corners + 4 edges | 25,866,086,400 | 1.67e9 |
| 4 corners + 8 edges | 695,280,402,432,000 | 62,208 |
| all corners | 88,179,840 | 4.90e11 |
| 8 edges | 5,109,350,400 | 8.47e9 |

The numbers are approximate because the real cube has global constraints, but the order of magnitude is the useful signal.

Fixing several pieces can reduce the remaining state space by 10 or more orders of magnitude.

## 5. What PAPR Means For Rubik's Cube

Rubik's Cube is not a natural shortest-path repair domain because legal moves strongly disturb many variables at once. Still, it is a good stress test for the theory.

### 5.1 Multi-Start Greedy

Generate several rough solutions with different strategies:

```text
P_1, P_2, ..., P_q
```

Examples:

- layer-first greedy,
- block-building greedy,
- random restart search,
- weighted heuristic search,
- partial goal ordering variants.

Then repair intervals or preserve selected solved structures.

### 5.2 Blocked-Variable Repair

Pick a set of pieces or features to preserve:

```text
B = solved block, solved layer, oriented edges, placed corners
```

and ask workers to find shorter move subsequences that preserve `B`.

This is similar to human solving methods:

```text
solve a block
preserve the block
solve another block
```

But from a shortest-path perspective, it is dangerous:

```text
the globally shortest solution may require temporarily breaking the block.
```

So this version is probably good for finding decent solutions, not for proving optimality.

### 5.3 Path-Interval Repair

Given a candidate solution sequence, choose intervals:

```text
move_i ... move_j
```

and exactly solve from the state before `move_i` to the state after `move_j`.

This is cleaner mathematically because the endpoints are fixed and validity is automatic.

The issue is search depth. Even a 12-move cube subproblem can have a large branching tree. If the effective branching factor is roughly `b`, exact brute force to depth `d` costs:

```text
O(b^d)
```

With cube move pruning, `b` may be much lower than the raw 18 face-turn options, but the exponential growth remains the central barrier.

## 6. Order-Of-Magnitude Gain From Exact Local Repair

Assume exact global search has effective branching factor `b` and optimal depth `D`:

```text
T_global ~= b^D
```

Now suppose a rough solution of length:

```text
L = beta D
```

is available, and PAPR repairs intervals of move length `w`.

A single exact repair costs roughly:

```text
T_repair ~= b^w
```

If multiscale repair generates:

```text
O(L log w_max)
```

intervals, total work is roughly:

```text
W_epoch ~= L log(w_max) b^{w_max}
```

With enough parallel workers, ideal wall-clock is closer to:

```text
T_epoch_inf ~= b^{w_max} + L log(L)
```

This is the central potential:

```text
if w_max << D, then b^{w_max} << b^D
```

Example:

```text
b = 10
D = 80
w_max = 8
```

Then:

```text
global brute force scale: 10^80
local repair scale:       10^8 per interval
```

The local repair may be feasible while the global proof is hopeless.

But the limitation is equally clear:

```text
local repairs of width 8 cannot guarantee an 80-move global optimum.
```

They only remove compressible local inefficiencies.

## 7. Compression Potential

Let the current solution be:

```text
P
```

and let `OPT(i, j)` be the optimal move distance between states `P_i` and `P_j`.

The compressible gain of interval `(i, j)` is:

```text
g(i, j) = (j - i) - OPT(i, j)
```

The total gain available to one repair batch is:

```text
max sum g(i, j)
```

over non-overlapping intervals.

This is again weighted interval scheduling.

The algorithm succeeds when rough greedy solutions contain many intervals with:

```text
g(i, j) > 0
```

It fails when the rough solution is globally bad but locally incompressible:

```text
g(i, j) = 0 for all affordable intervals
```

This is a key experimental diagnostic.

## 8. Critical Difference Between Puzzles And Spatial Paths

Spatial paths often have locality:

```text
changing one path segment usually affects nearby geometry.
```

Puzzles often have nonlocal move effects:

```text
one move changes many variables.
```

Therefore, PAPR is more naturally suited to spatial or graph pathfinding than to Rubik's Cube. Puzzles are still useful as stress tests because they expose the central weakness:

```text
fixed variables can reduce search dramatically,
but they can also block the true shortest solution.
```

## 9. Hypothesis From These Estimates

The estimates support a refined hypothesis:

```text
PAPR is promising when the domain has enough locality that many exact local repairs are both cheap and useful.
```

For the 15-puzzle and Rubik's Cube, variable blocking gives enormous theoretical state reduction. But the coupling of legal moves means the method needs careful tests:

- Does preserving solved variables leave enough maneuverability?
- Do greedy solutions contain many compressible intervals?
- Are affordable exact repairs deep enough to remove meaningful detours?
- Do multi-start rough solutions improve the chance of entering a good repair basin?

The most important measurable quantity is not the raw state-space reduction. It is:

```text
positive repair density = fraction of affordable intervals with g(i, j) > 0
```

If positive repair density is high, massive parallel repair has a real opportunity. If it is low, the algorithm will spend many workers proving that local intervals cannot be improved.
