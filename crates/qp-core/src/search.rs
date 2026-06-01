use std::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::grid::{Bounds, GridMap, Movement, Point};

#[derive(Clone, Debug)]
pub struct SearchResult {
    pub path: Vec<Point>,
    pub cost: f64,
    pub expanded: usize,
}

impl SearchResult {
    pub fn failure(expanded: usize) -> Self {
        Self {
            path: Vec::new(),
            cost: f64::INFINITY,
            expanded,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct QueueEntry {
    priority: f64,
    cost: f64,
    index: usize,
}

impl Eq for QueueEntry {}

impl PartialEq for QueueEntry {
    fn eq(&self, other: &Self) -> bool {
        self.priority == other.priority && self.index == other.index
    }
}

impl Ord for QueueEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .priority
            .partial_cmp(&self.priority)
            .unwrap_or(Ordering::Equal)
            .then_with(|| {
                other
                    .cost
                    .partial_cmp(&self.cost)
                    .unwrap_or(Ordering::Equal)
            })
    }
}

impl PartialOrd for QueueEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn astar(
    map: &GridMap,
    start: Point,
    goal: Point,
    movement: Movement,
    bounds: Option<Bounds>,
) -> SearchResult {
    best_first(map, start, goal, movement, bounds, false)
}

pub fn greedy_best_first(
    map: &GridMap,
    start: Point,
    goal: Point,
    movement: Movement,
) -> SearchResult {
    best_first(map, start, goal, movement, None, true)
}

pub fn ida_star(
    map: &GridMap,
    start: Point,
    goal: Point,
    movement: Movement,
    bounds: Option<Bounds>,
    max_expanded: usize,
) -> SearchResult {
    if !map.passable(start) || !map.passable(goal) {
        return SearchResult::failure(0);
    }
    if bounds.is_some_and(|b| !b.contains(start) || !b.contains(goal)) {
        return SearchResult::failure(0);
    }

    let mut threshold = heuristic(start, goal, movement);
    let mut path = vec![start];
    let mut visited = vec![false; map.width * map.height];
    visited[map.index(start)] = true;
    let mut expanded = 0usize;

    loop {
        let mut next_threshold = f64::INFINITY;
        match ida_search(
            map,
            goal,
            movement,
            bounds,
            0.0,
            threshold,
            &mut path,
            &mut visited,
            &mut expanded,
            max_expanded,
            &mut next_threshold,
        ) {
            IdaOutcome::Found(cost) => {
                return SearchResult {
                    path,
                    cost,
                    expanded,
                };
            }
            IdaOutcome::Exhausted if next_threshold.is_finite() => threshold = next_threshold,
            IdaOutcome::Exhausted | IdaOutcome::Stopped => return SearchResult::failure(expanded),
        }
    }
}

fn best_first(
    map: &GridMap,
    start: Point,
    goal: Point,
    movement: Movement,
    bounds: Option<Bounds>,
    greedy_only: bool,
) -> SearchResult {
    if !map.passable(start) || !map.passable(goal) {
        return SearchResult::failure(0);
    }
    if bounds.is_some_and(|b| !b.contains(start) || !b.contains(goal)) {
        return SearchResult::failure(0);
    }

    let size = map.width * map.height;
    let mut open = BinaryHeap::new();
    let mut costs = vec![f64::INFINITY; size];
    let mut parents: Vec<Option<usize>> = vec![None; size];
    let start_i = map.index(start);
    let goal_i = map.index(goal);
    costs[start_i] = 0.0;
    open.push(QueueEntry {
        priority: heuristic(start, goal, movement),
        cost: 0.0,
        index: start_i,
    });

    let mut expanded = 0;
    while let Some(entry) = open.pop() {
        if !greedy_only && entry.cost > costs[entry.index] {
            continue;
        }
        expanded += 1;
        if entry.index == goal_i {
            return SearchResult {
                path: reconstruct(map, &parents, start_i, goal_i),
                cost: costs[goal_i],
                expanded,
            };
        }
        let current = map.point(entry.index);
        for (next, step) in map.neighbors(current, movement, bounds) {
            let next_i = map.index(next);
            let next_cost = costs[entry.index] + step;
            if greedy_only {
                if parents[next_i].is_none() && next_i != start_i {
                    parents[next_i] = Some(entry.index);
                    costs[next_i] = next_cost;
                    open.push(QueueEntry {
                        priority: heuristic(next, goal, movement),
                        cost: next_cost,
                        index: next_i,
                    });
                }
            } else if next_cost < costs[next_i] {
                parents[next_i] = Some(entry.index);
                costs[next_i] = next_cost;
                open.push(QueueEntry {
                    priority: next_cost + heuristic(next, goal, movement),
                    cost: next_cost,
                    index: next_i,
                });
            }
        }
    }

    SearchResult::failure(expanded)
}

enum IdaOutcome {
    Found(f64),
    Exhausted,
    Stopped,
}

#[allow(clippy::too_many_arguments)]
fn ida_search(
    map: &GridMap,
    goal: Point,
    movement: Movement,
    bounds: Option<Bounds>,
    g: f64,
    threshold: f64,
    path: &mut Vec<Point>,
    visited: &mut [bool],
    expanded: &mut usize,
    max_expanded: usize,
    next_threshold: &mut f64,
) -> IdaOutcome {
    let current = *path.last().expect("IDA* path is never empty");
    let f = g + heuristic(current, goal, movement);
    if f > threshold {
        *next_threshold = next_threshold.min(f);
        return IdaOutcome::Exhausted;
    }
    if current == goal {
        return IdaOutcome::Found(g);
    }
    if *expanded >= max_expanded {
        return IdaOutcome::Stopped;
    }
    *expanded += 1;

    let mut neighbors = map.neighbors(current, movement, bounds);
    neighbors.sort_by(|(a, ca), (b, cb)| {
        (g + *ca + heuristic(*a, goal, movement))
            .partial_cmp(&(g + *cb + heuristic(*b, goal, movement)))
            .unwrap_or(Ordering::Equal)
    });

    let mut exhausted = true;
    for (next, step) in neighbors {
        let index = map.index(next);
        if visited[index] {
            continue;
        }
        visited[index] = true;
        path.push(next);
        match ida_search(
            map,
            goal,
            movement,
            bounds,
            g + step,
            threshold,
            path,
            visited,
            expanded,
            max_expanded,
            next_threshold,
        ) {
            IdaOutcome::Found(cost) => return IdaOutcome::Found(cost),
            IdaOutcome::Stopped => return IdaOutcome::Stopped,
            IdaOutcome::Exhausted => {}
        }
        path.pop();
        visited[index] = false;
        exhausted = true;
    }
    if exhausted {
        IdaOutcome::Exhausted
    } else {
        IdaOutcome::Stopped
    }
}

fn reconstruct(map: &GridMap, parents: &[Option<usize>], start: usize, goal: usize) -> Vec<Point> {
    let mut out = Vec::new();
    let mut current = goal;
    out.push(map.point(current));
    while current != start {
        let Some(parent) = parents[current] else {
            return Vec::new();
        };
        current = parent;
        out.push(map.point(current));
    }
    out.reverse();
    out
}

fn heuristic(a: Point, b: Point, movement: Movement) -> f64 {
    let dx = a.x.abs_diff(b.x) as f64;
    let dy = a.y.abs_diff(b.y) as f64;
    match movement {
        Movement::Four => dx + dy,
        Movement::Eight => {
            let diagonal = dx.min(dy);
            let straight = dx.max(dy) - diagonal;
            diagonal * std::f64::consts::SQRT_2 + straight
        }
    }
}
