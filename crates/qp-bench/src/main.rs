use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use grid_pathfinding::PathingGrid;
use grid_util::grid::Grid;
use grid_util::point::Point as JpsPoint;
use qp_core::{
    astar, greedy_best_first, ida_star, papr_refine_parallel_with_options, parse_map, parse_scen,
    CorridorMode, GridMap, Movement, PaprOptions, Point, Scenario, SearchResult,
};

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let config = Config::from_args(env::args().collect())?;
    match config.command.as_str() {
        "movingai" => run_movingai(&config),
        other => Err(format!("unknown command {other:?}; expected movingai")),
    }
}

fn run_movingai(config: &Config) -> Result<(), String> {
    let scen_files = collect_scen_files(&config.scens)?;
    let out: Box<dyn Write> = match &config.out {
        Some(path) => {
            Box::new(fs::File::create(path).map_err(|e| format!("create {}: {e}", path.display()))?)
        }
        None => Box::new(std::io::stdout()),
    };
    let mut writer = BufWriter::new(out);
    writeln!(
        writer,
        "scenario_file,scenario_index,map,start,goal,movement,corridor_radius,threads,candidate_stride,min_potential_gain,papr_epochs,greedy_time_us,greedy_cost,greedy_expanded,astar_time_us,astar_cost,astar_expanded,jps_time_us,jps_cost,jps_supported,ida_time_us,ida_cost,ida_expanded,ida_supported,papr_time_us,papr_final_cost,papr_selected_gain,papr_raw_gain,papr_repairs_tested,papr_positive_repairs,papr_selected_repairs,papr_total_repair_time_us,papr_max_local_repair_time_us,papr_positive_density_by_width,papr_selected_gain_by_width,optimal_cost,final_cost_over_optimal"
    )
    .map_err(|e| e.to_string())?;

    let mut map_cache: HashMap<PathBuf, GridMap> = HashMap::new();
    let mut jps_cache: HashMap<PathBuf, PathingGrid> = HashMap::new();
    let mut emitted = 0usize;
    for scen_path in scen_files {
        let scen_text = fs::read_to_string(&scen_path)
            .map_err(|e| format!("read {}: {e}", scen_path.display()))?;
        let scenarios = parse_scen(&scen_text)?;
        for (scenario_index, scenario) in scenarios.iter().enumerate() {
            if let Some(limit) = config.scenario_limit {
                if emitted >= limit {
                    return Ok(());
                }
            }
            let map_path = resolve_map_path(&config.maps, &scenario.map);
            let map = load_map(&mut map_cache, &map_path)?;
            let jps_grid = load_jps_grid(&mut jps_cache, &map_path, map, config.movement)?;
            validate_scenario_dimensions(map, scenario)?;
            let row = run_one(&scen_path, scenario_index, map, jps_grid, scenario, config)?;
            writeln!(writer, "{row}").map_err(|e| e.to_string())?;
            emitted += 1;
        }
    }
    Ok(())
}

