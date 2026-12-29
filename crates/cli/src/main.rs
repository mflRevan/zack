fn main() {
    // Windows gives the main thread only 1 MB of stack: run on a thread with room to spare.
    let code = std::thread::Builder::new()
        .stack_size(zack_cli::STACK)
        .spawn(zack_cli::run_cli)
        .expect("main thread")
        .join()
        .unwrap_or(101);
    std::process::exit(code);
}
