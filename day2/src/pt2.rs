use crate::pt1::solve_str;

fn distance(a: u8, b: u8) -> u8 {
    (b + 6 - a) % 6
}
pub fn solve(args: &[&str]) {
    let file_path = args.first().expect("No input file provided");
    let mut input: Vec<u8> = std::iter::once(0)
        .chain(
            std::fs::read_to_string(file_path)
                .expect("Failed to read input file")
                .trim()
                .chars()
                .map(|c| match c {
                    'r' => 0_u8,
                    'o' => 1_u8,
                    'y' => 2_u8,
                    'g' => 3_u8,
                    'b' => 4_u8,
                    'v' => 5_u8,
                    _ => panic!("Invalid color character: {}", c),
                }),
        )
        .collect();
    for i in 0..input.len() - 1 {
        let mut max = (0_usize, 0_u8);
        for j in i + 1..input.len() {
            if input[j] == input[i] {
                input[j] = input[i + 1];
                input[i + 1] = input[i];
                break;
            }
            let dist = distance(input[i], input[j]);
            if dist > max.1 {
                max = (j, dist);
            }
            if j == input.len() - 1 {
                input.swap(max.0, i + 1);
            }
        }
    }
    let output_f: String = input
        .iter()
        .skip(1)
        .map(|&c| match c {
            0 => 'r',
            1 => 'o',
            2 => 'y',
            3 => 'g',
            4 => 'b',
            5 => 'v',
            _ => panic!("Invalid color value: {}", c),
        })
        .collect();
    println!("{}", solve_str(&output_f));
}
