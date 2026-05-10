use clap::Parser;
use std::collections::HashSet;
use std::error::Error;

/// Simple CSV deduplication tool
#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    /// Input CSV file
    #[arg(short, long)]
    file: String,

    /// Key column(s), comma separated
    #[arg(long)]
    key: String,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();

    let mut reader = csv::Reader::from_path(&args.file)?;
    let headers = reader.headers()?.clone();

    let key_names: Vec<&str> = args.key.split(',').map(|k| k.trim()).collect();

    let key_indexes: Vec<usize> = key_names
        .iter()
        .map(|key_name| {
            headers
                .iter()
                .position(|h| h == *key_name)
                .unwrap_or_else(|| panic!("Key column '{}' not found in CSV", key_name))
        })
        .collect();

    let mut seen = HashSet::new();
    let mut duplicate_count = 0;

    let mut writer = csv::Writer::from_path("src/data/output/cleaned.csv")?;
    writer.write_record(&headers)?;

    for result in reader.records() {
        let record = result?;

        let key_value = key_indexes
            .iter()
            .map(|&index| record.get(index).unwrap_or(""))
            .collect::<Vec<&str>>()
            .join("|");

        if seen.contains(&key_value) {
            duplicate_count += 1;
        } else {
            seen.insert(key_value);
            writer.write_record(&record)?;
        }
    }

    writer.flush()?;

    println!("Deduplication complete!");
    println!("Key columns: {}", args.key);
    println!("Duplicates removed: {}", duplicate_count);
    println!("Output written to src/data/output/cleaned.csv");

    Ok(())
}