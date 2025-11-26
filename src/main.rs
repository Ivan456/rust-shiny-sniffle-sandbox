mod account;
mod engine;
mod error;
mod types;

use csv::{ReaderBuilder, Trim, Writer};
use engine::PaymentEngine;
use std::env;
use std::error::Error;
use std::io;

fn process_transactions(input_path: &str) -> Result<PaymentEngine, Box<dyn Error>> {
    let mut engine = PaymentEngine::new();
    let mut reader = ReaderBuilder::new()
        .trim(Trim::All)
        .flexible(true)
        .from_path(input_path)?;

    for result in reader.deserialize() {
        match result {
            Ok(record) => engine.process_transaction(record),
            Err(e) => eprintln!("Warning: Failed to parse transaction: {}", e),
        }
    }

    Ok(engine)
}

fn write_accounts(engine: &PaymentEngine) -> Result<(), Box<dyn Error>> {
    let mut writer = Writer::from_writer(io::stdout());

    for account in engine.get_accounts() {
        writer.serialize(account)?;
    }

    writer.flush()?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <transactions.csv>", args[0]);
        std::process::exit(1);
    }

    let input_path = &args[1];
    let engine = process_transactions(input_path)?;
    write_accounts(&engine)?;

    Ok(())
}
