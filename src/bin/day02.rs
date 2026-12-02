fn main() -> anyhow::Result<()> {
    println!("Hello, world!");

    let file_path = "data/input_02.txt";

    let file_content = std::fs::read_to_string(file_path).expect("Failed to read file");

    println!("File content:\n{}", file_content);

    let input = file_content.trim().to_string();

    let mut input_iter = input.chars();

    println!("Input: {}", input);

    let mut count = 0;

    let mut result = 0;

    let char_pattern = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut pattern_index = 0;

    let mut current_char = input_iter.next().expect("Failed to get first character");

    loop {
        if count == 0{
            pattern_index += 1;
            count += 1;
            continue;
        }
        println!(
            "Current char: {}, Pattern index: {}, Count: {} , pattern_char {}",
            current_char, pattern_index, count, char_pattern[pattern_index]
        );

        if current_char == char_pattern[pattern_index] {
            // result += count;
            // count = 0;
            current_char = match input_iter.next() {
                Some(c) => c,
                None => {
                    break;
                }
            };
        }

        count += 1;

        pattern_index += 1;

        if pattern_index >= char_pattern.len() {
            pattern_index = 0;
        }
    }

    println!("Result: {}", count);

    Ok(())
}
