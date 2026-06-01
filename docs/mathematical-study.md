# Mathematical Study

## 1. Problem Model

Let `G = (V, E)` be a finite directed or undirected graph. Each edge `e in E` has a non-negative cost `c(e) >= 0`. Let `s in V` be the start vertex and `t in V` be the goal vertex.

A path from `s` to `t` is an ordered sequence:

```text
P = (v_0, v_1, ..., v_L)
```

where:

```text
v_0 = s
v_L = t
(v_i, v_{i+1}) in E for all i in {0, ..., L - 1}
```

The path cost is:

```text
C(P) = sum_{i=0}^{L-1} c(v_i, v_{i+1})
```

The classical shortest-path objective is:

```text
P* in argmin C(P)
```

over all valid paths from `s` to `t`.

## 2. Proposed Algorithm Family

The idea has two phases.

### Phase A: Fast Initial Path

Find a valid path `P_0` quickly, usually with a greedy heuristic.

Example greedy priority:

```text
priority(v) = h(v, t)
```

where `h` estimates distance from vertex `v` to the goal `t`.

Important distinction:

- Pure greedy descent may fail even when a path exists, because it can get trapped.
- Greedy best-first search with a frontier and visited set is complete on finite graphs if it keeps expanding until the goal is reached or all reachable vertices are exhausted.
- Greedy best-first search is generally not optimal.

So the first phase should be described as:

```text
FindPathFast(G, s, t, h) -> P_0
```

not as a shortest-path solver.

### Phase B: Anchored Parallel Refinement

Given path:

```text
P = (v_0, v_1, ..., v_L)
```

choose anchor indices:

```text
0 = a_0 < a_1 < ... < a_m = L
```

This creates segments:

```text
S_j = (v_{a_j}, v_{a_j+1}, ..., v_{a_{j+1}})
```

For each segment, solve an independent shortest-path problem:

```text
Q_j = ShortestPath(G, v_{a_j}, v_{a_{j+1}})
```

Then concatenate:

```text
P' = Q_0 + Q_1 + ... + Q_{m-1}
```

where repeated anchor vertices are merged during concatenation.

This is naturally parallel because every `Q_j` only depends on its two anchor endpoints and the graph.

## 3. Basic Guarantee

### Proposition 1: Validity Is Preserved

If every segment solver returns a valid path from `v_{a_j}` to `v_{a_{j+1}}`, then the concatenation `P'` is a valid path from `s` to `t`.

Proof sketch:

Each `Q_j` starts where the previous segment ends:

```text
end(Q_j) = v_{a_{j+1}} = start(Q_{j+1})
```

Since `a_0 = 0` and `a_m = L`, the full concatenation starts at `s` and ends at `t`.

### Proposition 2: Exact Segment Refinement Cannot Increase Cost

Assume each `Q_j` is an exact shortest path between its anchors. Then:

```text
C(P') <= C(P)
```

Proof sketch:

The original segment `S_j` is itself a valid path from `v_{a_j}` to `v_{a_{j+1}}`. Since `Q_j` is shortest between the same endpoints:

```text
C(Q_j) <= C(S_j)
```

Summing over all segments gives:

```text
sum C(Q_j) <= sum C(S_j)
```

therefore:

```text
C(P') <= C(P)
```

This is the strongest simple guarantee of the method.

## 4. Main Limitation

### Fixed Anchors Can Block the Global Optimum

Anchored refinement optimizes only paths that must pass through:

```text
v_{a_0}, v_{a_1}, ..., v_{a_m}
```

The global shortest path from `s` to `t` may avoid one or more of these anchors. If so, no amount of exact segment solving with the same anchors can recover the global optimum.

Counterexample structure:

```text
s -- A -- B -- C -- t
 \              /
  ---- D ------
```

Suppose the greedy path is:

```text
s -> A -> B -> C -> t
```

and the anchors include `B`. If the true shortest path is:

```text
s -> D -> t
```

then any anchored refinement that requires passing through `B` cannot produce the global optimum.

Conclusion:

The method is a monotone local improvement method, not a globally optimal solver by default.

## 5. Relationship To Known Search Ideas

The algorithm resembles several known concepts:

- Greedy best-first search for rapid first solution.
- Anytime algorithms, because a rough solution is improved over time.
- Path shortcutting, often used in robotics motion planning.
- Hierarchical path refinement, where coarse routes are improved locally.
- Divide-and-conquer shortest-path repair, with anchor constraints.

