# First Implementation Plan

## Framework Choice

Use a small pure-Python benchmark harness first.

Do not start with NetworkX, a game engine, a robotics stack, or a parallel
runtime. Those are useful later, but they hide the quantities we need to measure
first:

```text
p_w      = fraction of intervals with positive repair
mu_w     = mean positive gain
s_w      = fraction of positive repairs selected by merge
T_w      = exact local repair cost
G_epoch  = selected gain after compatibility filtering
```

The first implementation should make these values visible on tiny graphs before
optimizing performance.

## Environment

Recommended first environment:

```text
language: Python
version: Python 3.11+ preferred, Python 3.9 currently works for the harness
dependencies: none for the first pass
tests: stdlib unittest
output: CSV rows
```

Reason:

- Small hand-checkable graphs are more important than scale at this stage.
- Dijkstra, A*, greedy search, and weighted interval scheduling are easy to
  inspect in plain Python.
- Zero dependencies keeps the benchmark runnable in a restricted environment.
- Later we can add NetworkX only as a cross-check, not as the core source of
  truth.

## Current First Implementation

The first harness is:

```text
src/quick_path/graph.py          weighted undirected graph and path cost
src/quick_path/shortest_path.py  Dijkstra, A*, greedy best-first
src/quick_path/papr.py           one PAPR epoch and weighted interval merge
src/quick_path/examples.py       concrete edge-case graphs
src/quick_path/bench.py          CSV benchmark runner
tests/test_papr_examples.py      hand-checkable regression tests
```

Run tests:

```text
PYTHONPATH=src python3 -m unittest discover -s tests
```

Run the first benchmark:

```text
PYTHONPATH=src python3 -m quick_path.bench --widths 2 3 6
```

## What The First Implementation Should Do

The first version should implement only one epoch:

```text
given graph G and initial path P:
  for each repair width w:
    test every interval (i, i+w) on P
    solve exact shortest path between P[i] and P[i+w]
    compute gain
  select compatible positive repairs by weighted interval scheduling
  apply selected repairs
  emit metrics
```

Do not implement multiprocessing yet. The mathematical parallel time estimate is
enough for this phase:

```text
T_epoch ~= max_w T_w + merge_time
```

Actual parallel execution comes after the local measurements show that useful
repairs exist.

## First Benchmark Cases

Start with the worked examples:

```text
local_shortcuts        small windows eventually succeed
large_window_only      small windows fail; full interval succeeds
multiscale_shortcut    multiscale beats small-only in one epoch
fixed_anchor_failure   fixed anchors miss optimum
overlapping_repairs    raw positive repairs exceed selected compatible gain
```

These cases directly test the theory:

```text
gain depends on positive repair density and selected gain;
time depends on the largest affordable local exact repair.
```

## What Not To Build First

Avoid these in the first implementation:

- Real parallel scheduling.
- Large random graph performance tuning.
- Visualization UI.
- Sophisticated heuristics.
- Bidirectional search.
- Contraction hierarchies or road-network preprocessing.

Those can all be useful later, but they make it harder to falsify the basic
mathematical assumptions.

## Next Implementation Steps

1. Add per-width metrics:

```text
width | tested | positive | p_w | mean_gain | selected | selected_gain | expanded
```

2. Add repeated epochs until no positive selected repair remains.

3. Add fixed-anchor repair as a separate baseline, so the anchor failure example
   is measured directly rather than described indirectly.

4. Add grid graphs with obstacle walls and gates.

5. Add random geometric graphs with deterministic seeds.

6. Only after those pass, add real parallel execution using:

```text
concurrent.futures.ProcessPoolExecutor
```

The first serious performance question should be:

```text
Does max local repair time stay far below global exact search time while selected gain remains nontrivial?
```