fn run_one(
    scen_path: &Path,
    scenario_index: usize,
    map: &GridMap,
    jps_grid: &PathingGrid,
    scenario: &Scenario,
    config: &Config,
) -> Result<String, String> {
    let greedy = timed(|| greedy_best_first(map, scenario.start, scenario.goal, config.movement));
    let astar_result = timed(|| astar(map, scenario.start, scenario.goal, config.movement, None));
    let jps = timed(|| {
        let result = jps_baseline(
            map,
            jps_grid,
            scenario.start,
            scenario.goal,
            config.movement,
        )?;
        (result.cost + 1e-6 >= astar_result.value.cost).then_some(result)
    });
    let ida = timed(|| {
        ida_star(
            map,
            scenario.start,
            scenario.goal,
            config.movement,
            None,
            config.ida_max_expanded,
        )
    });

    let corridor = match config.corridor_radius {
        Some(radius) => CorridorMode::Radius(radius),
        None => CorridorMode::Unrestricted,
    };
    let papr = if greedy.value.path.is_empty() {
        None
    } else {
        Some(timed(|| {
            papr_refine_parallel_with_options(
                map,
                &greedy.value.path,
                &config.widths,
                config.movement,
                corridor,
                PaprOptions {
                    threads: config.threads,
                    candidate_stride: config.candidate_stride,
                    min_potential_gain: config.min_potential_gain,
                },
                config.papr_epochs,
            )
        }))
    };

    let (
        papr_time,
        papr_cost,
        selected_gain,
        raw_gain,
        tested,
        positive,
        selected,
        total_repair,
        max_repair,
        density,
        selected_by_width,
    ) = if let Some(result) = papr {
        (
            result.elapsed,
            result.value.cost,
            result.value.selected_gain,
            result.value.raw_gain,
            result.value.repairs_tested,
            result.value.positive_repairs,
            result.value.selected_repairs.len(),
            result.value.total_repair_time,
            result.value.max_local_repair_time,
            density_by_width(&result.value.width_stats),
            selected_gain_by_width(&result.value.width_stats),
        )
    } else {
        (
            Duration::ZERO,
            f64::INFINITY,
            0.0,
            0.0,
            0,
            0,
            0,
            Duration::ZERO,
            Duration::ZERO,
            String::new(),
            String::new(),
        )
    };
    let final_ratio = if scenario.optimal > 0.0 && papr_cost.is_finite() {
        papr_cost / scenario.optimal
    } else {
        f64::INFINITY
    };

    let fields = vec![
        csv_escape(&scen_path.display().to_string()),
        scenario_index.to_string(),
        csv_escape(&scenario.map),
        csv_escape(&scenario.start.to_string()),
        csv_escape(&scenario.goal.to_string()),
        movement_name(config.movement).to_string(),
        config
            .corridor_radius
            .map_or_else(|| "unrestricted".to_string(), |r| r.to_string()),
        config.threads.to_string(),
        config.candidate_stride.to_string(),
        format!("{:.6}", config.min_potential_gain),
        config.papr_epochs.to_string(),
        micros(greedy.elapsed).to_string(),
        format!("{:.6}", greedy.value.cost),
        greedy.value.expanded.to_string(),
        micros(astar_result.elapsed).to_string(),
        format!("{:.6}", astar_result.value.cost),
        astar_result.value.expanded.to_string(),
        micros(jps.elapsed).to_string(),
        format!(
            "{:.6}",
            jps.value.as_ref().map_or(f64::INFINITY, |r| r.cost)
        ),
        jps.value.is_some().to_string(),
        micros(ida.elapsed).to_string(),
        format!("{:.6}", ida.value.cost),
        ida.value.expanded.to_string(),
        ida.value.cost.is_finite().to_string(),
        micros(papr_time).to_string(),
        format!("{papr_cost:.6}"),
        format!("{selected_gain:.6}"),
        format!("{raw_gain:.6}"),
        tested.to_string(),
        positive.to_string(),
        selected.to_string(),
        micros(total_repair).to_string(),
        micros(max_repair).to_string(),
        csv_escape(&density),
        csv_escape(&selected_by_width),
        format!("{:.6}", scenario.optimal),
        format!("{final_ratio:.9}"),
    ];
    Ok(fields.join(","))
}

fn jps_baseline(
    map: &GridMap,
    jps_grid: &PathingGrid,
    start: Point,
    goal: Point,
    movement: Movement,
) -> Option<SearchResult> {
    let path = jps_grid.get_path_single_goal(to_jps_point(start), to_jps_point(goal), false)?;
    let converted: Vec<Point> = path
        .into_iter()
        .map(|p| Point::new(p.x as usize, p.y as usize))
        .collect();
    let cost = map
        .path_cost(&converted, movement)
        .or_else(|| permissive_path_cost(map, &converted, movement))?;
    Some(SearchResult {
        path: converted,
        cost,
        expanded: 0,
    })
}

fn permissive_path_cost(map: &GridMap, path: &[Point], movement: Movement) -> Option<f64> {
    let mut cost = 0.0;
    for pair in path.windows(2) {
        let from = pair[0];
        let to = pair[1];
        if !map.passable(from) || !map.passable(to) {
            return None;
        }
        let dx = from.x.abs_diff(to.x);
        let dy = from.y.abs_diff(to.y);
        match movement {
            Movement::Four if dx + dy == 1 => cost += 1.0,
            Movement::Eight if dx == 1 && dy == 1 => cost += std::f64::consts::SQRT_2,
            Movement::Eight if dx + dy == 1 => cost += 1.0,
            _ => return None,
        }
    }
    Some(cost)
}

struct Timed<T> {
    value: T,
    elapsed: Duration,
}

fn timed<T>(f: impl FnOnce() -> T) -> Timed<T> {
    let start = Instant::now();
    let value = f();
    Timed {
        value,
        elapsed: start.elapsed(),
    }
}

