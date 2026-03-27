use std::process::Command;
use std::time::*;

pub(crate) fn time(arguments: &[String]) {
    if arguments.is_empty() {
        println!("time: missing command");
        return;
    }

    let cmd = &arguments[0];
    let args = &arguments[1..];

    let start = Instant::now();

    let status = Command::new(cmd)
        .args(args)
        .status();

    let elapsed = start.elapsed();

    match status {
        Ok(s) => {
            if !s.success() {
                println!("Command exited with status: {}", s);
            }
        }
        Err(e) => {
            println!("time: failed to execute '{}': {}", cmd, e);
            return;
        }
    }

    println!("Elapsed: {:.5?}", elapsed);
}
