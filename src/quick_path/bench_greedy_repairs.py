from __future__ import annotations

import argparse

from quick_path.grid import GridCase, manhattan_heuristic, weighted_gate_suite
from quick_path.papr import papr_epoch, repair_candidates, repair_stats_by_width
from quick_path.shortest_path import astar, dijkstra, greedy_best_first


def run_case(case: GridCase, widths: list[int]) -> None:
    heuristic = manhattan_heuristic(case.positions)
    greedy = greedy_best_first(case.graph, case.start, case.goal, heuristic)
    optimal = dijkstra(case.graph, case.start, case.goal)
    astar_result = astar(case.graph, case.start, case.goal, heuristic)
    repairs = repair_candidates(case.graph, greedy.path, widths)
    epoch = papr_epoch(case.graph, greedy.path, widths)
    width_stats = repair_stats_by_width(repairs)
    max_raw_gain = max((stats.raw_gain for stats in width_stats), default=0.0)
    max_repair_expanded = max((repair.expanded for repair in repairs), default=0)

    print(f"\nCASE {case.name}")
    print(f"nodes={len(case.graph.adj)} edges={case.graph.edge_count()}")
    print(
        "costs "
        f"greedy={greedy.cost:g} "
        f"papr={epoch.cost:g} "
        f"dijkstra={optimal.cost:g} "
        f"astar={astar_result.cost:g}"
    )
    print(
        "expanded "
        f"greedy={greedy.expanded} "
        f"papr_repairs_total={epoch.expanded} "
        f"papr_parallel_estimate={max_repair_expanded} "
        f"dijkstra={optimal.expanded} "
        f"astar={astar_result.expanded}"
    )
    print(
        "repairs "
        f"tested={epoch.repairs_tested} "
        f"positive={epoch.positive_repairs} "
        f"selected={len(epoch.selected_repairs)} "
        f"raw_gain={epoch.raw_gain:g} "
        f"selected_gain={epoch.selected_gain:g}"
    )
    print(f"greedy_path_len={len(greedy.path) - 1} final_path_len={len(epoch.path) - 1}")
    if epoch.selected_repairs:
        selected = ", ".join(
            f"{repair.start_index}->{repair.end_index} w={repair.width} gain={repair.gain:g}"
            for repair in epoch.selected_repairs
        )
        print(f"selected {selected}")
    print("width  tested  positive  p_w    mean_gain  raw_gain  total_exp  max_exp  gain")
    for stats in width_stats:
        density = stats.positive / stats.tested if stats.tested else 0.0
        print(
            f"{stats.width:>5}  "
            f"{stats.tested:>6}  "
            f"{stats.positive:>8}  "
            f"{density:>4.2f}  "
            f"{stats.mean_positive_gain:>9.2f}  "
            f"{stats.raw_gain:>8.2f}  "
            f"{stats.expanded:>8}  "
            f"{stats.max_expanded:>7}  "
            f"{_bar(stats.raw_gain, max_raw_gain)}"
        )


def _bar(value: float, max_value: float) -> str:
    if max_value <= 0:
        return ""
    width = round((value / max_value) * 32)
    return "#" * width


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--widths", nargs="+", type=int, default=[4, 6, 8, 10, 12, 16])
    args = parser.parse_args()
    for case in weighted_gate_suite():
        run_case(case, args.widths)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
