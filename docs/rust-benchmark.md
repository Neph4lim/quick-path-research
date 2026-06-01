# Rust MovingAI Benchmark Harness

## Purpose

This is the first Rust benchmark harness for testing whether PAPR repairs appear
after greedy best-first search on AI/game grid benchmarks.

It targets MovingAI/GPPC-style files:

```text
*.map   octile grid maps
*.scen  scenario rows with start, goal, and known optimal cost
```

## Run

```text
cargo test
```

```text
cargo run -p qp-bench -- movingai \
  --maps <maps_dir> \
  --scens <scens_dir> \
  --algos astar,greedy,papr,jps \
  --widths 8,16,32,64 \
  --corridor-radius 8 \
  --candidate-stride 1 \
  --papr-epochs 1 \
  --scenario-limit 1000 \
  --threads 1 \
  --out results.csv
```

Use unrestricted local repair with:

```text
--corridor-radius none
```

Use 4-neighbor grids with:

```text
--movement 4
```

The default movement is 8-neighbor octile movement with diagonal corner cutting
blocked.

## Current Baselines

Implemented now:

```text
greedy best-first
A*
external grid_pathfinding JPS
bounded IDA*
PAPR after greedy
```

The CLI includes these baseline columns:

```text
jps_time_us
jps_cost
jps_supported
ida_time_us
ida_cost
ida_expanded
ida_supported
```

JPS uses the `grid_pathfinding` crate. If the crate returns a path whose cost is
cheaper than this harness's A* cost for the same MovingAI row, the row is marked
`jps_supported=false` because the movement/corner model is not comparable.

IDA* is bounded by:

```text
--ida-max-expanded <n>
```

Rows that hit the cap before finding the goal are marked `ida_supported=false`.

## CSV Signals

The important PAPR fields are:

```text
papr_final_cost
papr_selected_gain
papr_raw_gain
papr_repairs_tested
papr_positive_repairs
papr_selected_repairs
papr_total_repair_time_us
papr_max_local_repair_time_us
papr_positive_density_by_width
papr_selected_gain_by_width
candidate_stride
final_cost_over_optimal
```

Interpretation:

```text
papr_total_repair_time_us      approximate serial repair work
papr_max_local_repair_time_us  slowest local repair
papr_time_us                   actual threaded PAPR wall time
papr_positive_density_by_width p_w by repair width
papr_selected_gain_by_width    selected compatible gain by width
candidate_stride               start-index spacing for tested intervals
```

Use larger candidate strides to test fewer sliding windows:

```text
--candidate-stride 16
--candidate-stride 32
--candidate-stride 64
```

This is currently the main speed knob.

Current competitive maze profile:

```text
--widths 256
--corridor-radius 4
--candidate-stride 128
--papr-epochs 2
--threads 8
```

On a 25-row long-scenario MovingAI maze subset, this profile was faster than A*
on every row, with average `papr_final_cost / optimal_cost = 1.00054`.

## Scientific Rule

Do not claim a PAPR win unless the row reports:

```text
final_cost_over_optimal
PAPR repair density by width
PAPR selected gain
A* runtime and expansion baseline
JPS baseline only when jps_supported=true
IDA* baseline only when ida_supported=true
```
