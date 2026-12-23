use clap::Parser;

/// Search for a pattern in a file and display the lines that contain it.
#[derive(Parser)]
struct Cli {
    /// Pattern to look for
    pattern: String,
    /// Path to the file to read
    path: std::path::PathBuf,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Cli::parse();
    let content = std::fs::read_to_string(&args.path)?;
    for line in content.lines() {
	if line.contains(&args.pattern) {
	    println!("{}", line);
	}
    }
    Ok(())
}
