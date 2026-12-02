fn main() -> anyhow::Result<()> {
    println!("Hello, world!");

    let file_path = "data/test_02.txt";

    let file_content = std::fs::read_to_string(file_path).expect("Failed to read file");

    println!("File content:\n{}", file_content);

    let pattern = "roygbv";

    let input = file_content.trim().to_string();
    
    let count = 0;

    

    Ok(())
}
