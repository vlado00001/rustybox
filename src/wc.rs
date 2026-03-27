use std::fs::File;
use std::io::*;

pub(crate) fn wc(arguments: &[String]) {
    if arguments.is_empty() {
        println!("wc: missing file operand");
        return;
    }

    let mut count_lines = false;
    let mut count_words = false;
    let mut count_bytes = false;

    let mut files_start = 0;
    for (i, arg) in arguments.iter().enumerate() {
        if arg == "-l" || arg == "--lines" {
            count_lines = true;
        } else if arg == "-w" || arg == "--words" {
            count_words = true;
        } else if arg == "-c" || arg == "--bytes" {
            count_bytes = true;
        } else {
            files_start = i;
            break;
        }
    }

    if !count_lines && !count_words && !count_bytes {
        count_lines = true;
        count_words = true;
        count_bytes = true;
    }

    let mut total_lines = 0;
    let mut total_words = 0;
    let mut total_bytes = 0;

    for filename in &arguments[files_start..] {
        let file = match File::open(filename) {
            Ok(f) => f,
            Err(msg) => {
                println!("wc: cannot open file '{}': {}", filename, msg);
                continue;
            }
        };

        let reader = BufReader::new(file);

        let mut lines_count = 0;
        let mut words_count = 0;
        let mut bytes_count = 0;

        for line in reader.lines() {
            let line = match line {
                Ok(l) => l,
                Err(_) => continue,
            };

            lines_count += 1;
            words_count += line.split_whitespace().count();
            bytes_count += line.len() + 1;
        }

        total_lines += lines_count;
        total_words += words_count;
        total_bytes += bytes_count;

        if count_lines {
            print!("{} lines \t", lines_count);
        }
        if count_words {
            print!("{} words \t", words_count);
        }
        if count_bytes {
            print!("{} bytes \t", bytes_count);
        }
        println!("\t<=== {}", filename);
    }

    if arguments[files_start..].len() > 1 {
        if count_lines {
            print!("{} lines \t", total_lines);
        }
        if count_words {
            print!("{} words \t", total_words);
        }
        if count_bytes {
            print!("{} bytes \t", total_bytes);
        }
        println!("\t[ total ]");
    }
}
