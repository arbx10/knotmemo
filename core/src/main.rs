#![forbid(unsafe_code)]
use nodo_core::{
    parse_google_csv, parse_vcards, write_google_csv, write_vcards, Version, MAX_INPUT,
};
use std::io::{self, Read, Write};
use std::process::ExitCode;

const USAGE: &str = "usage: nodo-core <vcf|csv> <vcf3|vcf4|csv> < input > output";
fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [from, to] = args.as_slice() else {
        return Err(USAGE.into());
    };
    let parse = match from.to_str() {
        Some("vcf") => parse_vcards,
        Some("csv") => parse_google_csv,
        _ => return Err(USAGE.into()),
    };
    let Some(format @ ("vcf3" | "vcf4" | "csv")) = to.to_str() else {
        return Err(USAGE.into());
    };
    let mut bytes = Vec::new();
    io::stdin()
        .take(MAX_INPUT as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "input read failed")?;
    if bytes.len() > MAX_INPUT {
        return Err("input exceeds 5 MB".into());
    }
    let cards = parse(std::str::from_utf8(&bytes).map_err(|_| "input must be UTF-8")?)?;
    let output = match format {
        "vcf3" => write_vcards(&cards, Version::V3)?,
        "vcf4" => write_vcards(&cards, Version::V4)?,
        _ => write_google_csv(&cards)?,
    };
    io::stdout()
        .lock()
        .write_all(output.as_bytes())
        .map_err(|_| "output write failed".into())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("{msg}");
            ExitCode::FAILURE
        }
    }
}
