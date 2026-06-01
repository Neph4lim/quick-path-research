from __future__ import annotations

from dataclasses import dataclass
from math import sqrt

from quick_path.graph import Graph, Node


@dataclass(frozen=True)
class GridCase:
    name: str
    graph: Graph
    start: Node
    goal: Node
    positions: dict[Node, tuple[int, int]]


def node(x: int, y: int) -> Node:
    return f"{x},{y}"


def manhattan_heuristic(positions: dict[Node, tuple[int, int]]):
    def heuristic(u: Node, v: Node) -> float:
        ux, uy = positions[u]
        vx, vy = positions[v]
        return abs(ux - vx) + abs(uy - vy)

    return heuristic


def euclidean_heuristic(positions: dict[Node, tuple[int, int]]):
    def heuristic(u: Node, v: Node) -> float:
        ux, uy = positions[u]
        vx, vy = positions[v]
        return sqrt((ux - vx) ** 2 + (uy - vy) ** 2)

    return heuristic


def weighted_gate_grid(
    *,
    width: int = 31,
    height: int = 15,
    band_start: int = 14,
    band_end: int = 16,
    gate_y: int = 2,
    expensive_cost: float = 12.0,
) -> GridCase:
    positions: dict[Node, tuple[int, int]] = {}
    cell_cost: dict[tuple[int, int], float] = {}
    for y in range(height):
        for x in range(width):
            positions[node(x, y)] = (x, y)
            in_band = band_start <= x <= band_end
            is_gate = y == gate_y
            cell_cost[(x, y)] = 1.0 if not in_band or is_gate else expensive_cost

    graph = Graph()
    for y in range(height):
        for x in range(width):
            for nx, ny in ((x + 1, y), (x, y + 1)):
                if nx < width and ny < height:
                    cost = (cell_cost[(x, y)] + cell_cost[(nx, ny)]) / 2.0
                    graph.add_edge(node(x, y), node(nx, ny), cost)

    mid_y = height // 2
    return GridCase(
        name=f"weighted_gate_{width}x{height}_gate{gate_y}",
        graph=graph,
        start=node(0, mid_y),
        goal=node(width - 1, mid_y),
        positions=positions,
    )


def weighted_gate_suite() -> list[GridCase]:
    return [
        weighted_gate_grid(width=31, height=15, gate_y=2, expensive_cost=12.0),
        weighted_gate_grid(width=31, height=15, gate_y=12, expensive_cost=12.0),
        weighted_gate_grid(width=41, height=19, gate_y=3, expensive_cost=14.0, band_start=19, band_end=21),
        weighted_gate_grid(width=41, height=19, gate_y=15, expensive_cost=14.0, band_start=19, band_end=21),
    ]
