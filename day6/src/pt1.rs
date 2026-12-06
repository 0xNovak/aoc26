use std::collections::{HashMap, HashSet};
fn find_center_node(map: &HashMap<u16, HashSet<u16>>, corners: &Vec<u16>) -> u16 {
    struct bfs_node {
        seen: HashSet<u16>,
        current: HashSet<u16>,
        depth: u16,
    }
    impl bfs_node {
        fn new(start: u16) -> bfs_node {
            let mut current = HashSet::new();
            current.insert(start);
            bfs_node {
                seen: HashSet::new(),
                current,
                depth: 0,
            }
        }
        fn advance(&mut self, map: &HashMap<u16, HashSet<u16>>) {
            HashSet::extend(&mut self.seen, &self.current);
            let mut new: HashSet<u16> = HashSet::new();
            for node in self.current.iter() {
                let n_neighbors = map.get(node).unwrap();
                new.extend(n_neighbors.difference(&self.seen))
            }
            self.current.clear();
            self.current = new;
            self.depth += 1;
        }
    }
    let mut searchers: [bfs_node; 4] = [
        bfs_node::new(corners[0]),
        bfs_node::new(corners[1]),
        bfs_node::new(corners[2]),
        bfs_node::new(corners[3]),
    ];
    loop {
        let common = searchers[0]
            .current
            .intersection(&searchers[1].current)
            .filter(|v| searchers[2].current.contains(*v) && searchers[3].current.contains(*v));
        if let Some(node) = common.into_iter().next() {
            return *node;
        }
        searchers.iter_mut().for_each(|s| s.advance(map));
    }
}

fn parse_input(input: &str) -> HashMap<u16, HashSet<u16>> {
    let mut cells: HashMap<u16, HashSet<u16>> = HashMap::new();
    for line in input.lines() {
        let line = line.split_once('-').unwrap();
        let line = (
            line.0.parse::<u16>().unwrap(),
            line.1
                .split(',')
                .map(|s| s.parse::<u16>().expect("Failed to parse neighbor ID"))
                .collect::<HashSet<u16>>(),
        );
        for entry in line.1.iter() {
            cells.entry(*entry).or_default().insert(line.0);
            cells.entry(line.0).or_default().insert(*entry);
        }
    }
    cells
}
pub fn solve(args: &[&str]) {
    let file_path = args.first().expect("No input file provided");
    let input = std::fs::read_to_string(file_path).expect("Failed to read input file");
    let cells = parse_input(&input);
    let corners = cells
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(id, _)| *id)
        .collect::<Vec<u16>>();
    println!("Center: {}", find_center_node(&cells, &corners));
}
