# Parallel Anchored Path Repair

## Toward A Massively Parallel Anytime Path Finding Algorithm

### Status

Research draft, not a completed paper.

The goal is to turn a simple observation into a precise mathematical object:

```text
Find one valid path quickly, then use parallel workers to repair many subpaths.
```

The central question is not whether this is always better than A* or Dijkstra. It is:

```text
Can path finding be reframed as fast feasibility followed by massively parallel monotone repair?
```

This draft formalizes that question, states hypotheses, and identifies the mathematical limits that need experiments.

## Abstract

We study a path finding method that first obtains a feasible path quickly, then improves it through parallel local shortest-path repairs. Given an initial path `P = (v_0, ..., v_L)`, many workers independently solve subproblems of the form `ShortestPath(v_i, v_j)` for intervals `(i, j)` along the current path. Each successful repair proposes replacing the original subpath `P[i:j]` by a cheaper path with the same endpoints. A merge step selects a compatible set of non-overlapping repairs and applies them simultaneously.

The method is naturally anytime: the first phase provides a valid path early, and each exact repair batch cannot increase path cost. The method is not globally optimal by default, because local endpoint constraints can prevent rerouting through paths that avoid selected anchors. However, if interval selection is widened, repeated, randomized, or made multiscale, the algorithm becomes a parallel framework for progressively removing anchor artifacts.

We propose the name **Parallel Anchored Path Repair** (PAPR) for this algorithm family.

## 1. Motivation

Classical shortest-path algorithms usually treat the problem as a single global search. This is mathematically clean, but it is not obviously aligned with modern hardware. Many machines now provide many CPU cores, GPU-like parallelism, or distributed workers. A path finding algorithm that exposes thousands of independent improvement tasks may be useful even if its individual tasks are simple.

The motivating example is:

```text
initial path length = 100
split into 4 subpaths of 25
repair each subpath independently
concatenate the repaired subpaths
```

That version is valid but too restrictive. A stronger formulation is:

```text
Generate many candidate intervals along the current path.
Repair all candidate intervals in parallel.
Keep the best compatible set of repairs.
Repeat.
```

This makes the approach closer to a massively parallel optimization process than a single fixed divide-and-conquer split.

## 2. Related Ideas

This draft is not claiming that every component is new. It combines ideas that appear in nearby forms:

- Greedy best-first search: fast first solution, not generally optimal.
- Anytime search: return a solution early and improve it with more computation.
- Path shortcutting: replace a path segment with a shorter valid connection.
- Partial shortcutting: improve path quality by shortcutting selected dimensions or portions of a path.
- Hierarchical path finding: solve a coarse route and refine local sections.
- Local replanning and path repair: repair parts of an existing solution after changes or under limited budget.

The specific object studied here is the combination:

```text
fast initial feasible path
+ many parallel endpoint-constrained repair searches
+ compatible repair selection
+ repeated anytime refinement
```

### Novelty Hypothesis

The working novelty hypothesis is:

```text
Parallel path repair can be formalized as a batch interval-optimization problem over a current feasible path, where candidate endpoint-constrained repairs are generated independently and merged by a compatibility optimizer.
```

This should be treated as a research hypothesis, not a fact. The literature review must try to falsify it by searching for prior algorithms that already combine:

- an initial feasible path as the primary scaffold,
- many concurrent shortest-path repairs between pairs of vertices on that path,
- a non-overlap or compatibility merge step,
- repeated anytime refinement over the repaired path.

If an exact prior match is found, the contribution should shift from algorithmic novelty to analysis, implementation, benchmarking, or a specific massively parallel variant.

Relevant references include:

- Likhachev, Gordon, and Thrun, "ARA*: Anytime A* with Provable Bounds on Sub-Optimality", 2003. <https://robots.stanford.edu/papers/Likhachev03b.pdf>
- Geraerts and Overmars, "Creating High-Quality Paths for Motion Planning", 2007. <https://dspace.library.uu.nl/handle/1874/31850>
- Luna, Sucan, Moll, and Kavraki, "Anytime Solution Optimization for Sampling-Based Motion Planning", 2013. <https://www.kavrakilab.org/publications/luna-sucan2013anytime-solution-optimization.html>
- OMPL, `AnytimePathShortening`. <https://docs.ros.org/en/kilted/p/ompl/generated/classompl_1_1geometric_1_1AnytimePathShortening.html>
- Botea, Muller, and Schaeffer, "Near Optimal Hierarchical Path-Finding", 2004. <https://citeseerx.ist.psu.edu/document?doi=b0f0432ba69e4d730b93a75e3d19c8e9d811efac>
- Sturtevant and Buro, "Partial Pathfinding Using Map Abstraction and Refinement", 2005. <https://www.cs.du.edu/~sturtevant/papers/partialpathfinding.pdf>

## 3. Problem Definition

Let:

```text
G = (V, E)
```

be a finite directed or undirected graph with edge cost:

```text
c : E -> R_{\ge 0}
```

Let `s in V` be the start and `t in V` be the goal.

A path is:

```text
P = (v_0, v_1, ..., v_L)
```

