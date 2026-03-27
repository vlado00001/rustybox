use std::fs::File;
use std::io::BufReader;
use std::io::prelude::*;

pub(crate) fn cat(arguments: &[String]) {
    for argument in arguments.iter() {
        println!("===> {} <===", argument);
        let file = match File::open(argument) {
            Ok(f) => f,
            Err(msg) =>  {
                println!("cat: cannot open file '{}': {}", argument, msg);
                continue;
            },
        };
        let reader: BufReader<File> = BufReader::new(file);

        for line in reader.lines() {
            println!("{}", line.unwrap());
        }
    }
}
