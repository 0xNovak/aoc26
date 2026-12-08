use std::collections::HashMap;

use crate::pt1::PointDependency::WrongLine;
#[derive(Debug, Clone, Copy)]
enum PointDependency<'a> {
    SelfSufficient,
    SingleDependency(&'a str),
    DoubleDependency(&'a str, &'a str),
    WrongLine,
}

fn parse_needed_points<'a>(line: &'a str) -> PointDependency<'a> {
    if line.contains(" between ") {
        let (_, used) = line.split_once(" between ").unwrap();
        let (a, b) = used.split_once(" and ").unwrap();
        return PointDependency::DoubleDependency(a, b);
    } else if line.contains(" from ") {
        let (_, used) = line.split_once(" from ").unwrap();
        return PointDependency::SingleDependency(used);
    } else if line.contains(" at ") {
        return PointDependency::SelfSufficient;
    }
    WrongLine
}
fn get_dependencies_of<'a>(point: &'a str, map: &HashMap<&'a str, &'a str>) -> Vec<&'a str> {
    let mut out: Vec<&str> = Vec::new();
    out.push(point);
    let deps = parse_needed_points(map.get(point).unwrap());
    match deps {
        PointDependency::SelfSufficient => {}
        PointDependency::SingleDependency(dep) => {
            out.extend(get_dependencies_of(dep, map));
        }
        PointDependency::DoubleDependency(dep1, dep2) => {
            out.extend(get_dependencies_of(dep1, map));
            out.extend(get_dependencies_of(dep2, map));
        }
        _ => {
            panic!(
                "Unexpected line format for point {} -- line: '{:?}'",
                point, deps
            );
        }
    }
    out
}
fn find<'a>(
    point: &'a str,
    outmap: &mut HashMap<&'a str, (i32, i32)>,
    linemap: &HashMap<&'a str, &'a str>,
) {
    let line = linemap.get(point).unwrap();
    let (_, line) = line.split_once(" is ").unwrap();
    if line.contains("at ") {
        let (_, coord_part) = line.split_once("at ").unwrap();
        let (x_s, x_y) = coord_part.split_once(",").unwrap();
        outmap.insert(point, (x_s.parse().unwrap(), x_y.parse().unwrap()));
    } else if line.contains(" from ") {
        let (coord, other_pt) = line.split_once(" from ").unwrap();
        let (dx_s, dx_y) = coord.split_once(",").unwrap();
        let (bx, by) = outmap
            .get(other_pt)
            .expect("Dependency point not found (f)");
        outmap.insert(
            point,
            (
                bx + dx_s.parse::<i32>().unwrap(),
                by + dx_y.parse::<i32>().unwrap(),
            ),
        );
    } else if line.contains("between ") {
        let (_, points) = line.split_once("between ").unwrap();
        let (p1, p2) = points.split_once(" and ").unwrap();
        let (p1_x, p1_y) = outmap.get(p1).expect("Dependency point not found (b1)");
        let (p2_x, p2_y) = outmap.get(p2).expect("Dependency point not found (b2)");
        outmap.insert(point, ((p1_x + p2_x) / 2, (p1_y + p2_y) / 2));
    }
}
pub fn solve(args: &[&str]) {
    let file_path = args.first().expect("No input file provided");
    let input = std::fs::read_to_string(file_path).expect("Failed to read input file");
    let mut line_from_point: HashMap<&str, &str> = HashMap::new();
    for line in input.lines() {
        let (point, _) = line.split_once(" is ").unwrap();
        line_from_point.insert(point, line);
    }

    let mut coords_from_point: HashMap<&str, (i32, i32)> = HashMap::new();
    let deps: Vec<&str> = get_dependencies_of("SHOVEL", &line_from_point);
    for entry in deps.iter().rev() {
        find(entry, &mut coords_from_point, &line_from_point);
    }
    let shovel_coords = coords_from_point.get("SHOVEL").unwrap();
    println!("{},{}", shovel_coords.0, shovel_coords.1);
}
