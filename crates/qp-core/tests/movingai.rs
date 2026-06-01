use qp_core::{
    astar, greedy_best_first, papr_epoch, parse_map, parse_scen, CorridorMode, Movement, Point,
};

const MAP: &str = "\
type octile
height 5
width 5
map
.....
.@@@.
.....
.@@@.
.....
";

const SCEN: &str = "\
version 1
0 test.map 5 5 0 0 4 4 5.656854
";

#[test]
fn parses_movingai_map_and_scenario() {
    let map = parse_map("test.map", MAP).unwrap();
    let scenarios = parse_scen(SCEN).unwrap();
    assert_eq!(map.width, 5);
    assert_eq!(map.height, 5);
    assert!(map.passable(Point::new(0, 0)));
    assert!(!map.passable(Point::new(1, 1)));
    assert_eq!(scenarios.len(), 1);
    assert_eq!(scenarios[0].start, Point::new(0, 0));
    assert_eq!(scenarios[0].goal, Point::new(4, 4));
}

#[test]
fn astar_returns_valid_optimal_grid_path() {
    let map = parse_map("test.map", MAP).unwrap();
    let result = astar(
        &map,
        Point::new(0, 0),
        Point::new(4, 4),
        Movement::Eight,
        None,
    );
    assert!(map.path_valid(&result.path, Movement::Eight));
    assert!((result.cost - 8.0).abs() < 1e-9);
}

#[test]
fn papr_never_increases_greedy_path_cost() {
    let map = parse_map("test.map", MAP).unwrap();
    let greedy = greedy_best_first(&map, Point::new(0, 0), Point::new(4, 4), Movement::Eight);
    let before = greedy.cost;
    let epoch = papr_epoch(
        &map,
        &greedy.path,
        &[2, 4, 8],
        Movement::Eight,
        CorridorMode::Radius(2),
    );
    assert!(map.path_valid(&epoch.path, Movement::Eight));
    assert!(epoch.cost <= before + 1e-9);
}