with:

```text
v_0 = s
v_L = t
(v_i, v_{i+1}) in E
```

Its cost is:

```text
C(P) = sum_{i=0}^{L-1} c(v_i, v_{i+1})
```

For indices `0 <= i < j <= L`, define the subpath:

```text
P[i:j] = (v_i, v_{i+1}, ..., v_j)
```

and its cost:

```text
C(P[i:j]) = sum_{k=i}^{j-1} c(v_k, v_{k+1})
```

A repair for interval `(i, j)` is any valid path:

```text
Q_{i,j}
```

from `v_i` to `v_j`.

The repair gain is:

```text
g(i, j) = C(P[i:j]) - C(Q_{i,j})
```

A repair is improving if:

```text
g(i, j) > 0
```

## 4. The PAPR Algorithm Family

### 4.1 High-Level Algorithm

```text
P = FastFeasiblePath(G, s, t)

while budget remains:
    I = GenerateIntervals(P)
    in parallel:
        for each (i, j) in I:
            Q_{i,j} = Repair(G, P, i, j)
            g(i, j) = C(P[i:j]) - C(Q_{i,j})

    R = SelectCompatibleRepairs({(i, j, Q_{i,j}, g(i,j))})
    P = ApplyRepairs(P, R)

return P
```

### 4.2 Fixed Split Is A Special Case

The original 100-step, 4-segment example is recovered by choosing:

```text
I = {(0, 25), (25, 50), (50, 75), (75, 100)}
```

Since these intervals do not overlap, all repairs can be applied directly.

### 4.3 Massively Parallel Variant

The more interesting version generates many intervals:

```text
I = {(i, j) : 0 <= i < j <= L, j - i <= w_max}
```

or a multiscale interval family:

```text
j - i in {4, 8, 16, 32, 64, ...}
```

Every interval can be sent to a worker independently. The merge step then chooses repairs that do not overlap.

This exposes up to:

```text
O(L w_max)
```

repair tasks for bounded windows, or:

```text
O(L^2)
```

tasks if all endpoint pairs along the path are considered.

In practice, unrestricted `O(L^2)` repair is probably too expensive, but it is mathematically useful as the upper limit of available parallelism.

### 4.4 Multi-Start Feasibility Ensemble

The initial path does not need to be unique. A stronger version starts several cheap path generators with different settings:

```text
for r in {1, ..., q} in parallel:
    P_r = FastFeasiblePath(G, s, t, seed=r, settings=theta_r)
```

The settings may vary:

- random seed,
- neighbor ordering,
- tie-breaking,
- greediness level,
- local noise,
- corridor preference,
- weighted heuristic,
- exploration budget.

Then each initial path can be repaired independently:

```text
for r in {1, ..., q} in parallel:
    P'_r = PAPR-Repair(G, P_r)

return argmin_r C(P'_r)
```

This is useful because a bad first path can trap local repair in a poor corridor. Multiple first paths increase the chance that at least one path enters a repairable corridor near a high-quality solution.

The multi-start version should be analyzed as an ensemble:

```text
PAPR_q = best repaired path among q independent or diversified initial paths
```

It adds parallelism at the top level, before interval repair begins.

## 5. Compatibility And Merge

Two repairs `(i, j)` and `(k, l)` are compatible if their intervals do not overlap:

```text
j <= k or l <= i
```

Given a set of candidate repairs with gains `g(i, j)`, the merge problem is:

```text
maximize sum g(i, j)
subject to selected intervals being non-overlapping
and g(i, j) > 0
```

This is the classical weighted interval scheduling problem.

Therefore, after the parallel repair phase, the best compatible repair set among the proposed intervals can be selected in:

```text
O(|I| log |I|)
```

time after sorting by interval endpoint.

This merge step is important. If many overlapping repairs are computed in parallel, applying all of them is invalid. Weighted interval scheduling gives a principled deterministic selection rule.

## 6. Core Theorems

### Theorem 1: Single Repair Preserves Validity

Let `P` be a valid path from `s` to `t`. Let `Q_{i,j}` be a valid path from `v_i` to `v_j`. Replacing `P[i:j]` by `Q_{i,j}` produces a valid path from `s` to `t`.

Proof:

The prefix of `P` from `s` to `v_i` is valid. The repair path from `v_i` to `v_j` is valid. The suffix of `P` from `v_j` to `t` is valid. Their endpoints match, so concatenation is valid.

### Theorem 2: Compatible Batch Repair Preserves Validity

Let `R` be a set of pairwise non-overlapping repairs. Applying all repairs in path order produces a valid path from `s` to `t`.

Proof:

Sort repairs by start index. Between repaired intervals, keep the original path segments. Since intervals do not overlap, each retained or repaired segment has endpoints matching the next segment. Concatenation preserves validity.

### Theorem 3: Exact Positive-Gain Repairs Are Monotone

If every selected repair satisfies:

```text
C(Q_{i,j}) <= C(P[i:j])
```

then the repaired path `P'` satisfies:

```text
C(P') <= C(P)
```

