use std::env;

fn usage() {
    println!("usage:");
    println!("  checksum <address>");
    println!("  verify <address>");
    println!("  batch");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
        std::process::exit(2);
    }
    println!("not implemented");
}
