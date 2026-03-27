use regex::Regex;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub(crate) fn grep(arguments: &[String]) {
    if arguments.len() < 2 {
        println!("Usage: grep <pattern> <file1> [file2 ...]");
        return;
    }

    let pattern = &arguments[0];

    let regex = match Regex::new(pattern) {
        Ok(r) => r,
        Err(err) => {
            println!("grep: invalid regex '{}': {}", pattern, err);
            return;
        }
    };

    let files = &arguments[1..];

    for file in files {
        println!("===> {} <===", file);
        let f = match File::open(file) {
            Ok(x) => x,
            Err(e) => {
                println!("grep: {}: {}", file, e);
                continue;
            }
        };

        let reader = BufReader::new(f);
        let mut cnt = 1;
        for line in reader.lines() {
            match line {
                Ok(l) => {
                    if regex.is_match(&l) {
                        println!(" [{}] {}", cnt, l);
                        cnt += 1;
                    }
                }
                Err(e) => println!("grep: error reading {}: {}", file, e),
            }
        }
    }
}