If at least one selected repair has strict positive gain and no selected repair has negative gain, then:

```text
C(P') < C(P)
```

Proof:

All unrepaired portions have unchanged cost. Each repaired portion has cost no greater than the original subpath. Summing over disjoint portions gives the result.

### Theorem 4: Weighted Interval Merge Is Optimal Among Proposed Repairs

Given a fixed candidate set `I` and fixed repair paths `Q_{i,j}`, selecting a maximum-gain compatible set of repairs is exactly weighted interval scheduling.

Therefore the merge step returns the best cost decrease achievable from the proposed repairs without overlap.

Important limitation:

This is only optimal relative to the proposed interval set and repair paths. It is not necessarily globally shortest from `s` to `t`.

### Theorem 5: No Positive Repair Implies Local Optimality Relative To An Interval Family

Let `F(P)` be the interval family generated for path `P`. Suppose every interval `(i, j) in F(P)` is solved exactly over the allowed repair subgraph, and no interval has positive gain:

```text
C(Q_{i,j}) >= C(P[i:j])
```

for all `(i, j) in F(P)`.

Then `P` is locally optimal with respect to the replacement moves defined by `F(P)`.

Proof:

The only allowed move is to replace `P[i:j]` by a valid path between `v_i` and `v_j` for some `(i, j) in F(P)`. By assumption, none of these replacements reduces cost. Therefore no single allowed move improves `P`.

Important limitation:

This does not imply global optimality unless the interval family and repair subgraphs are globally sufficient.

### Theorem 6: Full-Interval Sufficiency

If the interval family contains the full interval:

```text
(0, L)
```

and `Repair(G, P, 0, L)` is an exact shortest-path solver on the full graph, then one repair batch can recover a globally shortest path from `s` to `t`.

Proof:

The endpoints of the full interval are:

```text
v_0 = s
v_L = t
```

An exact repair for `(0, L)` is exactly the original shortest-path problem from `s` to `t`.

Practical consequence:

PAPR can be interpreted as a spectrum:

```text
small local intervals: cheap, parallel, not globally complete
large intervals: more expensive, less local, stronger correction
full interval: classical global optimal search
```

### Theorem 7: Multi-Start Dominance

Let `A` be a single-start PAPR run and let `A_q` be a multi-start version that includes the same start strategy as one of its `q` candidates and returns the cheapest repaired path among them. Then:

```text
C(A_q) <= C(A)
```

provided all candidates return valid paths and the final selection is by path cost.

Proof:

The single-start result is one candidate in the multi-start set. Taking the minimum cost over a set that contains that candidate cannot produce a larger cost.

### Theorem 8: Bounded Exact Repair Gives Bounded Local Optimality

Suppose there is a known exact-solver budget `B_tau`: every repair subproblem whose explored search volume is at most `B_tau` can be solved within acceptable time `tau`.

Let `F_tau(P)` be the family of intervals whose endpoint-constrained repair problems fit inside that budget. If PAPR repeatedly applies exact no-worse repairs from `F_tau(P)` until no positive repair remains, then the final path is locally optimal relative to all repairs that fit inside the exact-solver budget.

Proof:

Each accepted repair is exact and no worse, so path cost decreases monotonically or remains unchanged. When the process stops, no interval in `F_tau(P)` has a positive exact repair. By Theorem 5, the path is locally optimal relative to that repair family.

Interpretation:

This captures the practical idea:

```text
Use exact search wherever exact search is cheap enough.
```

If exact shortest path is affordable for subpaths of small explored volume, then PAPR can compress those subpaths with optimal local repairs while avoiding one expensive global proof.

Careful point:

The budget should be defined by explored search volume, not only by path depth. In open grid geometry, depth is often correlated with volume. In general graphs, a shallow subproblem can still branch explosively.

### Theorem 9: Increasing Repair Budget Recovers Global Optimality In The Limit

Consider a sequence of repair budgets:

```text
B_1 < B_2 < ... < B_k < ...
```

and corresponding interval families:

```text
F_{B_1}(P) subseteq F_{B_2}(P) subseteq ...
```

If for some budget `B_K`, the family includes the full interval `(0, L)` and the repair operator solves that full interval exactly on the full graph, then PAPR can recover a globally shortest path.

Proof:

At budget `B_K`, repairing `(0, L)` is exactly solving the shortest-path problem from `s` to `t`. By Theorem 6, the returned repair is globally optimal.

Interpretation:

PAPR can be viewed as progressive compression:

```text
cheap local compression
-> broader compression
-> full exact compression if time is unlimited
```

With strict time limits, the algorithm returns the best compressed path found so far. Without time limits, if the repair schedule eventually includes the full exact problem, the method inherits the optimality of Dijkstra or A*.

## 7. Why Fixed Anchors Are Weak

If we split a path into fixed segments:

```text
(v_0, v_25), (v_25, v_50), ...
```

then every final path must still pass through:

```text
v_25, v_50, ...
```

These vertices become forced anchors.

If the true shortest path avoids one of these anchors, fixed anchored repair cannot recover the optimum. This is not an implementation issue. It is a mathematical restriction of the search space.

