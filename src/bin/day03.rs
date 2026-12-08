use std::ops::Sub;

fn main() -> anyhow::Result<()> {
    let file_path = "data/test_03.txt";
    let file_path = "data/input_03.txt";

    let file_content = std::fs::read_to_string(file_path).expect("Failed to read file");

    let input = file_content.trim().to_string();

    // let _ = part1(input.clone());

    let _ = part2(input.clone());

    Ok(())
}

fn part1(input: String) {
    // println!("{}", input);

    let mut count = 0;

    let lines: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    for row in 0..lines.len().sub(1) {
        let line = &lines[row];
        for col in 0..line.len().sub(1) {
            let c = line[col];
            print!("{}", c);
            if c == '#' {
                let squares = check_square(&lines, row, col);
                count += squares;
            }
        }
        println!();
    }
    println!("Count: {}", count);
}

fn part2(input: String) {
    println!("{}", input);
    let mut count = 0;
    let lines: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    for row in 0..lines.len().sub(1) {
        let line = &lines[row];
        for col in 0..line.len().sub(1) {
            let c = line[col];
            if c == '#' {
                let squares = check_square(&lines, row, col);
                let rotated_squares = count_rotated_squares(&lines, row, col);
                count += squares + rotated_squares;
            }
        }
        println!();
    }
    println!("Count: {}", count);
}

fn count_rotated_squares(lines: &Vec<Vec<char>>, row: usize, col: usize) -> usize {
    let mut count = 0;
    for i in row + 1..lines.len() {
        // for j in 0..lines[row].len() {
        for j in 0..col {
            // finding left corner bottom
            if lines[i][j] == '#' {
                // vector
                let offset_row = i as isize - row as isize;
                let offset_col = j as isize - col as isize;

                // turn 90 degrees counter clockwise
                // turn vec = (x, y) -> (-y, x)
                // right corner top
                let mut turn_row = row as isize - offset_col;
                let mut turn_col = col as isize + offset_row;

                if turn_col < 0 || turn_row < 0 {
                    continue;
                }

                if turn_col >= lines[row].len() as isize || turn_row >= lines.len() as isize {
                    continue;
                }

                if lines[turn_row as usize][turn_col as usize] != '#' {
                    continue;
                }

                // turn 90 degrees counter clockwise
                // right corner bottom
                turn_row = i as isize - offset_col;
                turn_col = j as isize + offset_row;

                if turn_col < 0 || turn_row < 0 {
                    continue;
                }

                if turn_col >= lines[row].len() as isize || turn_row >= lines.len() as isize {
                    continue;
                }

                if lines[turn_row as usize][turn_col as usize] != '#' {
                    continue;
                }

                count += 1;
            }
        }
    }
    count
}

fn check_square(lines: &Vec<Vec<char>>, row: usize, col: usize) -> usize {
    let mut count = 0;
    for i in row + 1..lines.len() {
        // below
        if lines[i][col] == '#' {
            let offset = i - row;

            if col + offset < lines[row].len()
                // right
                && lines[row][col + offset] == '#'
                && lines[i][col + offset] == '#'
            {
                count += 1;
            }
        }
    }
    count
}
