from __future__ import annotations

from dataclasses import dataclass

from quick_path.graph import Graph, Node


@dataclass(frozen=True)
class ExampleCase:
    name: str
    graph: Graph
    greedy_path: list[Node]
    optimal_path: list[Node]


def local_shortcuts() -> ExampleCase:
    graph = Graph()
    _add_path(graph, ["s", "a", "b", "c", "d", "e", "f", "g", "h", "t"])
    _add_path(graph, ["s", "x", "c"])
    _add_path(graph, ["c", "y", "f"])
    _add_path(graph, ["f", "z", "t"])
    return ExampleCase(
        name="local_shortcuts",
        graph=graph,
        greedy_path=["s", "a", "b", "c", "d", "e", "f", "g", "h", "t"],
        optimal_path=["s", "x", "c", "y", "f", "z", "t"],
    )


def large_window_only() -> ExampleCase:
    graph = Graph()
    _add_path(graph, ["s", "a", "b", "c", "d", "e", "t"])
    _add_path(graph, ["s", "p", "q", "r", "u", "t"])
    return ExampleCase(
        name="large_window_only",
        graph=graph,
        greedy_path=["s", "a", "b", "c", "d", "e", "t"],
        optimal_path=["s", "p", "q", "r", "u", "t"],
    )


def multiscale_shortcut() -> ExampleCase:
    graph = Graph()
    _add_path(graph, ["s", "a", "b", "c", "d", "e", "f", "g", "h", "t"])
    _add_path(graph, ["s", "x1", "c"])
    _add_path(graph, ["c", "x2", "f"])
    _add_path(graph, ["f", "y1", "t"])
    _add_path(graph, ["s", "y2", "f"])
    graph.add_edge("f", "t", 2)
    return ExampleCase(
        name="multiscale_shortcut",
        graph=graph,
        greedy_path=["s", "a", "b", "c", "d", "e", "f", "g", "h", "t"],
        optimal_path=["s", "y2", "f", "t"],
    )


def fixed_anchor_failure() -> ExampleCase:
    graph = Graph()
    _add_path(graph, ["s", "a", "b", "c", "d", "e", "t"])
    _add_path(graph, ["s", "x", "y", "z", "t"])
    return ExampleCase(
        name="fixed_anchor_failure",
        graph=graph,
        greedy_path=["s", "a", "b", "c", "d", "e", "t"],
        optimal_path=["s", "x", "y", "z", "t"],
    )


def overlapping_repairs() -> ExampleCase:
    graph = Graph()
    _add_path(graph, ["s", "1", "2", "3", "4", "5", "6", "t"])
    _add_path(graph, ["s", "A", "3"])
    _add_path(graph, ["1", "B", "4"])
    _add_path(graph, ["2", "C", "5"])
    _add_path(graph, ["s", "D", "5"])
    _add_path(graph, ["3", "E", "t"])
    return ExampleCase(
        name="overlapping_repairs",
        graph=graph,
        greedy_path=["s", "1", "2", "3", "4", "5", "6", "t"],
        optimal_path=["s", "A", "3", "E", "t"],
    )


def all_examples() -> list[ExampleCase]:
    return [
        local_shortcuts(),
        large_window_only(),
        multiscale_shortcut(),
        fixed_anchor_failure(),
        overlapping_repairs(),
    ]


def _add_path(graph: Graph, path: list[Node], cost: float = 1.0) -> None:
    for u, v in zip(path, path[1:]):
        graph.add_edge(u, v, cost)