The repair search space for anchors `A = (a_0, ..., a_m)` is:

```text
Omega_A = {paths from s to t that pass through v_{a_0}, ..., v_{a_m} in order}
```

Anchored repair solves, at best:

```text
min_{P in Omega_A} C(P)
```

The global shortest path solves:

```text
min_{P from s to t} C(P)
```

Since:

```text
Omega_A subseteq {all paths from s to t}
```

the anchored optimum can be strictly worse than the global optimum.

## 8. How To Reduce Anchor Bias

The algorithm should not rely only on one fixed partition. Candidate strategies:

### 8.1 Sliding Windows

Repair intervals:

```text
(0, w), (1, w+1), (2, w+2), ...
```

This lets boundaries move over time.

### 8.2 Multiscale Windows

Repair many window sizes:

```text
w in {4, 8, 16, 32, 64}
```

Small windows are cheap and local. Large windows can remove bigger structural mistakes.

### 8.3 Random Anchors

Sample intervals randomly across iterations. This avoids repeatedly preserving the same bad anchor set.

### 8.4 Endpoint Dropping

If the current path is:

```text
v_i -> ... -> v_k -> ... -> v_j
```

then a repair `(i, j)` can remove anchor `v_k` entirely. Larger intervals therefore weaken the anchor constraints imposed by smaller intervals.

### 8.5 Global Interval As Certificate

Including interval `(0, L)` makes the repair equivalent to solving the original shortest-path problem. This destroys the local-parallel advantage but gives a useful theoretical endpoint:

```text
PAPR + full interval = globally optimal if Repair is exact
```

So the algorithm can be viewed as a continuum:

```text
many cheap local repairs -> fewer broad repairs -> one global proof
```

## 9. Locality Constraint

A dangerous assumption is that a segment shortest-path query is cheap. If every worker runs Dijkstra on the full graph, then many workers may redundantly search most of the same graph.

To be scalable, each repair should usually operate on a local subgraph:

```text
G_{i,j,r} = LocalNeighborhood(G, P[i:j], r)
```

where `r` is a radius, corridor width, obstacle expansion, or heuristic bound.

Then the repair is:

```text
Q_{i,j} = ShortestPath(G_{i,j,r}, v_i, v_j)
```

This changes the guarantee:

- Validity is still guaranteed if `Q_{i,j}` is valid in `G`.
- Monotonicity is still guaranteed if `Q_{i,j}` is no more expensive than `P[i:j]`.
- Global optimality is even less guaranteed, because the repair is restricted to a local subgraph.

But locality is probably essential for massive parallelism.

## 10. A* Complexity And The Cost Of Convergence

This section motivates why the algorithm separates:

```text
fast feasibility
```

from:

```text
parallel improvement
```

### 10.1 A* With An Admissible Heuristic

Let:

- `b` be the effective branching factor.
- `d` be the depth, or number of edges, of an optimal path.
- `N_A` be the number of nodes expanded by A*.
- `M_A` be the number of generated nodes.
- `C_h` be the computational cost of evaluating the heuristic `h(n)`.

A* expands nodes by increasing:

```text
f(n) = g(n) + h(n)
```

where `g(n)` is the known cost from the start to `n`, and `h(n)` estimates the remaining cost from `n` to the goal.

If `h` is admissible:

```text
h(n) <= h*(n)
```

where `h*(n)` is the true remaining shortest-path cost, then A* is optimal under standard assumptions.

A useful implementation-level complexity model is:

```text
T_A* = O(M_A C_h + M_A log M_A + edge_relaxations)
```

For bounded branching factor, this is commonly simplified to:

```text
T_A* = O(M_A (C_h + log M_A))
```

and:

```text
Space_A* = O(M_A)
```

The important point is that `M_A` depends strongly on heuristic quality.

With an excellent heuristic:

```text
M_A approximately O(d)
```

With a weak heuristic:

```text
M_A approximately O(b^d)
```

So A* can range from near-linear in path length to exponential in path depth.

### 10.2 A* With No Heuristic

If:

```text
h(n) = 0
```

then A* becomes Dijkstra's algorithm.

It no longer has heuristic guidance toward the goal. Instead, it expands outward by increasing known distance from the start.

In an unweighted graph, this is equivalent to breadth-first search:

```text
T = O(number of states with distance <= d)
```

For a roughly uniform branching factor `b`, this is:

```text
O(b^d)
```

This is the core long-path problem:

```text
without guidance, the search frontier grows as a volume, while the desired path grows as a line.
```

For grid intuition:

- A path of length `d` has `O(d)` vertices.
- An unguided radius-`d` search in 2D touches `O(d^2)` vertices.
- In 3D it touches `O(d^3)` vertices.
- In general graph search with branching factor `b`, the worst case is `O(b^d)`.

So convergence to an optimal path without a useful heuristic can become too expensive on long paths.

### 10.3 Greedy Feasibility Search

Greedy best-first search uses a priority like:

```text
priority(n) = h_fast(n)
```

instead of:

```text
priority(n) = g(n) + h(n)
```

