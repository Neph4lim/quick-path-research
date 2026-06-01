use crate::grid::{GridMap, Point};

#[derive(Clone, Debug)]
pub struct Scenario {
    pub bucket: usize,
    pub map: String,
    pub width: usize,
    pub height: usize,
    pub start: Point,
    pub goal: Point,
    pub optimal: f64,
}

pub fn parse_map(name: impl Into<String>, text: &str) -> Result<GridMap, String> {
    let mut lines = text.lines();
    let map_type = lines.next().ok_or("missing map type")?;
    if map_type.trim() != "type octile" {
        return Err(format!("unsupported map type line {map_type:?}"));
    }
    let height = parse_prefixed_usize(lines.next(), "height")?;
    let width = parse_prefixed_usize(lines.next(), "width")?;
    let marker = lines.next().ok_or("missing map marker")?;
    if marker.trim() != "map" {
        return Err(format!("expected map marker, got {marker:?}"));
    }
    let rows: Vec<String> = lines.map(str::to_string).collect();
    GridMap::new(name, width, height, &rows)
}

pub fn parse_scen(text: &str) -> Result<Vec<Scenario>, String> {
    let mut scenarios = Vec::new();
    for (line_no, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("version") {
            continue;
        }
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() != 9 {
            return Err(format!(
                "scenario line {} has {} fields",
                line_no + 1,
                fields.len()
            ));
        }
        scenarios.push(Scenario {
            bucket: parse_field(fields[0], line_no, "bucket")?,
            map: fields[1].to_string(),
            width: parse_field(fields[2], line_no, "width")?,
            height: parse_field(fields[3], line_no, "height")?,
            start: Point::new(
                parse_field(fields[4], line_no, "start_x")?,
                parse_field(fields[5], line_no, "start_y")?,
            ),
            goal: Point::new(
                parse_field(fields[6], line_no, "goal_x")?,
                parse_field(fields[7], line_no, "goal_y")?,
            ),
            optimal: fields[8]
                .parse()
                .map_err(|_| format!("invalid optimal length on line {}", line_no + 1))?,
        });
    }
    Ok(scenarios)
}

fn parse_prefixed_usize(line: Option<&str>, prefix: &str) -> Result<usize, String> {
    let line = line.ok_or_else(|| format!("missing {prefix} line"))?;
    let mut parts = line.split_whitespace();
    let got_prefix = parts
        .next()
        .ok_or_else(|| format!("invalid {prefix} line"))?;
    if got_prefix != prefix {
        return Err(format!("expected {prefix}, got {got_prefix}"));
    }
    parts
        .next()
        .ok_or_else(|| format!("missing {prefix} value"))?
        .parse()
        .map_err(|_| format!("invalid {prefix} value"))
}

fn parse_field<T: std::str::FromStr>(value: &str, line_no: usize, name: &str) -> Result<T, String> {
    value
        .parse()
        .map_err(|_| format!("invalid {name} on scenario line {}", line_no + 1))
}
