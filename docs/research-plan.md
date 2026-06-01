# Research Plan

## Scientific Method

Each iteration should follow this loop:

1. State a hypothesis.
2. Define the graph family and metrics.
3. Run a baseline comparison.
4. Analyze where the hypothesis held or failed.
5. Revise the algorithm or reject the weak assumption.

The main risk is believing the method is globally optimal because it improves paths locally. Every experiment should include counterexamples and baselines.

## Baselines

Compare the proposed method against:

- Dijkstra: optimal, no heuristic.
- A*: optimal if the heuristic is admissible and the implementation is correct.
- Greedy best-first search: fast but not generally optimal.
- Weighted A*: often fast, with bounded or empirical suboptimality depending on configuration.

## Metrics

Record:

- Initial path cost.
- Final refined path cost.
- Optimal path cost.
- Ratio `final_cost / optimal_cost`.
- Number of expanded nodes.
- Time to first solution.
- Time to final refined solution.
- Number of segment solver calls.
- Parallel wall-clock time estimate.
- Total CPU work estimate.

## Graph Families

Use several graph families because one family can hide the weakness of the method.

See [example-graph-families.md](example-graph-families.md) for concrete ASCII
topologies and expected failure modes. The graph families below are the broader
categories; the example catalog turns them into specific test fixtures.

### Grid Maps With Obstacles

Good for visual intuition and path shortcutting.

Variables:

- Width and height.
- Obstacle density.
- Maze-like versus open spaces.
- 4-neighbor versus 8-neighbor movement.
- Uniform versus weighted costs.

### Random Geometric Graphs

Good for robotics-style spatial problems.

Variables:

- Number of points.
- Connection radius.
- Edge cost as Euclidean distance.
- Blocked regions.

### Adversarial Corridor Graphs

Good for falsifying overclaims.

Design graphs where the greedy path reaches the goal but passes through anchors that no optimal path uses.

Expected result:

Anchored refinement improves the greedy path but remains worse than optimal.

### Weighted Trap Graphs

Good for testing cost sensitivity.

Design graphs where geometric distance to goal is misleading because some near-goal route has high cost.

Expected result:

Greedy best-first search performs poorly unless the heuristic includes cost awareness.

## Algorithm Variants To Test

### V1: Fixed Equal Segments

Split the initial path into `m` equal numbers of edges.

Purpose:

Simple baseline for the user's original idea.

### V2: Equal Cost Segments

Split the initial path by accumulated path cost.

Purpose:

Avoid one huge expensive segment and several cheap segments.

### V3: Sliding Windows

Optimize windows of size `w` along the path.

Purpose:

Reduce anchor boundary artifacts.

### V4: Random Anchors

Repeat refinement with random anchor sets.

Purpose:

Explore whether stochastic anchors escape poor fixed boundaries.

### V5: Full Final Repair

After local refinements, optionally run one global optimal solver with an upper bound from the improved path.

Purpose:

Turn the method into a practical anytime solver: quick feasible path first, better path next, proof of optimality if time remains.

## Invariants For Tests

These should be unit-tested before performance experiments:

- Returned paths start at `s`.
- Returned paths end at `t`.
- Every consecutive vertex pair is connected by an edge.
- Path cost is computed consistently.
- Exact segment refinement never increases cost.
- Concatenation does not double-count anchor edges.
- If the whole path is one segment, exact refinement matches the global shortest path.

## Expected Outcomes

The strongest expected outcome is not "this beats A* everywhere." That is unlikely.

The plausible useful outcome is:

- Faster first feasible path than optimal search in many cases.
- Cheap monotone improvement when local segment searches are small.
- Good parallel scaling on maps where segments are spatially localized.
- Clear failure cases where anchors block global rerouting.

## Decision Criteria

Continue the approach if:

- Time to first solution is consistently low.
- Refinement closes a meaningful part of the optimality gap.
- Parallel wall-clock estimates improve over sequential repair.
- Failure cases are detectable or mitigated by sliding windows or full final repair.

Reject or reframe the approach if:

- Segment searches duplicate most of the global search effort.
- Final paths remain poor on common graph families.
- Anchor selection becomes as hard as the original path finding problem.

## First Implementation Milestone

Create a minimal Python benchmark with:

- Graph abstraction.
- Dijkstra.
- A*.
- Greedy best-first search.
- Anchored segment refinement.
- Deterministic grid map generator.
- CSV output for metrics.

Start with correctness tests, then add timing.