The heuristic `h_fast` does not need to be admissible. It can be cheap, approximate, learned, geometric, or domain-specific.

If the greedy search quickly follows a corridor to the goal, its cost can be close to:

```text
T_greedy = O(d (C_fast + log W))
```

where:

- `d` is the returned path length,
- `C_fast` is the cost of the cheap priority estimate,
- `W` is the typical frontier size.

In the best case, this is much faster than A* or Dijkstra because it does not try to prove optimality. It tries to reach the goal.

But this is not a worst-case guarantee. Greedy search can be misled and can expand many nodes, or even fail if implemented as pure local descent without a frontier.

The defensible statement is:

```text
Greedy feasibility search can be much faster because it removes the burden of proving that no better path exists.
```

The price is:

```text
the first path may be very suboptimal.
```

### 10.4 Pure Local Greedy Without A Global Heuristic

There is an even cheaper class of feasibility search:

```text
from the current vertex, choose a locally promising next edge
```

Examples of local priority rules:

- smallest immediate edge cost,
- largest forward progress under a crude direction estimate,
- least visited neighbor,
- random neighbor with backtracking,
- domain-specific local policy.

Such a method may not evaluate a global heuristic `h(n, t)` at all. If it reaches the goal after `L_g` path steps and inspects at most `b` neighbors per step, its best-case time is:

```text
T_local = O(L_g b)
```

or:

```text
T_local = O(L_g b C_local)
```

if each local decision has cost `C_local`.

This can be dramatically smaller than A* or Dijkstra on long paths because it does not maintain a global frontier, does not sort all discovered alternatives, and does not prove optimality.

But the weakness is severe:

- it can loop,
- it can hit a dead end,
- it can choose a path with arbitrarily bad cost,
- it can fail even when a path exists unless it has backtracking or a frontier.

So the mathematical role of pure local greedy is not:

```text
reliable shortest-path algorithm
```

It is:

```text
cheap path hypothesis generator
```

PAPR can then treat the generated path as a scaffold to be repaired.

### 10.5 Why This Motivates Parallel Repair

A* spends effort on global convergence:

```text
prove optimality from s to t
```

Greedy feasibility search spends effort on reachability:

```text
find any path from s to t
```

PAPR proposes a third structure:

```text
find any path quickly,
then improve many parts of it in parallel.
```

The core bet is that once a feasible path exists, the problem can be decomposed into many local improvement questions:

```text
Can this subpath be replaced by a shorter path between the same endpoints?
```

Each question is smaller than the original global proof, and many such questions are independent.

This does not remove the worst-case hardness of shortest-path optimality. It changes the practical objective:

```text
Do not force one search process to converge globally before returning value.
Return value early, then use parallelism to reduce error.
```

### 10.6 Complexity Contrast

The intended contrast is:

| Method | Goal | Typical time model | Guarantee |
| --- | --- | --- | --- |
| A* with strong admissible heuristic | optimal path | `O(M_A(C_h + log M_A))`, often near-linear if `M_A` is small | optimal |
| A* with `h = 0` | optimal path | Dijkstra-like, often `O(b^d)` or volume growth | optimal |
| Greedy feasibility search | any path | can approach `O(d)` when guidance is good | not optimal |
| Pure local greedy | path hypothesis | can approach `O(L_g b C_local)` when it succeeds | not complete, not optimal |
| PAPR after greedy path | improve existing path | parallel repair time near `max T_{i,j} + merge` under ideal parallelism | monotone if repairs are accepted only when no worse |

The research hypothesis is therefore:

```text
On long-path problems where optimal convergence is expensive, a cheap feasibility-first search plus massively parallel repair can produce good paths faster in wall-clock time than a single optimal global search.
```

This hypothesis must be tested against A*, Dijkstra, weighted A*, and adversarial maps.

## 11. Parallel Complexity Model

Let:

- `q` be the number of initial feasible paths in a multi-start ensemble.
- `I` be the set of repair intervals.
- `T_{i,j}` be the time to solve repair `(i, j)`.
- `p` be the number of workers.
- `M(I)` be merge time.

Sequential repair time is:

```text
T_seq = sum_{(i,j) in I} T_{i,j} + M(I)
```

Ideal infinite-worker time is:

```text
T_inf = max_{(i,j) in I} T_{i,j} + M(I)
```

With `p` workers, a lower bound is:

```text
T_p >= max(max T_{i,j}, (sum T_{i,j}) / p) + M(I)
```

The algorithm is attractive when:

```text
max T_{i,j} << T_global
```

and:

```text
M(I) << max T_{i,j}
```

or at least:

```text
M(I) << T_p
```

where `T_global` is the time for a full shortest-path solve.

### 11.1 Interval Count

Let `L` be the current path length.

If every interval up to maximum width `w_max` is generated:

```text
I = {(i, j) : 0 <= i < j <= L, j - i <= w_max}
```

then:

```text
|I| = O(L w_max)
```

If only dyadic or multiscale widths are generated:

```text
j - i in {1, 2, 4, 8, ..., w_max}
```

then:

```text
|I| = O(L log w_max)
```

