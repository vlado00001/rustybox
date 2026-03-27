use std::os::unix::fs::symlink;
use std::fs::hard_link;

pub(crate) fn ln(arguments: &[String]) {
    let mut sym_link = false;
    if let Some(argument) = arguments.get(0) {
        if argument == "-s" || argument == "--symbolic" {
            sym_link = true;
        }
    }

    let file_args = if sym_link {
        &arguments[1..]
    } else {
        &arguments[..]
    };

    if file_args.len() != 2 {
        println!("ln: incorrect number of operands");
        return;
    }

    let src = &file_args[0];
    let dst = &file_args[1];

    let result = if sym_link {
        symlink(src, dst)
    } else {
        hard_link(src, dst)
    };

    if let Err(err) = result {
        println!("ln: failed to link '{}': {}", dst, err);
    }

}
