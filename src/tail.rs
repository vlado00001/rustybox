use std::fs::File;
use std::io::BufReader;
use std::io::prelude::*;

pub(crate) fn tail(arguments: &[String]) {
    if arguments.len() == 0 {
        println!("tail: no arguments provided");
        return;
    }
    let mut no_lines = 10;
    let mut args_start = 0;
    if let Some(argument) = arguments.get(0) {
        if argument == "-n" || argument == "--number-of-lines" {
            if let Some(num_arg) = arguments.get(1) {
                no_lines = match num_arg.parse::<usize>() {
                    Ok(n) => n,
                    Err(_) => {
                        println!("tail: invalid number '{}'", num_arg);
                        return;
                    }
                };
                args_start = 2;
            }
        }
    }

    for argument in arguments[args_start..].iter() {
        println!("===> {} <===", argument);
        let file = match File::open(argument) {
            Ok(f) => f,
            Err(msg) => {
                println!("tail: cannot open file '{}': {}", argument, msg);
                continue;
            }
        };
        let reader = BufReader::new(file);
        let lines: Vec<String> = reader.lines().filter_map(Result::ok).collect();
        let start = lines.len().saturating_sub(no_lines);
        for line in &lines[start..] {
            println!("{}", line);
        }
    }
}
