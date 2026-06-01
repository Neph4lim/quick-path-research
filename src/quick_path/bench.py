from __future__ import annotations

import argparse
import csv
import sys

from quick_path.examples import all_examples
from quick_path.papr import papr_epoch
from quick_path.shortest_path import dijkstra


def run(widths: list[int]) -> list[dict[str, str]]:
    rows: list[dict[str, str]] = []
    for case in all_examples():
        graph = case.graph
        initial_cost = graph.path_cost(case.greedy_path)
        optimal = dijkstra(graph, case.greedy_path[0], case.greedy_path[-1])
        epoch = papr_epoch(graph, case.greedy_path, widths)
        rows.append(
            {
                "case": case.name,
                "widths": " ".join(str(width) for width in widths),
                "initial_cost": f"{initial_cost:g}",
                "known_optimal_cost": f"{graph.path_cost(case.optimal_path):g}",
                "dijkstra_cost": f"{optimal.cost:g}",
                "final_cost": f"{epoch.cost:g}",
                "repairs_tested": str(epoch.repairs_tested),
                "positive_repairs": str(epoch.positive_repairs),
                "selected_repairs": str(len(epoch.selected_repairs)),
                "raw_gain": f"{epoch.raw_gain:g}",
                "selected_gain": f"{epoch.selected_gain:g}",
                "expanded": str(epoch.expanded),
                "final_path": ",".join(epoch.path),
            }
        )
    return rows


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--widths", nargs="+", type=int, default=[2, 3])
    args = parser.parse_args(argv)
    rows = run(args.widths)
    writer = csv.DictWriter(sys.stdout, fieldnames=list(rows[0].keys()))
    writer.writeheader()
    writer.writerows(rows)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
