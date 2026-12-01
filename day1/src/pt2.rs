use std::collections::HashMap;

pub fn solve(args: &[&str]) {
    let file_path = args.first().expect("No input file provided");
    let input = std::fs::read_to_string(file_path).expect("Failed to read input file");
    let mut parser: HashMap<u32, u32> = HashMap::new();

    for line in input.lines() {
        let line_id: u32 = line.parse().unwrap();
        *parser.entry(line_id).or_insert(0) += 1;
    }
    let mut common3: [(u32, u32); 3] = [(0, 0xffff); 3];
    parser.iter().for_each(|(key, amount)| {
        if *amount < common3[2].1 {
            common3[2] = (*key, *amount);
            common3.sort_by_key(|(_, v)| *v);
        }
    });
    println!("{}", common3.iter().map(|(k, _)| k).product::<u32>());
}
