use std::fs::File;
use std::path::Path;
use std::time::SystemTime;
use filetime::{set_file_atime, set_file_mtime, FileTime};

pub(crate) fn touch(arguments: &[String]) {
    if arguments.is_empty() {
        println!("touch: missing file operand");
        return;
    }

    let mut update_access = false;
    let mut update_modify = false;
    let mut no_create = false;

    let mut files_start = 0;

    for (i, arg) in arguments.iter().enumerate() {
        match arg.as_str() {
            "-a" | "--access" => update_access = true,
            "-m" | "--modify" => update_modify = true,
            "-c" | "--no-create" => no_create = true,
            _ => {
                files_start = i;
                break;
            }
        }
    }

    if !update_access && !update_modify {
        update_access = true;
        update_modify = true;
    }

    for filename in &arguments[files_start..] {
        let path = Path::new(filename);

        if !path.exists() {
            if no_create {
                println!("touch: '{}' does not exist, skipping due to -c", filename);
                continue;
            }
            if let Err(err) = File::create(path) {
                println!("touch: failed to create '{}': {}", filename, err);
                continue;
            }
        }

        let now = SystemTime::now();
        let ft_now = FileTime::from_system_time(now);

        if update_access {
            if let Err(err) = set_file_atime(path, ft_now) {
                println!("touch: failed to update access time '{}': {}", filename, err);
            }
        }
        if update_modify {
            if let Err(err) = set_file_mtime(path, ft_now) {
                println!("touch: failed to update modification time '{}': {}", filename, err);
            }
        }
    }
}
