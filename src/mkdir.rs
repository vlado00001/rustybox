use std::fs::create_dir;

pub(crate) fn mkdir(arguments: &[String]) {
    if arguments.len() == 0 {
        println!("mkdir: no directory name specified");
        return;
    }
    for dir in arguments {
        match create_dir(dir) {
            Ok(_) => {}
            Err(msg) => {
                println!("mkdir: cannot create directory '{}': {}", dir, msg);
            }
        }
    }
}
