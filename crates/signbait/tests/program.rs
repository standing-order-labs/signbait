use signbait::{find, Program, Signer};
use std::time::{Duration, Instant};

/// Package runners and test servers do this. Without a limit the run would never end.
#[test]
fn a_program_that_leaves_something_running_does_not_block_the_run() {
    let leaves: &[&str] = match cfg!(windows) {
        true => &["cmd", "/c", "start /b ping -n 30 127.0.0.1"],
        false => &["sh", "-c", "sleep 30 & exit 0"],
    };
    let command = leaves.iter().map(ToString::to_string).collect();
    let mut program = Program::new(command, Duration::from_secs(2));
    let request = find("raised-price").unwrap().request(0);
    let start = Instant::now();
    let error = program.answer(&request).unwrap_err();
    assert!(error.0.contains("keeps its output open"), "{error}");
    assert!(start.elapsed().as_secs() < 15);
}
