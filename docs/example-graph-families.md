# Example Graph Families For PAPR

## Purpose

This note defines concrete graph shapes for testing Parallel Anchored Path Repair
(PAPR). The goal is not to make attractive examples. The goal is to create graph
families that expose different mathematical cases:

- many useful local repairs,
- no useful local repairs,
- repairs that overlap,
- repairs blocked by fixed anchors,
- misleading greedy paths,
- real spatial path-planning structure,
- cases where only large windows work.

For hand-checkable edge lists with greedy paths, optimal paths, and repair
passes, see [worked-compression-examples.md](worked-compression-examples.md).

Each family should be tested with the same scientific loop:

```text
hypothesis -> graph construction -> baseline comparison -> failure analysis -> revision
```

## Notation

Use:

```text
s = start
t = target
P = initial path returned by greedy or another fast method
w = repair window length along P
g(i,j) = local gain from exactly repairing interval (i,j)
```

ASCII edges are undirected unless marked otherwise. Edge labels are costs.
Unlabeled edges have cost `1`.

## 1. Chain With Local Shortcuts

### Shape

```text
s--a--b--c--d--e--f--g--h--t
|     \     \     \     \     |
+------x-----y-----z-----q----+
```

### Construction

The initial path is the top chain:

```text
P = s,a,b,c,d,e,f,g,h,t
```

Add shortcut edges or shortcut subpaths that skip 2 to 4 chain edges.

Example:

```text
s -> x -> c      cost 2 instead of 3
c -> y -> f      cost 2 instead of 3
f -> z -> t      cost 2 instead of 4
```

### Hypothesis

PAPR should work well. Positive repair density is high for small and medium
windows.

### What It Tests

This is the friendly case:

```text
gain ~= many positive repairs * moderate selected gain
time ~= largest tested local repair
```

### Failure Signal

If PAPR does not improve this graph, the implementation or merge logic is likely
wrong.

## 2. Clean Ladder Graph

### Shape

```text
s--a--b--c--d--e--t
|  |  |  |  |  |  |
p--q--r--u--v--w--x
```

### Construction

The top rail is the greedy path. The bottom rail is slightly shorter in some
regions but requires vertical transitions.

Use costs such as:

```text
top horizontal edges:    1.0
bottom horizontal edges: 0.7
vertical edges:          0.4
```

### Hypothesis

Medium windows should repair better than very small windows. A 1-step or 2-step
repair may not pay for entering and leaving the lower rail, but a 4-step or
6-step repair can.

### What It Tests

This tests the claim:

```text
larger affordable windows can reveal gain invisible to smaller windows
```

### Failure Signal

If small-to-large commitment is used, early small repairs may produce little
gain and leave the path worse than a same-epoch multiscale selection.

## 3. Diamond Parallel Routes

### Shape

```text
        a---b---c
       /         \
s ----           ---- t
       \         /
        x---y---z
```

### Construction

Give the upper route fewer edges but higher cost:

```text
s-a-b-c-t = 4 edges, total cost 8
s-x-y-z-t = 4 edges, total cost 4
```

If greedy uses geometric distance or hop count badly, it may choose the upper
route.

### Hypothesis

PAPR can fix the path only if the repair interval spans from a node before the
route choice to a node after the route rejoins.

### What It Tests

This tests route-choice repair:

```text
small windows inside the bad branch cannot escape the branch
larger windows across the diamond can switch branches
```

### Failure Signal

If `w_max` is smaller than the bad branch length, the path remains locally
optimal but globally poor.

## 4. Anchor Trap Corridor

### Shape

```text
s--a--b--c--d--e--f--t
      |           |
      x--y--z--q--r
```

### Construction

The greedy path goes through:

```text
s,a,b,c,d,e,f,t
```

The optimal path is:

```text
s,a,b,x,y,z,q,r,f,t
```

or the reverse: the greedy path enters a long corridor through anchors that the
optimal path avoids.

### Hypothesis

Fixed equal segments can fail if an anchor lies inside the bad corridor. Sliding
windows and randomized anchors should do better.

### What It Tests

This is the fixed-anchor weakness:

```text
repair can only optimize paths that still pass through selected anchors
```

### Failure Signal

If every accepted repair preserves a bad anchor, final cost stays above optimal
even after many epochs.

## 5. Cul-De-Sac Greedy Trap

### Shape

```text
s--a--b--c--d
         \   \
          \   dead
           \
            x--y--z--t
```

### Construction

Place nodes so `d` looks closer to `t` geometrically, but the only cheap route to
`t` branches earlier through `x`.

### Hypothesis

Greedy best-first search may produce a path with an avoidable detour. PAPR can
remove it if the repair window includes the branch point and the rejoin point.

### What It Tests

This models robotics and game navigation where a goal-facing corridor is a dead
end or expensive near the end.

### Failure Signal

If positive repair density is concentrated only at large `w`, small-window PAPR
will waste work proving local optimality around the wrong corridor.

## 6. Sparse Nonlocal Bridge

### Shape

```text
s--a--b--c--d--e--f--g--h--i--t
|                             |
+-------------bridge----------+
```

### Construction

Only one very large shortcut exists:

```text
s -> bridge -> t
```

or:

```text
a -> bridge -> i
```

### Hypothesis

PAPR fails unless the maximum repair window reaches the bridge endpoints.

### What It Tests

This is the low-density, large-window case:

```text
p_w ~= 0 for small w
p_w > 0 only for large w
```

