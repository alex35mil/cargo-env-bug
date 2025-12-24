use std::process::Command;

fn main() {
    // Just to ensure ring is linked
    let _rng = ring::rand::SystemRandom::new();

    println!("CLI: spawning cargo to run worker...");

    let status = Command::new("cargo")
        .args(["run", "--bin", "worker"])
        .status()
        .expect("failed to run cargo");

    std::process::exit(status.code().unwrap_or(1));
}