#[derive(Debug)]
struct Config {
    command: String,
    maps: PathBuf,
    scens: PathBuf,
    _algos: Vec<String>,
    widths: Vec<usize>,
    corridor_radius: Option<usize>,
    scenario_limit: Option<usize>,
    threads: usize,
    candidate_stride: usize,
    min_potential_gain: f64,
    papr_epochs: usize,
    ida_max_expanded: usize,
    out: Option<PathBuf>,
    movement: Movement,
}

impl Config {
    fn from_args(args: Vec<String>) -> Result<Self, String> {
        if args.len() < 2 {
            return Err(usage());
        }
        let command = args[1].clone();
        let mut maps = None;
        let mut scens = None;
        let mut algos = vec![
            "astar".to_string(),
            "greedy".to_string(),
            "papr".to_string(),
            "jps".to_string(),
        ];
        let mut widths = vec![8, 16, 32, 64];
        let mut corridor_radius = Some(8);
        let mut scenario_limit = Some(1000);
        let mut threads = 1usize;
        let mut candidate_stride = 1usize;
        let mut min_potential_gain = 0.0f64;
        let mut papr_epochs = 1usize;
        let mut ida_max_expanded = 1_000_000usize;
        let mut out = None;
        let mut movement = Movement::Eight;

        let mut i = 2;
        while i < args.len() {
            match args[i].as_str() {
                "--maps" => {
                    i += 1;
                    maps = Some(PathBuf::from(value(&args, i, "--maps")?));
                }
                "--scens" => {
                    i += 1;
                    scens = Some(PathBuf::from(value(&args, i, "--scens")?));
                }
                "--algos" => {
                    i += 1;
                    algos = split_csv(value(&args, i, "--algos")?);
                }
                "--widths" => {
                    i += 1;
                    widths = split_csv(value(&args, i, "--widths")?)
                        .into_iter()
                        .map(|v| v.parse().map_err(|_| format!("invalid width {v:?}")))
                        .collect::<Result<Vec<_>, _>>()?;
                }
                "--corridor-radius" => {
                    i += 1;
                    let raw = value(&args, i, "--corridor-radius")?;
                    corridor_radius = if raw == "none" || raw == "unrestricted" {
                        None
                    } else {
                        Some(
                            raw.parse()
                                .map_err(|_| format!("invalid corridor radius {raw:?}"))?,
                        )
                    };
                }
                "--scenario-limit" => {
                    i += 1;
                    let raw = value(&args, i, "--scenario-limit")?;
                    scenario_limit = if raw == "none" {
                        None
                    } else {
                        Some(
                            raw.parse()
                                .map_err(|_| format!("invalid scenario limit {raw:?}"))?,
                        )
                    };
                }
                "--threads" => {
                    i += 1;
                    threads = value(&args, i, "--threads")?
                        .parse()
                        .map_err(|_| "invalid --threads value".to_string())?;
                }
                "--candidate-stride" => {
                    i += 1;
                    candidate_stride = value(&args, i, "--candidate-stride")?
                        .parse::<usize>()
                        .map_err(|_| "invalid --candidate-stride value".to_string())?
                        .max(1);
                }
                "--min-potential-gain" => {
                    i += 1;
                    min_potential_gain = value(&args, i, "--min-potential-gain")?
                        .parse::<f64>()
                        .map_err(|_| "invalid --min-potential-gain value".to_string())?
                        .max(0.0);
                }
                "--papr-epochs" => {
                    i += 1;
                    papr_epochs = value(&args, i, "--papr-epochs")?
                        .parse::<usize>()
                        .map_err(|_| "invalid --papr-epochs value".to_string())?
                        .max(1);
                }
                "--ida-max-expanded" => {
                    i += 1;
                    ida_max_expanded = value(&args, i, "--ida-max-expanded")?
                        .parse()
                        .map_err(|_| "invalid --ida-max-expanded value".to_string())?;
                }
                "--out" => {
                    i += 1;
                    out = Some(PathBuf::from(value(&args, i, "--out")?));
                }
                "--movement" => {
                    i += 1;
                    movement = match value(&args, i, "--movement")? {
                        "4" | "four" => Movement::Four,
                        "8" | "eight" => Movement::Eight,
                        other => {
                            return Err(format!("invalid movement {other:?}; expected 4 or 8"))
                        }
                    };
                }
                "--help" | "-h" => return Err(usage()),
                other => return Err(format!("unknown argument {other:?}\n{}", usage())),
            }
            i += 1;
        }

        if !algos.iter().any(|a| a == "papr") {
            return Err("this benchmark must include papr in --algos for now".to_string());
        }
        Ok(Self {
            command,
            maps: maps.ok_or_else(|| "missing --maps".to_string())?,
            scens: scens.ok_or_else(|| "missing --scens".to_string())?,
            _algos: algos,
            widths,
            corridor_radius,
            scenario_limit,
            threads: threads.max(1),
            candidate_stride,
            min_potential_gain,
            papr_epochs,
            ida_max_expanded,
            out,
            movement,
        })
    }
}

