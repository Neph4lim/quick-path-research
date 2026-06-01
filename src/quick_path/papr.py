from __future__ import annotations

from dataclasses import dataclass
from math import isclose

from quick_path.graph import Graph, Node
from quick_path.shortest_path import SearchResult, dijkstra


@dataclass(frozen=True)
class Repair:
    start_index: int
    end_index: int
    old_cost: float
    new_path: list[Node]
    new_cost: float
    expanded: int

    @property
    def gain(self) -> float:
        return self.old_cost - self.new_cost

    @property
    def width(self) -> int:
        return self.end_index - self.start_index


@dataclass(frozen=True)
class EpochResult:
    path: list[Node]
    cost: float
    repairs_tested: int
    positive_repairs: int
    selected_repairs: list[Repair]
    raw_gain: float
    selected_gain: float
    expanded: int


@dataclass(frozen=True)
class WidthStats:
    width: int
    tested: int
    positive: int
    raw_gain: float
    mean_positive_gain: float
    expanded: int
    max_expanded: int


def repair_candidates(graph: Graph, path: list[Node], widths: list[int]) -> list[Repair]:
    repairs: list[Repair] = []
    for width in widths:
        if width <= 0:
            raise ValueError("repair widths must be positive")
        for start in range(0, len(path) - width):
            end = start + width
            old_path = path[start : end + 1]
            old_cost = graph.path_cost(old_path)
            result = dijkstra(graph, path[start], path[end])
            repairs.append(
                Repair(
                    start_index=start,
                    end_index=end,
                    old_cost=old_cost,
                    new_path=result.path,
                    new_cost=result.cost,
                    expanded=result.expanded,
                )
            )
    return repairs


def positive_repairs(repairs: list[Repair], epsilon: float = 1e-9) -> list[Repair]:
    return [repair for repair in repairs if repair.gain > epsilon]


def repair_stats_by_width(repairs: list[Repair]) -> list[WidthStats]:
    widths = sorted({repair.width for repair in repairs})
    stats: list[WidthStats] = []
    for width in widths:
        width_repairs = [repair for repair in repairs if repair.width == width]
        positives = positive_repairs(width_repairs)
        raw_gain = sum(repair.gain for repair in positives)
        mean_gain = raw_gain / len(positives) if positives else 0.0
        stats.append(
            WidthStats(
                width=width,
                tested=len(width_repairs),
                positive=len(positives),
                raw_gain=raw_gain,
                mean_positive_gain=mean_gain,
                expanded=sum(repair.expanded for repair in width_repairs),
                max_expanded=max((repair.expanded for repair in width_repairs), default=0),
            )
        )
    return stats


def select_compatible_repairs(repairs: list[Repair]) -> list[Repair]:
    positives = sorted(positive_repairs(repairs), key=lambda r: (r.end_index, r.start_index))
    if not positives:
        return []

    predecessor: list[int] = []
    for i, repair in enumerate(positives):
        j = i - 1
        while j >= 0 and positives[j].end_index > repair.start_index:
            j -= 1
        predecessor.append(j)

    dp = [0.0] * (len(positives) + 1)
    keep = [False] * len(positives)
    for i, repair in enumerate(positives, start=1):
        include = repair.gain + dp[predecessor[i - 1] + 1]
        exclude = dp[i - 1]
        if include > exclude and not isclose(include, exclude):
            dp[i] = include
            keep[i - 1] = True
        else:
            dp[i] = exclude

    selected: list[Repair] = []
    i = len(positives) - 1
    while i >= 0:
        repair = positives[i]
        include = repair.gain + dp[predecessor[i] + 1]
        if keep[i] and include >= dp[i]:
            selected.append(repair)
            i = predecessor[i]
        else:
            i -= 1

    selected.reverse()
    return selected


def apply_repairs(path: list[Node], selected: list[Repair]) -> list[Node]:
    if not selected:
        return path[:]

    output: list[Node] = []
    cursor = 0
    for repair in selected:
        output.extend(path[cursor : repair.start_index])
        if output and output[-1] == repair.new_path[0]:
            output.extend(repair.new_path[1:])
        else:
            output.extend(repair.new_path)
        cursor = repair.end_index + 1
    output.extend(path[cursor:])
    return output


def papr_epoch(graph: Graph, path: list[Node], widths: list[int]) -> EpochResult:
    candidates = repair_candidates(graph, path, widths)
    positives = positive_repairs(candidates)
    selected = select_compatible_repairs(candidates)
    new_path = apply_repairs(path, selected)
    old_cost = graph.path_cost(path)
    new_cost = graph.path_cost(new_path)
    selected_gain = sum(repair.gain for repair in selected)
    return EpochResult(
        path=new_path,
        cost=new_cost,
        repairs_tested=len(candidates),
        positive_repairs=len(positives),
        selected_repairs=selected,
        raw_gain=sum(repair.gain for repair in positives),
        selected_gain=selected_gain,
        expanded=sum(repair.expanded for repair in candidates),
    )
