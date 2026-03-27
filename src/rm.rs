use std::fs;
use std::path::Path;

pub(crate) fn rm(arguments: &[String]) {
    if arguments.is_empty() {
        println!("rm: missing operand");
        println!("usage: rm [-d|-r] <file|directory>...");
        return;
    }

    let mut recursive = false;
    let mut dir_only = false;
    let mut args_start = 0;

    if let Some(flag) = arguments.get(0) {
        match flag.as_str() {
            "-r" | "--recursive" => {
                recursive = true;
                args_start = 1;
            }
            "-d" | "--dir" => {
                dir_only = true;
                args_start = 1;
            }
            _ => {}
        }
    }

    if arguments.len() <= args_start {
        println!("rm: missing file operand");
        return;
    }

    for path_str in &arguments[args_start..] {
        let path = Path::new(path_str);

        if !path.exists() {
            println!("rm: cannot remove '{}': No such file or directory", path.display());
            continue;
        }

        if path.is_dir() {
            if recursive {
                if let Err(err) = fs::remove_dir_all(path) {
                    println!("rm: failed to remove '{}': {}", path.display(), err);
                }
            } else if dir_only {
                if let Err(err) = fs::remove_dir(path) {
                    println!("rm: failed to remove '{}': {}", path.display(), err);
                }
            } else {
                println!("rm: '{}' is a directory (use -r to remove)", path.display());
            }
        } else {
            if let Err(err) = fs::remove_file(path) {
                println!("rm: failed to remove '{}': {}", path.display(), err);
            }
        }
    }
}
