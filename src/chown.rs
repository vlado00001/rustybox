// use std::fs;
// use std::os::unix::fs::chown as chown_sys;
use std::path::Path;

pub(crate) fn chown(args: &[String]) {
    if args.len() < 2 {
        println!("usage: chown <user> <file>...");
        return;
    }

    let _user = &args[0];

    for file in &args[1..] {
        if !Path::new(file).exists() {
            println!("chown: cannot stat '{}': No such file", file);
            continue;
        }
    }
}
