from __future__ import annotations

from dataclasses import dataclass
from heapq import heappop, heappush
from itertools import count
from math import inf
from typing import Callable

from quick_path.graph import Graph, Node


Heuristic = Callable[[Node, Node], float]


@dataclass(frozen=True)
class SearchResult:
    path: list[Node]
    cost: float
    expanded: int


def zero_heuristic(_u: Node, _goal: Node) -> float:
    return 0.0


def dijkstra(graph: Graph, start: Node, goal: Node) -> SearchResult:
    return astar(graph, start, goal, zero_heuristic)


def astar(graph: Graph, start: Node, goal: Node, heuristic: Heuristic = zero_heuristic) -> SearchResult:
    frontier: list[tuple[float, int, Node]] = []
    serial = count()
    heappush(frontier, (heuristic(start, goal), next(serial), start))
    came_from: dict[Node, Node | None] = {start: None}
    best_cost: dict[Node, float] = {start: 0.0}
    expanded = 0

    while frontier:
        _priority, _serial, current = heappop(frontier)
        expanded += 1
        if current == goal:
            return SearchResult(_reconstruct(came_from, goal), best_cost[goal], expanded)

        for nxt, edge_cost in graph.neighbors(current):
            candidate = best_cost[current] + edge_cost
            if candidate < best_cost.get(nxt, inf):
                best_cost[nxt] = candidate
                came_from[nxt] = current
                priority = candidate + heuristic(nxt, goal)
                heappush(frontier, (priority, next(serial), nxt))

    return SearchResult([], inf, expanded)


def greedy_best_first(graph: Graph, start: Node, goal: Node, heuristic: Heuristic) -> SearchResult:
    frontier: list[tuple[float, int, Node]] = []
    serial = count()
    heappush(frontier, (heuristic(start, goal), next(serial), start))
    came_from: dict[Node, Node | None] = {start: None}
    visited: set[Node] = set()
    expanded = 0

    while frontier:
        _priority, _serial, current = heappop(frontier)
        if current in visited:
            continue
        visited.add(current)
        expanded += 1
        if current == goal:
            path = _reconstruct(came_from, goal)
            return SearchResult(path, graph.path_cost(path), expanded)

        for nxt, _edge_cost in graph.neighbors(current):
            if nxt not in visited and nxt not in came_from:
                came_from[nxt] = current
                heappush(frontier, (heuristic(nxt, goal), next(serial), nxt))

    return SearchResult([], inf, expanded)


def _reconstruct(came_from: dict[Node, Node | None], goal: Node) -> list[Node]:
    path = [goal]
    current = goal
    while came_from[current] is not None:
        current = came_from[current]
        path.append(current)
    path.reverse()
    return path
