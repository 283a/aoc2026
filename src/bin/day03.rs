use std::ops::Sub;

fn main() -> anyhow::Result<()> {
    let file_path = "data/test_03.txt";
    let file_path = "data/input_03.txt";

    let file_content = std::fs::read_to_string(file_path).expect("Failed to read file");

    let input = file_content.trim().to_string();

    let _ = part1(input.clone());

    // let _ = part2(input.clone());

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