### Failure Signal

Many local repair calls return zero gain. This means the bottleneck is not merge
quality; it is that affordable windows are too small.

## 7. Dense Overlapping Shortcut Field

### Shape

```text
s--1--2--3--4--5--6--7--8--9--t
 \____/ \____/ \____/ \____/
 \_______/ \_______/ \_______/
```

### Construction

Add many overlapping shortcuts:

```text
0 -> 2
1 -> 3
2 -> 4
0 -> 4
1 -> 5
2 -> 6
...
```

Each shortcut has positive gain.

### Hypothesis

Raw positive repair count is high, but selected repair count is limited by
overlap. Weighted interval scheduling should choose fewer, higher-gain windows.

### What It Tests

This isolates selected gain:

```text
raw gain can be large
selected gain is bounded by compatibility
```

### Failure Signal

If the merge selects many small overlapping-looking repairs or misses dominant
longer repairs, the interval scheduler is wrong.

## 8. Weighted Toll Road

### Shape

```text
        fast-looking toll road
      a----b----c----d
     /                \
s---                  ---t
     \                /
      x----y----z----q
          cheap road
```

### Construction

Top route has low geometric distance but high edge weights. Bottom route has
more geometry or more hops but lower cost.

Example:

```text
top edges:    cost 5 each
bottom edges: cost 1 each
```

### Hypothesis

Greedy geometric search performs poorly. A cost-aware exact repair should switch
to the cheap road if the window covers both split and rejoin.

### What It Tests

This models real routing with tolls, traffic, terrain cost, or energy cost.

### Failure Signal

If the heuristic dominates edge cost too strongly, initial paths are poor and
local repair must do almost all the work.

## 9. Grid With Obstacle Wall And Gate

### Shape

```text
s . . . # . . . t
. . . . # . . . .
. . . . # . . . .
. . . . G . . . .
. . . . # . . . .
```

`#` is blocked, `G` is the only gate.

### Construction

Use a 2D grid with 4-neighbor or 8-neighbor movement. Put start and target on
opposite sides of an obstacle wall.

### Hypothesis

If the initial path crosses the gate inefficiently, local repairs near the gate
help. If the path goes to the wrong side of a large wall, only broad repairs can
change the route.

### What It Tests

This is the simplest real spatial benchmark for pathfinding.

### Failure Signal

If exact local repair expands almost the same region as global A*, local repair
does not buy much.

## 10. Random Geometric Roadmap

### Shape

```text
points in 2D
connect points within radius r
edge cost = Euclidean distance or weighted terrain distance
```

### Construction

Sample `n` points. Connect each pair within radius `r`. Optionally add blocked
regions or terrain multipliers.

### Hypothesis

PAPR should work when the greedy path is mostly spatially close to the optimum
and contains many locally repairable bends.

### What It Tests

This models robotics roadmaps, sampling-based planning, and navigation meshes.

### Failure Signal

If the greedy path is in the wrong homotopy class around obstacles, local repair
may not escape without large windows.

## 11. Hub And Spoke Graph

### Shape

```text
      a     b
       \   /
s--x----H----y--t
       /   \
      c     d
```

### Construction

Most routes pass through a hub `H`. Some spoke combinations are cheap; others
are expensive.

### Hypothesis

Local repairs around the hub may have high positive density, but many candidate
repairs conflict because they all want to use the same central region.

### What It Tests

This models transit networks, packet routing, and road intersections.

### Failure Signal

Congestion-like structure can make many local improvements look independent
when they are not independent in a capacity-constrained extension of the problem.

## 12. Hierarchical Shortcut Graph

### Shape

```text
level 0: s--1--2--3--4--5--6--7--8--t
level 1: s-----2-----4-----6-----8-----t
level 2: s-----------4-----------8-----t
level 3: s-----------------------------t
```

### Construction

Add shortcuts at multiple scales. Larger shortcuts have better gain but cost
more to discover.

### Hypothesis

The best strategy is multiscale:

```text
test all affordable scales in one epoch
select compatible highest-gain repairs
repeat
```

### What It Tests

This directly tests your merge-sort-like idea.

### Failure Signal

Strictly applying every 3-step repair before testing 4-step or 8-step repairs
can lock in a worse sequence of anchors than same-epoch multiscale selection.

## Recommended Minimal Test Set

Start with these six:

```text
1. Chain With Local Shortcuts        friendly positive-density case
2. Clean Ladder Graph                larger-window benefit
3. Anchor Trap Corridor              fixed-anchor failure
4. Sparse Nonlocal Bridge            low-density small-window failure
5. Dense Overlapping Shortcut Field  merge/selectivity test
6. Grid With Obstacle Wall And Gate  real spatial case
```

Together they test the core claim:

```text
gain depends on positive repair density and selected gain;
time depends on the largest affordable local exact repair.
```

## Experimental Measurements Per Graph

For each graph family, record:

```text
initial_cost
optimal_cost
final_cost
final_cost / optimal_cost
p_w for each tested width
mean positive gain mu_w
selected fraction s_w
repair time T_w
number of repair calls
parallel epoch estimate
total CPU work estimate
```

The important diagnostic table is:

```text
width w | tested intervals | positive intervals | p_w | mean gain | selected repairs | selected gain | T_w
```

This table tells whether a failure came from:

```text
no local repairs exist
repairs exist but are too small
repairs exist but overlap too much
repair windows are too expensive
anchors prevent the needed reroute
```
