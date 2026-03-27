use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

pub(crate) fn chmod(args: &[String]) {
    if args.len() < 2 {
        println!("usage: chmod <mode> <file>...");
        return;
    }

    let mode_str = &args[0];

    let mode = match u32::from_str_radix(mode_str, 8) {
        Ok(m) => m,
        Err(_) => {
            println!("chmod: invalid mode '{}'", mode_str);
            return;
        }
    };

    for file in &args[1..] {
        if !Path::new(file).exists() {
            println!("chmod: cannot access '{}': No such file", file);
            continue;
        }

        let permissions = fs::Permissions::from_mode(mode);

        if let Err(err) = fs::set_permissions(file, permissions) {
            println!("chmod: failed to set permissions for '{}': {}", file, err);
        }
    }
}