The distinctive part is the explicit parallel solving of anchored subproblems after a fast initial solution.

## 6. Complexity Model

Let:

- `L` be the number of edges in the initial path.
- `m` be the number of segments.
- `n_j` and `e_j` be the number of vertices and edges explored by the solver for segment `j`.

If Dijkstra is used per segment, the sequential cost is approximately:

```text
sum_j O((e_j + n_j) log n_j)
```

With ideal parallelism across `m` workers, wall-clock time is approximately:

```text
max_j O((e_j + n_j) log n_j)
```

plus scheduling and concatenation overhead.

However, this benefit depends on the segment searches being much smaller than the full graph. If each segment search explores most of the graph, parallel refinement can waste work compared with one global shortest-path search.

## 7. Anchor Selection

The example uses equal path-length partitions, such as a 100-step path split into:

```text
4 x 25
```

This is simple but not always best.

Candidate anchor strategies:

1. Equal number of path edges.
2. Equal accumulated path cost.
3. Geometric distance buckets.
4. Bottleneck-aware anchors near turns, obstacles, or high-cost regions.
5. Random anchors, repeated over many iterations.
6. Sliding-window anchors, where overlapping intervals are optimized.

Equal-size partitions are a good baseline, but they should not be assumed optimal.

## 8. Iterative Refinement Variants

### Variant A: One-Shot Anchored Refinement

```text
P_0 = FindPathFast(G, s, t, h)
P_1 = RefineAnchored(G, P_0, anchors)
return P_1
```

Pros:

- Simple.
- Easy to parallelize.
- Monotone if segment solvers are exact.

Cons:

- Can be trapped by bad anchors.

### Variant B: Repeated Refinement With New Anchors

```text
P = FindPathFast(G, s, t, h)
repeat until budget exhausted:
    anchors = ChooseAnchors(P)
    P = RefineAnchored(G, P, anchors)
return P
```

Pros:

- Still monotone if each refinement is exact.
- Can improve more than one-shot refinement.

Cons:

- Still may not be globally optimal unless anchor choices become sufficiently broad.

### Variant C: Sliding-Window Shortcutting

For window size `w`, solve:

```text
ShortestPath(G, v_i, v_{i+w})
```

for many values of `i`.

Non-overlapping windows can be parallelized directly. Overlapping windows require conflict resolution.

This is likely stronger than fixed 4-way partitioning because it reduces boundary artifacts.

## 9. Conditions For Global Optimality

Anchored refinement can recover a global shortest path if the chosen anchors all lie on at least one global shortest path in the correct order.

Formally, suppose `P*` is a shortest path from `s` to `t`, and:

```text
v_{a_0}, v_{a_1}, ..., v_{a_m}
```

appear in `P*` in that order. Then exact segment solving between consecutive anchors can reconstruct a path with globally optimal cost.

But this condition is generally unknown before solving the problem. Therefore it is not a practical guarantee, only a diagnostic criterion.

## 10. Scientific Hypotheses

The project should test the following hypotheses.

### H1: Fast First Solution

Greedy best-first search finds a valid path faster than Dijkstra or A* on many maps where the heuristic is informative.

Possible failure:

Greedy explores misleading corridors and is slower than A*.

### H2: Monotone Improvement

Exact anchored segment refinement never increases path cost.

This should hold mathematically and should be enforced by tests.

Possible failure:

Implementation errors in concatenation, duplicate anchors, or edge cost accounting.

### H3: Parallel Wall-Clock Benefit

For large maps, segment refinement can reduce wall-clock improvement time compared with a single full shortest-path pass.

Possible failure:

Each segment solver explores too much of the graph, causing redundant work.

### H4: Anchor Choice Dominates Quality

Repeated or sliding-window anchors produce better final paths than one fixed equal-size split.

Possible failure:

On some graph families, equal splits are already sufficient or the initial greedy path is too poor for local repair.

## 11. Current Conclusion

The idea is mathematically sound as an anytime improvement method:

```text
fast feasible path -> parallel local shortest paths -> no-worse path
```

It should not be marketed as an optimal path finding algorithm unless it includes a global optimality phase or a refinement schedule that eventually solves the full `s` to `t` problem.

The most promising framing is:

```text
parallel anytime path improvement from a greedy initial solution
```

That framing is precise, testable, and honest about the limitations.
