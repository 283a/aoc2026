use std::collections::HashMap;

fn main() -> anyhow::Result<()> {
    println!("Hello, world!");

    let file_path = "data/test_01.txt";
    let file_path = "data/input_01.txt";

    let test_file_content = std::fs::read_to_string(file_path).expect("Failed to read file");

    let mut ids_count = HashMap::<u32, u32>::new();

    for line in test_file_content.lines() {
        let id = line.parse::<u32>().expect("Failed to parse line as u32");

        *ids_count.entry(id).or_insert(0) += 1;
    }

    let mut sorted_ids_count: Vec<(&u32, &u32)> = Vec::new();

    for (id, count) in ids_count.iter() {
        sorted_ids_count.push((id, count));
    }

    sorted_ids_count.sort_by(|a, b| b.1.cmp(a.1));

    for (id, count) in sorted_ids_count.iter() {
        println!("ID: {}, Count: {}", id, count);
    }

    let mut multiplier = 1;
    let mut counter = 0;
    for (id, count) in sorted_ids_count.iter() {
        if counter >= 3 {
            break;
        }
        counter += 1;

        println!("Top ID: {}, Count: {}", id, count);
        multiplier *= **id;
    }

    // part 1 top 3
    println!("Multiplier to top 3: {}", multiplier);

    counter = 0;
    multiplier = 1;

    // part 2 bottom 3

    for (id, count) in sorted_ids_count.iter().rev() {
        if counter >= 3 {
            break;
        }
        counter += 1;

        println!("Bottom ID: {}, Count: {}", id, count);
        multiplier *= **id;
    }

    println!("Multiplier to bottom 3: {}", multiplier);
    Ok(())
}