If all endpoint pairs are generated:

```text
|I| = O(L^2)
```

The likely practical regime is:

```text
O(L log w_max) <= |I| <= O(L w_max)
```

because this exposes many repair tasks without immediately becoming quadratic.

### 11.2 Local Repair Cost

Suppose repair is restricted to a local corridor around the interval. Let:

- `D` be the geometric dimension of the state space.
- `w` be the interval length.
- `r` be the local corridor radius.

For grid-like spaces, a rough local-state count is:

```text
B(w, r, D) = O(w r^{D-1})
```

This expresses the idea that a local corridor has length `w` and cross-sectional volume roughly `r^{D-1}`.

If a repair uses Dijkstra or A* inside this local subgraph, a rough bound is:

```text
T_repair(w, r, D) = O(B(w, r, D) log B(w, r, D))
```

This is the main order-of-magnitude advantage sought by PAPR:

```text
local corridor volume << full search volume
```

### 11.3 Exact-Solver Envelope

For a given machine, graph family, and implementation, define an empirical exact-solver envelope:

```text
E(tau) = largest repair subproblem class solved exactly within time tau
```

This envelope may be measured by:

- maximum explored nodes,
- maximum local corridor volume,
- maximum interval width,
- maximum branching-depth product,
- memory footprint.

The operational rule is:

```text
If repair(i, j) in E(tau), solve it exactly.
If repair(i, j) not in E(tau), defer it, approximate it, or split it.
```

This gives the algorithm a scientific tuning target. Instead of asking whether global A* is affordable, ask:

```text
Which local exact repairs are affordable in parallel?
```

Then PAPR repeatedly compresses the path using the largest exact repairs that fit the envelope.

If the time constraint is relaxed, `E(tau)` grows. In the limit where `E(tau)` contains the full `(s, t)` problem, the method reduces to an exact global shortest-path solve and can certify optimality.

### 11.4 One Epoch Work

For a single current path, bounded-window repair has total work:

```text
W_epoch = sum_{(i,j) in I} T_{i,j}
```

If intervals have maximum width `w_max` and all local repairs are bounded by `B_max`, then:

```text
W_epoch = O(|I| B_max log B_max)
```

For all bounded windows:

```text
W_epoch = O(L w_max B_max log B_max)
```

For multiscale windows:

```text
W_epoch = O(L log(w_max) B_max log B_max)
```

This may be more total work than one global A* search. The intended win is wall-clock time under parallelism, not necessarily total CPU work.

### 11.5 One Epoch Wall-Clock Time

With enough workers, the idealized epoch time is:

```text
T_epoch_inf = O(max_{(i,j) in I} T_{i,j} + |I| log |I|)
```

where `|I| log |I|` is the sequential weighted-interval merge cost.

With `p` workers, a realistic lower-bound model is:

```text
T_epoch_p >= max(max T_{i,j}, W_epoch / p) + M(I)
```

A coarse achievable scheduling model is:

```text
T_epoch_p = O(W_epoch / p + max T_{i,j} + M(I))
```

assuming repair tasks are numerous enough to keep workers busy.

Therefore PAPR becomes attractive when:

```text
W_epoch / p + max T_{i,j} + M(I) < T_global
```

where `T_global` is the time needed for a single global exact solve or for A* to converge.

### 11.6 Multi-Start Ensemble Cost

Let:

- `q` be the number of first-shot greedy searches.
- `T_init,r` be the time for initial search `r`.
- `T_repair,r` be the repair time for path `r`.

Sequential time is:

```text
T_multi_seq = sum_{r=1}^{q} (T_init,r + T_repair,r)
```

With enough workers and independent candidates:

```text
T_multi_inf = max_r (T_init,r + T_repair,r)
```

plus a final minimum-cost selection:

```text
O(q)
```

With limited workers, the useful model is:

```text
T_multi_p = O((sum_r T_init,r + sum_r W_epoch,r) / p + max task time + merge costs)
```

The point is that multi-start adds a second layer of parallelism:

```text
parallel paths
+ parallel repairs within each path
```

### 11.7 Probability Of A Good Initial Corridor

Suppose a randomized or diversified first-shot search has probability `p_alpha` of producing a path whose repaired result reaches quality threshold `alpha`, for example:

```text
C(P_repaired) <= alpha C(P*)
```

where `P*` is globally optimal and `alpha >= 1`.

If `q` runs are independent, the probability that at least one candidate reaches this threshold is:

```text
Pr(success with q starts) = 1 - (1 - p_alpha)^q
```

This gives a simple analytic reason to use 2 or 3 first-shot searches:

```text
q = 1: p_alpha
q = 2: 1 - (1 - p_alpha)^2
q = 3: 1 - (1 - p_alpha)^3
```

Example:

If one greedy run has a `30%` chance of entering a good repairable corridor:

```text
q = 1: 0.30
q = 2: 0.51
q = 3: 0.657
```

The assumption of independence is strong. In practice, starts may be correlated, so the algorithm should deliberately diversify settings.

### 11.8 Order-Of-Magnitude Comparison

