use korg_01w_core::{detect_format, ContainerFormat};
use std::env;
use std::fs;
use std::process;

fn print_help() {
    println!("korg-01w");
    println!();
    println!("Usage:");
    println!("  korg-01w inspect <file>");
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 || args[1] != "inspect" {
        print_help();
        process::exit(2);
    }

    let path = &args[2];
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!("Cannot read {path}: {error}");
            process::exit(1);
        }
    };

    let format = detect_format(&bytes)
        .map(|format| match format {
            ContainerFormat::Disk => "01/W disk image",
            ContainerFormat::SysEx => "01/W SysEx",
        })
        .unwrap_or("unknown");

    println!("file: {path}");
    println!("size: {} bytes", bytes.len());
    println!("format: {format}");
}
