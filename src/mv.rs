use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn mv(arguments: &[String]) {
    if arguments.len() != 2 {
        println!("Usage: mv <source> <destination>");
        return;
    }

    let src = Path::new(&arguments[0]);
    let dest = Path::new(&arguments[1]);

    if !src.exists() {
        println!("mv: cannot stat '{}': No such file or directory", src.display());
        return;
    }

    let final_dest: PathBuf;

    if dest.is_dir() {
        if let Some(filename) = src.file_name() {
            final_dest = dest.join(filename);
        } else {
            println!("mv: invalid source path");
            return;
        }
    } else {
        final_dest = dest.to_path_buf();
    }

    if let Err(err) = fs::rename(src, &final_dest) {
        println!("mv: cannot move '{}': {}", src.display(), err);
    }
}
