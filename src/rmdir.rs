use std::fs::remove_dir;

pub(crate) fn rmdir(arguments: &[String]) {
    if arguments.len() == 0 {
        println!("rmdir: no directory name specified");
        return;
    }
    for dir in arguments {
        match remove_dir(dir) {
            Ok(_) => {}
            Err(msg) => {
                println!("rmdir: cannot remove directory '{}': {}", dir, msg);
            }
        }
    }
}

