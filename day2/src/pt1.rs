const R: u8 = 0;
const O: u8 = 1;
const Y: u8 = 2;
const G: u8 = 3;
const B: u8 = 4;
const V: u8 = 5;

pub fn solve_str(input: &str) -> u64 {
    let mut position = R;
    let mut distance_sum: u64 = 0;

    for c in input.chars() {
        let target = match c {
            'r' => R,
            'o' => O,
            'y' => Y,
            'g' => G,
            'b' => B,
            'v' => V,
            _ => continue,
        };
        let distance = (target + 6 - position) % 6;
        if distance == 0 {
            distance_sum += 6;
            continue;
        }
        position = target;
        distance_sum += distance as u64;
    }
    distance_sum
}

pub fn solve(args: &[&str]) {
    let file_path = args.first().expect("No input file provided");
    let input = std::fs::read_to_string(file_path).expect("Failed to read input file");

    // let mut position = R;
    // let mut distance_sum: u64 = 0;
    //
    // for c in input.chars() {
    //     let target = match c {
    //         'r' => R,
    //         'o' => O,
    //         'y' => Y,
    //         'g' => G,
    //         'b' => B,
    //         'v' => V,
    //         _ => continue,
    //     };
    //     let distance = (target + 6 - position) % 6;
    //     if distance == 0 {
    //         distance_sum += 6;
    //         continue;
    //     }
    //     position = target;
    //     distance_sum += distance as u64;
    // }
    println!("Total distance: {}", solve_str(&input));
}
