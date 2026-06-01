use std::time::{Duration, Instant};

use crate::grid::{Bounds, GridMap, Movement, Point};
use crate::search::astar;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CorridorMode {
    Unrestricted,
    Radius(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct PaprOptions {
    pub threads: usize,
    pub candidate_stride: usize,
    pub min_potential_gain: f64,
}

impl Default for PaprOptions {
    fn default() -> Self {
        Self {
            threads: 1,
            candidate_stride: 1,
            min_potential_gain: 0.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Repair {
    pub start: usize,
    pub end: usize,
    pub old_cost: f64,
    pub new_path: Vec<Point>,
    pub new_cost: f64,
    pub expanded: usize,
    pub elapsed: Duration,
}

impl Repair {
    pub fn width(&self) -> usize {
        self.end - self.start
    }

    pub fn gain(&self) -> f64 {
        self.old_cost - self.new_cost
    }
}

#[derive(Clone, Debug)]
pub struct WidthStats {
    pub width: usize,
    pub tested: usize,
    pub positive: usize,
    pub selected: usize,
    pub raw_gain: f64,
    pub selected_gain: f64,
    pub mean_positive_gain: f64,
    pub total_repair_time: Duration,
    pub max_local_repair_time: Duration,
}

#[derive(Clone, Debug)]
pub struct EpochResult {
    pub path: Vec<Point>,
    pub cost: f64,
    pub epochs: usize,
    pub repairs_tested: usize,
    pub positive_repairs: usize,
    pub selected_repairs: Vec<Repair>,
    pub raw_gain: f64,
    pub selected_gain: f64,
    pub total_repair_time: Duration,
    pub max_local_repair_time: Duration,
    pub width_stats: Vec<WidthStats>,
}

pub fn papr_epoch(
    map: &GridMap,
    path: &[Point],
    widths: &[usize],
    movement: Movement,
    corridor_mode: CorridorMode,
) -> EpochResult {
    let old_total = map.path_cost(path, movement).unwrap_or(f64::INFINITY);
    let repairs = repair_candidates(map, path, widths, movement, corridor_mode, 1, 0.0);
    finish_epoch(map, path, widths, movement, repairs, old_total)
}

pub fn papr_epoch_parallel(
    map: &GridMap,
    path: &[Point],
    widths: &[usize],
    movement: Movement,
    corridor_mode: CorridorMode,
    threads: usize,
) -> EpochResult {
    papr_epoch_parallel_with_stride(map, path, widths, movement, corridor_mode, threads, 1)
}

pub fn papr_epoch_parallel_with_stride(
    map: &GridMap,
    path: &[Point],
    widths: &[usize],
    movement: Movement,
    corridor_mode: CorridorMode,
    threads: usize,
    candidate_stride: usize,
) -> EpochResult {
    papr_epoch_parallel_with_options(
        map,
        path,
        widths,
        movement,
        corridor_mode,
        PaprOptions {
            threads,
            candidate_stride,
            min_potential_gain: 0.0,
        },
    )
}

pub fn papr_epoch_parallel_with_options(
    map: &GridMap,
    path: &[Point],
    widths: &[usize],
    movement: Movement,
    corridor_mode: CorridorMode,
    options: PaprOptions,
) -> EpochResult {
    let old_total = map.path_cost(path, movement).unwrap_or(f64::INFINITY);
    let tasks = repair_tasks(
        path,
        widths,
        movement,
        options.candidate_stride.max(1),
        options.min_potential_gain.max(0.0),
    );
    if options.threads <= 1 || tasks.len() <= 1 {
        let repairs = repair_candidates(
            map,
            path,
            widths,
            movement,
            corridor_mode,
            options.candidate_stride.max(1),
            options.min_potential_gain.max(0.0),
        );
        return finish_epoch(map, path, widths, movement, repairs, old_total);
    }

    let worker_count = options.threads.min(tasks.len());
    let chunk_size = tasks.len().div_ceil(worker_count);
    let repairs = std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(worker_count);
        for chunk in tasks.chunks(chunk_size) {
            handles.push(scope.spawn(move || {
                let mut local = Vec::with_capacity(chunk.len());
                for &(start, end, old_cost) in chunk {
                    if let Some(repair) =
                        compute_repair(map, path, start, end, old_cost, movement, corridor_mode)
                    {
                        local.push(repair);
                    }
                }
                local
            }));
        }
        let mut merged = Vec::with_capacity(tasks.len());
        for handle in handles {
            merged.extend(handle.join().expect("PAPR repair worker panicked"));
        }
        merged
    });
    finish_epoch(map, path, widths, movement, repairs, old_total)
}

fn finish_epoch(
    map: &GridMap,
    path: &[Point],
    widths: &[usize],
    movement: Movement,
    repairs: Vec<Repair>,
    old_total: f64,
) -> EpochResult {
    let selected = select_compatible_repairs(&repairs);
    let new_path = apply_repairs(path, &selected);
    let new_cost = map.path_cost(&new_path, movement).unwrap_or(old_total);
    let final_path = if new_cost <= old_total {
        new_path
    } else {
        path.to_vec()
    };
    let selected_gain: f64 = selected.iter().map(Repair::gain).sum();
    let positives: Vec<&Repair> = repairs.iter().filter(|r| r.gain() > 1e-9).collect();
    let total_repair_time = repairs.iter().map(|r| r.elapsed).sum();
    let max_local_repair_time = repairs.iter().map(|r| r.elapsed).max().unwrap_or_default();
    let width_stats = width_stats(widths, &repairs, &selected);
    EpochResult {
        path: final_path,
        cost: new_cost.min(old_total),
        epochs: 1,
        repairs_tested: repairs.len(),
        positive_repairs: positives.len(),
        selected_repairs: selected,
        raw_gain: positives.iter().map(|r| r.gain()).sum(),
        selected_gain,
        total_repair_time,
        max_local_repair_time,
        width_stats,
    }
}

pub fn papr_refine_parallel_with_options(
    map: &GridMap,
    path: &[Point],
    widths: &[usize],
    movement: Movement,
    corridor_mode: CorridorMode,
    options: PaprOptions,
    max_epochs: usize,
) -> EpochResult {
    let mut current_path = path.to_vec();
    let mut aggregate: Option<EpochResult> = None;
    let epochs = max_epochs.max(1);

    for _ in 0..epochs {
        let epoch = papr_epoch_parallel_with_options(
            map,
            &current_path,
            widths,
            movement,
            corridor_mode,
            options,
        );
        let improved = epoch.selected_gain > 1e-9
            && epoch.cost + 1e-9
                < map
                    .path_cost(&current_path, movement)
                    .unwrap_or(f64::INFINITY);
        current_path = epoch.path.clone();
        aggregate = Some(match aggregate {
            None => epoch,
            Some(previous) => merge_epochs(widths, previous, epoch),
        });
        if !improved {
            break;
        }
    }

    aggregate.unwrap_or_else(|| {
        papr_epoch_parallel_with_options(map, path, widths, movement, corridor_mode, options)
    })
}

fn merge_epochs(widths: &[usize], mut a: EpochResult, b: EpochResult) -> EpochResult {
    a.path = b.path;
    a.cost = b.cost;
    a.epochs += b.epochs;
    a.repairs_tested += b.repairs_tested;
    a.positive_repairs += b.positive_repairs;
    a.selected_repairs.extend(b.selected_repairs);
    a.raw_gain += b.raw_gain;
    a.selected_gain += b.selected_gain;
    a.total_repair_time += b.total_repair_time;
    a.max_local_repair_time = a.max_local_repair_time.max(b.max_local_repair_time);
    a.width_stats = merge_width_stats(widths, &a.width_stats, &b.width_stats);
    a
}

fn merge_width_stats(widths: &[usize], a: &[WidthStats], b: &[WidthStats]) -> Vec<WidthStats> {
    widths
        .iter()
        .map(|&width| {
            let empty = WidthStats {
                width,
                tested: 0,
                positive: 0,
                selected: 0,
                raw_gain: 0.0,
                selected_gain: 0.0,
                mean_positive_gain: 0.0,
                total_repair_time: Duration::ZERO,
                max_local_repair_time: Duration::ZERO,
            };
            let lhs = a.iter().find(|s| s.width == width).unwrap_or(&empty);
            let rhs = b.iter().find(|s| s.width == width).unwrap_or(&empty);
            let positive = lhs.positive + rhs.positive;
            let raw_gain = lhs.raw_gain + rhs.raw_gain;
            WidthStats {
                width,
                tested: lhs.tested + rhs.tested,
                positive,
                selected: lhs.selected + rhs.selected,
                raw_gain,
                selected_gain: lhs.selected_gain + rhs.selected_gain,
                mean_positive_gain: if positive == 0 {
                    0.0
                } else {
                    raw_gain / positive as f64
                },
                total_repair_time: lhs.total_repair_time + rhs.total_repair_time,
                max_local_repair_time: lhs.max_local_repair_time.max(rhs.max_local_repair_time),
            }
        })
        .collect()
}

fn repair_candidates(
    map: &GridMap,
    path: &[Point],
    widths: &[usize],
    movement: Movement,
    corridor_mode: CorridorMode,
    candidate_stride: usize,
    min_potential_gain: f64,
) -> Vec<Repair> {
    let mut repairs = Vec::new();
    for (start, end, old_cost) in
        repair_tasks(path, widths, movement, candidate_stride, min_potential_gain)
    {
        if let Some(repair) =
            compute_repair(map, path, start, end, old_cost, movement, corridor_mode)
        {
            repairs.push(repair);
        }
    }
    repairs
}

fn repair_tasks(
    path: &[Point],
    widths: &[usize],
    movement: Movement,
    candidate_stride: usize,
    min_potential_gain: f64,
) -> Vec<(usize, usize, f64)> {
    let mut tasks = Vec::new();
    for &width in widths {
        if width == 0 || width >= path.len() {
            continue;
        }
        for start in (0..(path.len() - width)).step_by(candidate_stride.max(1)) {
            let end = start + width;
            let old_cost = path_cost_slice(path, start, end, movement);
            let lower_bound = endpoint_heuristic(path[start], path[end], movement);
            if old_cost - lower_bound < min_potential_gain {
                continue;
            }
            tasks.push((start, end, old_cost));
        }
    }
    tasks
}

fn endpoint_heuristic(a: Point, b: Point, movement: Movement) -> f64 {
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

fn compute_repair(
    map: &GridMap,
    path: &[Point],
    start: usize,
    end: usize,
    old_cost: f64,
    movement: Movement,
    corridor_mode: CorridorMode,
) -> Option<Repair> {
    let old_path = &path[start..=end];
    let bounds = match corridor_mode {
        CorridorMode::Unrestricted => None,
        CorridorMode::Radius(radius) => {
            Bounds::around_path(old_path, radius, map.width, map.height)
        }
    };
    let begin = Instant::now();
    let result = astar(map, path[start], path[end], movement, bounds);
    let elapsed = begin.elapsed();
    if result.path.is_empty() || !result.cost.is_finite() {
        return None;
    }
    Some(Repair {
        start,
        end,
        old_cost,
        new_path: result.path,
        new_cost: result.cost,
        expanded: result.expanded,
        elapsed,
    })
}

fn path_cost_slice(path: &[Point], start: usize, end: usize, movement: Movement) -> f64 {
    let mut cost = 0.0;
    for pair in path[start..=end].windows(2) {
        let dx = pair[0].x.abs_diff(pair[1].x);
        let dy = pair[0].y.abs_diff(pair[1].y);
        cost += match movement {
            Movement::Four => 1.0,
            Movement::Eight if dx == 1 && dy == 1 => std::f64::consts::SQRT_2,
            Movement::Eight => 1.0,
        };
    }
    cost
}

fn select_compatible_repairs(repairs: &[Repair]) -> Vec<Repair> {
    let positives: Vec<&Repair> = {
        let mut items: Vec<&Repair> = repairs.iter().filter(|r| r.gain() > 1e-9).collect();
        items.sort_by_key(|r| (r.end, r.start));
        items
    };
    if positives.is_empty() {
        return Vec::new();
    }

    let mut predecessor = vec![None; positives.len()];
    for i in 0..positives.len() {
        for j in (0..i).rev() {
            if positives[j].end <= positives[i].start {
                predecessor[i] = Some(j);
                break;
            }
        }
    }

    let mut dp = vec![0.0; positives.len() + 1];
    for i in 1..=positives.len() {
        let repair = positives[i - 1];
        let include = repair.gain() + predecessor[i - 1].map_or(0.0, |j| dp[j + 1]);
        dp[i] = dp[i - 1].max(include);
    }

    let mut out = Vec::new();
    let mut i = positives.len();
    while i > 0 {
        let repair = positives[i - 1];
        let include = repair.gain() + predecessor[i - 1].map_or(0.0, |j| dp[j + 1]);
        if include > dp[i - 1] + 1e-9 {
            out.push(repair.clone());
            i = predecessor[i - 1].map_or(0, |j| j + 1);
        } else {
            i -= 1;
        }
    }
    out.reverse();
    out
}

fn apply_repairs(path: &[Point], selected: &[Repair]) -> Vec<Point> {
    if selected.is_empty() {
        return path.to_vec();
    }
    let mut out = Vec::new();
    let mut cursor = 0;
    for repair in selected {
        if repair.start > cursor {
            out.extend_from_slice(&path[cursor..repair.start]);
        }
        if out.last() == repair.new_path.first() {
            out.extend_from_slice(&repair.new_path[1..]);
        } else {
            out.extend_from_slice(&repair.new_path);
        }
        cursor = repair.end + 1;
    }
    out.extend_from_slice(&path[cursor..]);
    out
}

fn width_stats(widths: &[usize], repairs: &[Repair], selected: &[Repair]) -> Vec<WidthStats> {
    let mut out = Vec::new();
    for &width in widths {
        let by_width: Vec<&Repair> = repairs.iter().filter(|r| r.width() == width).collect();
        let positives: Vec<&Repair> = by_width
            .iter()
            .copied()
            .filter(|r| r.gain() > 1e-9)
            .collect();
        let selected_by_width: Vec<&Repair> =
            selected.iter().filter(|r| r.width() == width).collect();
        let raw_gain: f64 = positives.iter().map(|r| r.gain()).sum();
        let selected_gain: f64 = selected_by_width.iter().map(|r| r.gain()).sum();
        out.push(WidthStats {
            width,
            tested: by_width.len(),
            positive: positives.len(),
            selected: selected_by_width.len(),
            raw_gain,
            selected_gain,
            mean_positive_gain: if positives.is_empty() {
                0.0
            } else {
                raw_gain / positives.len() as f64
            },
            total_repair_time: by_width.iter().map(|r| r.elapsed).sum(),
            max_local_repair_time: by_width.iter().map(|r| r.elapsed).max().unwrap_or_default(),
        });
    }
    out
}
