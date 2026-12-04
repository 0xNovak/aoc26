fn check_if_square(bottom_row: &str, collumn_index: usize, distance: usize) -> bool {
    if bottom_row.len() < collumn_index + 1 + distance {
        //probably not needed, but just in case
        println!(
            "ERR CATCHED(check_if_square) -- state : bottom_row {} ; collumn_index {} ; distance {}",
            bottom_row, collumn_index, distance
        );
        return false;
    }
    let bottom_row = bottom_row.split_at(collumn_index + 1);
    if bottom_row.0.ends_with('#') && bottom_row.1.chars().nth(distance - 1).unwrap_or('.') == '#' {
        return true;
    }
    false
}
fn find_all_squares_from_corner(input: &str, input_row_len: usize, i: usize) -> usize {
    let lines = input.split('\n').collect::<Vec<&str>>();

    let current_row: usize = i / input_row_len;
    let current_line = &lines[current_row];
    let collumn_index = i % input_row_len;

    let mut squares = 0;

    if collumn_index >= input_row_len - 2 {
        return 0;
    }

    let (_, to_search) = current_line.split_at(collumn_index + 1);
    //find each # in to_search
    let mut distances: Vec<usize> = vec![];
    to_search.chars().enumerate().for_each(|(i, c)| {
        if c == '#' {
            distances.push(i + 1);
        }
    });
    println!(
        "[ {} , {} ] : distances {:?}",
        current_row, collumn_index, distances
    );
    for distance in distances {
        if let Some(bottom_row) = lines.get(current_row + distance)
            && check_if_square(bottom_row, collumn_index, distance)
        {
            squares += 1;
        }
    }

    squares
}
pub fn solve(args: &[&str]) {
    let file_path = args.first().expect("No input file provided");
    let input = std::fs::read_to_string(file_path).expect("Failed to read input file");
    let input_row_len = input.lines().next().unwrap().len() + 1;
    let mut squares = 0;
    for i in 0..input.len() {
        if input.chars().nth(i).unwrap() == '#' {
            squares += find_all_squares_from_corner(&input, input_row_len, i);
        }
    }
    println!("Squares: {}", squares);
}
// #.#.#
// x.... x == input[input_row_len * 1 + 0]
// 0.#.# 0 == input[i+5*3]
// .....
// #...#
//
//
// ##.
// ##.
// ...