Consider a long path of length `d` in a 2D grid.

Unguided exact search behaves like radius expansion:

```text
T_no_heuristic = O(d^2)
```

in open 2D geometry, and can be closer to:

```text
O(b^d)
```

in general graph structure.

The path itself has only:

```text
O(d)
```

vertices.

If PAPR obtains a first path of length:

```text
L_g = beta d
```

for suboptimality factor `beta >= 1`, then multiscale interval generation gives approximately:

```text
|I| = O(beta d log w_max)
```

If local repair corridors have bounded effective size:

```text
B_max << d^2
```

then an idealized parallel epoch costs:

```text
T_epoch_inf = O(B_max log B_max + beta d log(w_max) log(beta d log w_max))
```

The merge term still grows with path length, but the expensive graph search term depends on local corridor size rather than the full radius-`d` search volume.

This suggests the core scaling hypothesis:

```text
For long paths with locally repairable errors, PAPR shifts the hard part from global volume search to many local corridor searches.
```

That shift is useful only if the local repairs are truly local and the merge does not dominate.

### 11.9 Failure Regimes

The analytic model predicts several failure regimes:

- `B_max` approaches full graph size, so every repair becomes a global search.
- `max T_{i,j}` dominates because one interval is much harder than the rest.
- `|I| log |I|` merge cost dominates small repair tasks.
- Greedy starts are highly correlated, so multi-start does not improve corridor diversity.
- The best path requires leaving every local corridor.
- The graph is small enough that classical A* already solves it faster.

These are not edge cases to hide. They are the first cases the experiments should measure.

## 12. Analytic Summary

The algorithm can be summarized by four mathematical operators:

```text
InitialPathDistribution: produces P_1, ..., P_q
IntervalGenerator: maps P to I(P)
RepairOperator: maps (P, i, j) to Q_{i,j}
MergeOperator: selects compatible repairs maximizing gain
```

The strongest current guarantees are:

- validity preservation,
- monotone non-increasing cost under no-worse repairs,
- optimal merge among proposed compatible repairs,
- local optimality when no interval in the chosen family has positive gain,
- bounded exact optimality inside the measured exact-solver envelope,
- global optimality only when the interval family and repair domain include a globally sufficient repair.

The useful order-of-magnitude claim is:

```text
PAPR may replace one large convergence problem with many smaller repair problems whose wall-clock time can be reduced by parallelism.
```

The progressive-compression view is:

```text
With a tight time budget:
    exact repair only small affordable subproblems.

With a larger time budget:
    exact repair broader subproblems.

With no practical time budget:
    exact repair eventually includes the full s-to-t problem.
```

At that final point, PAPR is no longer merely a local repair heuristic. It has reduced to exact shortest-path search with the current path as an incumbent upper bound.

The main unproven assumption is:

```text
good improvements are often discoverable in local subgraphs around a rough initial path.
```

That assumption is exactly what the benchmark suite must test.

See [domain-estimates.md](domain-estimates.md) for order-of-magnitude estimates on the 15-puzzle and Rubik's Cube. Those domains suggest that freezing or preserving variables can reduce brute state volume by many orders of magnitude, but can also block globally shortest solutions when legal moves are highly coupled.

See [algorithm-math-estimates.md](algorithm-math-estimates.md) for a direct shortcut-model analysis of expected PAPR gain, local optimality, and parallel epoch cost.

## 13. Hypotheses

The project should treat the following as falsifiable hypotheses, not beliefs.

### H1: First-Solution Advantage

Greedy best-first search or weighted A* can produce a feasible initial path faster than exact global search on large pathfinding instances.

Failure mode:

The heuristic is misleading, causing the fast phase to explore many bad states.

### H2: Local Repair Efficiency

Most useful path improvements can be found by repair searches in local neighborhoods around the current path.

Failure mode:

The best improvement requires leaving the local corridor, so local repair stagnates.

### H3: Massive Parallelism Compensates For Redundant Work

Even if the total CPU work is larger than a single global search, wall-clock time improves when many repairs are evaluated concurrently.

Failure mode:

Repair tasks are too large, too imbalanced, or too redundant.

### H4: Multiscale Intervals Reduce Anchor Bias

Sliding and multiscale intervals produce better final paths than fixed equal partitioning because they allow bad intermediate anchors to disappear.

Failure mode:

The initial path is so structurally wrong that all local intervals preserve the wrong corridor.

### H5: Weighted Merge Improves Batch Quality

Selecting repairs by weighted interval scheduling produces better batches than greedy acceptance by discovery time or local gain alone.

Failure mode:

The merge objective ignores second-order interactions, where a smaller immediate gain enables larger future gains.

### H6: PAPR Is Best Framed As Anytime, Not Always-Optimal

The algorithm's strongest practical form is:

```text
quick feasible path now
better path after each repair batch
optional optimal certificate later
```

Failure mode:

If exact optimality is required immediately, classical A*, Dijkstra, or specialized shortest-path methods may dominate.

## 14. Possible Theoretical Results To Seek

### 14.1 Monotone Convergence

