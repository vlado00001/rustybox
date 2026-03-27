use std::env::*;

pub(crate) fn pwd() {
    let path = current_dir().unwrap();
    println!("{}", path.display());
}

