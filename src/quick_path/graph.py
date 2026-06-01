from __future__ import annotations

from collections import defaultdict
from dataclasses import dataclass, field
from typing import Iterable


Node = str


@dataclass
class Graph:
    adj: dict[Node, list[tuple[Node, float]]] = field(default_factory=lambda: defaultdict(list))

    def add_edge(self, u: Node, v: Node, cost: float = 1.0, *, undirected: bool = True) -> None:
        if cost < 0:
            raise ValueError("edge costs must be non-negative")
        self.adj[u].append((v, cost))
        self.adj.setdefault(v, [])
        if undirected:
            self.adj[v].append((u, cost))

    def neighbors(self, u: Node) -> Iterable[tuple[Node, float]]:
        return self.adj.get(u, ())

    def path_cost(self, path: list[Node]) -> float:
        total = 0.0
        for u, v in zip(path, path[1:]):
            costs = [cost for nxt, cost in self.neighbors(u) if nxt == v]
            if not costs:
                raise ValueError(f"path uses missing edge {u!r} -> {v!r}")
            total += min(costs)
        return total

    def edge_count(self) -> int:
        return sum(len(edges) for edges in self.adj.values()) // 2
