#![forbid(unsafe_code)]
use std::{io::Read,fs::File};
fn run() -> Result<(),String> {
    let mut args = std::env::args_os().skip(1);
    let mode = args.next().ok_or("usage: windey inspect|run-demo FILE")?;
    let path = args.next().ok_or("missing file")?;
    if args.next().is_some() { return Err("extra arguments".into()); }
    let mut data = Vec::new();
    File::open(path).map_err(|e|e.to_string())?.take((windey::pe::MAX_FILE+1) as u64)
        .read_to_end(&mut data).map_err(|e|e.to_string())?;
    match mode.to_str() {
        Some("inspect") => println!("{:?}",windey::pe::inspect(&data)?),
        Some("run-demo") => println!("{}",windey::pe::execute(&data)?),
        _ => return Err("unsupported mode".into()),
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() { eprintln!("windey: {e}"); std::process::exit(2); }
}