If all selected repairs are strictly improving and the graph is finite with positive edge costs, the algorithm cannot strictly improve forever among simple paths.

Reason:

There are finitely many simple paths in a finite graph. Strict improvement moves to a different lower-cost simple path.

Careful point:

With zero-cost edges or non-simple paths, the argument needs cycle removal or a canonical simple-path representation.

### 14.2 Approximation Under Corridor Assumptions

Assume there exists a globally optimal path `P*` contained inside a radius-`r` corridor around the current path `P`. If the interval family includes `(0, L)` and the repair subgraph includes that corridor, exact repair can recover `P*`.

This is true but not enough for practical speed. A stronger result would characterize when smaller intervals can recover the same improvement.

### 14.3 Improvement Density

Define the best interval gain density:

```text
d(i, j) = g(i, j) / (j - i)
```

A possible research direction is to show that certain interval schedules capture a guaranteed fraction of available shortcut gain under assumptions about obstacle geometry or cost smoothness.

This is currently speculative.

### 14.4 Parallel Work Bound

For bounded window size `w_max`, the number of intervals is:

```text
|I| = O(L w_max)
```

If local repair cost is bounded by `B(w_max, r)`, then total work is:

```text
O(L w_max B(w_max, r))
```

and ideal wall-clock repair time is:

```text
O(B(w_max, r) + L w_max log(L w_max))
```

where the second term is merge overhead. In practice, parallel sorting or bucketed interval schedules may reduce the merge bottleneck.

## 15. Experimental Design

### Graph Classes

Test at least:

- Open grids with sparse obstacles.
- Maze grids with narrow corridors.
- Weighted terrain maps.
- Random geometric graphs.
- Adversarial graphs where greedy paths pass through bad anchors.
- Dynamic graphs where the existing path must be repaired after edge-cost changes.

### Baselines

Compare against:

- Dijkstra.
- A*.
- Weighted A*.
- Greedy best-first search.
- Fixed split repair.
- Sliding-window repair.
- Multiscale PAPR.
- PAPR with optional full final repair.

### Metrics

Record:

- Time to first valid path.
- Path cost after each repair batch.
- Final path cost.
- Optimal path cost when known.
- Final-to-optimal ratio.
- Number of repair tasks.
- Total CPU work.
- Wall-clock repair time.
- Merge time.
- Worker utilization.
- Distribution of repair gains.
- Fraction of proposed repairs selected by merge.

### Critical Tests

The first implementation should deliberately include cases where PAPR fails:

- Fixed anchors block the optimum.
- Local corridors hide the optimum.
- Many repair intervals produce no gain.
- One huge segment dominates wall-clock time.
- Weighted merge selects high immediate gain but slows later convergence.

These failures are useful because they define the real algorithmic boundary.

## 16. Proposed Algorithm Names

Possible names:

- Parallel Anchored Path Repair (PAPR).
- Massively Parallel Path Repair (MPPR).
- Parallel Shortcut Repair (PSR).
- Anytime Parallel Path Repair (APPR).

Recommended working name:

```text
Parallel Anchored Path Repair
```

It is specific enough to describe the core mechanism and cautious enough not to overclaim optimality.

## 17. Main Claim To Defend

The defensible claim is:

```text
PAPR is an anytime path finding framework that exposes large amounts of parallel repair work after a fast initial feasible path, while preserving validity and monotone non-increasing cost under exact or accepted no-worse repairs.
```

The claim to avoid is:

```text
PAPR is a new globally optimal shortest-path algorithm.
```

That stronger statement is false unless the algorithm eventually includes a globally sufficient repair interval or another optimality certificate.

## 18. Research Roadmap

### Step 1: Correctness Harness

Implement graph path validation, path cost, Dijkstra, A*, greedy best-first search, interval repair, and weighted interval merge.

### Step 2: Fixed Split Baseline

Test the original `4 x 25` intuition.

Expected outcome:

Valid monotone improvement but visible anchor bias.

### Step 3: Sliding And Multiscale Repair

Generate many intervals and select compatible repairs by weighted interval scheduling.

Expected outcome:

Better improvement than fixed split, more parallelism, more merge complexity.

### Step 4: Locality Experiments

Restrict repair searches to path corridors of radius `r`.

Expected outcome:

Large wall-clock savings when the current path is near good alternatives; stagnation when it is not.

### Step 5: Optional Optimal Certificate

Use the improved path cost as an upper bound for a final A* or branch-and-bound style global proof.

Expected outcome:

The algorithm becomes a practical anytime pipeline:

```text
feasible -> improved -> certified optimal if time allows
```

## 19. Conclusion

The simple fixed-split idea is mathematically valid but too anchored. The stronger research direction is a batch repair framework:

```text
many candidate intervals
+ parallel endpoint-constrained repair
+ weighted compatible merge
+ repeated multiscale refinement
```

This gives the idea a clearer mathematical structure and a path toward massive parallelism. The central open question is empirical and theoretical:

```text
Can enough useful local repair work be found cheaply enough to beat or complement classical global search in wall-clock time?
```

That question is precise, testable, and suitable for a serious paper.
