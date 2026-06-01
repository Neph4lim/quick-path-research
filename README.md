# Quick Path Research

This repository studies a two-phase path finding idea:

1. Find any valid path quickly with a greedy search.
2. Improve that path by solving many shorter subproblems in parallel.

The current focus is mathematical: define the algorithm precisely, prove what can and cannot be guaranteed, and design experiments that can falsify weak assumptions before implementation choices become expensive.

## Core Question

Given a graph `G = (V, E)` with non-negative edge costs, start `s`, and goal `t`, can a fast greedy path be used as a scaffold for parallel local shortest-path improvements?

The proposed method starts with a path:

```text
P = (v_0 = s, v_1, ..., v_L = t)
```

Then it splits the path into anchored segments:

```text
(v_0, ..., v_k), (v_k, ..., v_2k), ...
```

For each pair of segment anchors, it independently computes a better path between the same endpoints. Concatenating the improved segments gives a new valid path.

## Initial Findings

- The segment improvement phase is valid: replacing a subpath by a shortest path between the same endpoints preserves connectivity.
- If each segment solver is exact, the total path cost cannot increase.
- The method is not guaranteed to find the global optimum unless the segment boundaries eventually allow global rerouting.
- Segment boundaries are the key mathematical weakness: fixing anchors can prevent the algorithm from discovering a path that avoids those anchors.

See [docs/mathematical-study.md](docs/mathematical-study.md) for the formal model and proof sketches.

The current paper-style draft is [docs/parallel-repair-paper.md](docs/parallel-repair-paper.md).

Domain-specific order-of-magnitude estimates are in [docs/domain-estimates.md](docs/domain-estimates.md).

Direct mathematical estimates of the proposed interval-repair algorithm are in [docs/algorithm-math-estimates.md](docs/algorithm-math-estimates.md).

Concrete topology examples and edge-case graph families are in [docs/example-graph-families.md](docs/example-graph-families.md).

Step-by-step compression examples with concrete greedy paths, optimal paths, and
local repair outcomes are in [docs/worked-compression-examples.md](docs/worked-compression-examples.md).

The first benchmark environment and implementation plan are in [docs/first-implementation-plan.md](docs/first-implementation-plan.md).

## Current Status

The repository contains two runnable implementations:

- A dependency-light Python prototype for hand-checkable graph examples.
- A Rust workspace with MovingAI parsing, grid search, PAPR repair logic, and a benchmark CLI.

The code is still research-stage. The strongest current claim is not that PAPR
beats classical shortest-path search generally, but that anchored repair is a
well-defined transformation whose benefits and failure modes can be measured.

## Repository Layout

```text
crates/
  qp-core/   Rust MovingAI parsing, grid search, and PAPR repair library.
  qp-bench/  Rust benchmark CLI for MovingAI/GPPC scenarios.
docs/
  algorithm-math-estimates.md  Direct shortcut-model estimates for PAPR gain and parallel cost.
  domain-estimates.md  N-puzzle and Rubik's Cube estimates for variable blocking and local repair.
  example-graph-families.md  Concrete graph shapes for friendly, adversarial, and real-case tests.
  first-implementation-plan.md  Framework choice and first benchmark harness plan.
  mathematical-study.md  Formal model, guarantees, risks, and variants.
  parallel-repair-paper.md  Paper-style draft for Parallel Anchored Path Repair.
  research-plan.md       Testable hypotheses and experiment design.
  worked-compression-examples.md  Hand-checkable PAPR compression examples.
```

## Benchmark Data

Downloaded benchmark data is intentionally not tracked in git. For MovingAI/GPPC
experiments, download or unpack maps and scenarios locally, then pass those
directories to `qp-bench` with `--maps` and `--scens`.

## Runnable Checks

Current runnable checks:

```text
PYTHONPATH=src python3 -m unittest discover -s tests
PYTHONPATH=src python3 -m quick_path.bench --widths 2 3 6
PYTHONPATH=src python3 -m quick_path.bench_greedy_repairs --widths 4 6 8 10 12 16
cargo test
cargo run --release -p qp-bench -- movingai --maps <maps_dir> --scens <scens_dir> --widths 256 --corridor-radius 4 --candidate-stride 128 --papr-epochs 2 --scenario-limit 1000 --threads 8 --ida-max-expanded 200000 --out results.csv
```

The Rust benchmark records A*, greedy best-first, external JPS, bounded IDA*,
and threaded PAPR. JPS is marked unsupported on rows where the external crate's
movement model produces a path cheaper than the A* cost under the MovingAI grid
semantics.