fn load_jps_grid<'a>(
    cache: &'a mut HashMap<PathBuf, PathingGrid>,
    path: &Path,
    map: &GridMap,
    movement: Movement,
) -> Result<&'a PathingGrid, String> {
    if !cache.contains_key(path) {
        let mut grid = PathingGrid::new(map.width, map.height, false);
        grid.allow_diagonal_move = movement == Movement::Eight;
        for y in 0..map.height {
            for x in 0..map.width {
                let blocked = !map.passable(Point::new(x, y));
                grid.set(x, y, blocked);
            }
        }
        grid.generate_components();
        cache.insert(path.to_path_buf(), grid);
    }
    Ok(cache.get(path).expect("JPS grid was inserted"))
}

fn to_jps_point(point: Point) -> JpsPoint {
    JpsPoint::new(point.x as i32, point.y as i32)
}

fn collect_scen_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    collect_scen_files_inner(root, &mut out)?;
    out.sort();
    Ok(out)
}

fn collect_scen_files_inner(path: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    if path.is_file() {
        if path.extension().is_some_and(|ext| ext == "scen") {
            out.push(path.to_path_buf());
        }
        return Ok(());
    }
    for entry in fs::read_dir(path).map_err(|e| format!("read dir {}: {e}", path.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let child = entry.path();
        if child.is_dir() {
            collect_scen_files_inner(&child, out)?;
        } else if child.extension().is_some_and(|ext| ext == "scen") {
            out.push(child);
        }
    }
    Ok(())
}

fn resolve_map_path(maps_root: &Path, scenario_map: &str) -> PathBuf {
    let direct = maps_root.join(scenario_map);
    if direct.exists() {
        return direct;
    }
    let file_name = Path::new(scenario_map).file_name().unwrap_or_default();
    maps_root.join(file_name)
}

fn load_map<'a>(
    cache: &'a mut HashMap<PathBuf, GridMap>,
    path: &Path,
) -> Result<&'a GridMap, String> {
    if !cache.contains_key(path) {
        let text =
            fs::read_to_string(path).map_err(|e| format!("read map {}: {e}", path.display()))?;
        let map = parse_map(path.display().to_string(), &text)?;
        cache.insert(path.to_path_buf(), map);
    }
    Ok(cache.get(path).expect("map was inserted"))
}

fn validate_scenario_dimensions(map: &GridMap, scenario: &Scenario) -> Result<(), String> {
    if map.width != scenario.width || map.height != scenario.height {
        return Err(format!(
            "scenario dimensions {}x{} do not match map {}x{} for {}",
            scenario.width, scenario.height, map.width, map.height, scenario.map
        ));
    }
    Ok(())
}

fn density_by_width(stats: &[qp_core::WidthStats]) -> String {
    stats
        .iter()
        .map(|s| {
            let density = if s.tested == 0 {
                0.0
            } else {
                s.positive as f64 / s.tested as f64
            };
            format!("{}:{density:.6}", s.width)
        })
        .collect::<Vec<_>>()
        .join("|")
}

fn selected_gain_by_width(stats: &[qp_core::WidthStats]) -> String {
    stats
        .iter()
        .map(|s| format!("{}:{:.6}", s.width, s.selected_gain))
        .collect::<Vec<_>>()
        .join("|")
}

fn value<'a>(args: &'a [String], i: usize, flag: &str) -> Result<&'a str, String> {
    args.get(i)
        .map(String::as_str)
        .ok_or_else(|| format!("missing value for {flag}"))
}

fn split_csv(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

fn micros(duration: Duration) -> u128 {
    duration.as_micros()
}

fn movement_name(movement: Movement) -> &'static str {
    match movement {
        Movement::Four => "4",
        Movement::Eight => "8",
    }
}

fn csv_escape(value: &str) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn usage() -> String {
    "usage: qp-bench movingai --maps <maps_dir> --scens <scenarios_dir> [--algos astar,greedy,papr,jps,ida] [--widths 8,16,32,64] [--corridor-radius 8|none] [--candidate-stride n] [--min-potential-gain x] [--papr-epochs n] [--scenario-limit 1000|none] [--threads n] [--ida-max-expanded n] [--movement 4|8] [--out results.csv]".to_string()
}
