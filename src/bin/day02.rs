use std::collections::HashMap;

fn main() -> anyhow::Result<()> {
    let file_path = "data/test_02.txt";
    let file_path = "data/input_02.txt";

    let file_content = std::fs::read_to_string(file_path).expect("Failed to read file");

    println!("File content:\n{}", file_content);

    let input = file_content.trim().to_string();

    // let _ = part1(input.clone());

    let _ = part2(input.clone());

    Ok(())
}

fn part1(input: String) {
    let mut input_iter = input.chars();

    println!("Input: {}", input);

    let mut count = 0;

    let char_pattern = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut pattern_index = 0;

    let mut current_char = input_iter.next().expect("Failed to get first character");

    loop {
        if count == 0 {
            pattern_index += 1;
            count += 1;
            continue;
        }
        println!(
            "Current char: {}, Pattern index: {}, Count: {} , pattern_char {}",
            current_char, pattern_index, count, char_pattern[pattern_index]
        );

        if current_char == char_pattern[pattern_index] {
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
}

fn part2(input: String) -> anyhow::Result<()> {
    println!("Input: {}", input);

    // let mut current_char = input_iter.next().expect("Failed to get first character");

    let mut count_map = HashMap::new();

    for i in input.chars() {
        count_map
            .entry(i)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    // let _ = count_map.extract_if(|k, v| *v == 0);

    println!("Count map: {:?}", count_map);

    // scan starts after 'r', so the first 'r' takes a full cycle
    let mut count = if count_map.contains_key(&'r') { 6 } else { 0 };

    let mut current_char = 'r';

    let mut next_char = None;

    while count_map.len() > 0 {
        let mut longest_distance = 0;

        for (char, count) in count_map.iter() {
            println!("Char: {}, Count: {}", char, count);

            let distance = get_distance(current_char, *char);

            if distance > longest_distance {
                longest_distance = distance;
                next_char = Some(*char);
            }
        }

        count += longest_distance
            + (*count_map.get(&current_char).unwrap_or(&0) as usize).saturating_sub(1) * 6;

        count_map.remove(&current_char);

        current_char = match next_char {
            Some(c) => c,
            None => {
                count += count_map.values().sum::<usize>() * 6;
                break;
            }
        };
        println!(
            "Longest distance: {}, Next char: {}",
            longest_distance,
            next_char.unwrap()
        );

        next_char = None;
        println!("Count map: {:?}", count_map);
    }

    println!("Count: {}", count);

    Ok(())
}

// cycling should be faster than hashmap lookup, but hashmap lookup is more flexible and can handle more complex patterns
fn get_distance(current_char: char, lookup_char: char) -> usize {
    let char_pattern = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut count = 0;

    let mut pattern_index = char_pattern
        .iter()
        .position(|&c| c == current_char)
        .unwrap_or(0);

    while char_pattern[pattern_index] != lookup_char {
        pattern_index = (pattern_index + 1) % char_pattern.len();

        count += 1;
    }

    count
}
