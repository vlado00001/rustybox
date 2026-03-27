use std::fs;
use std::os::unix::fs::MetadataExt;
use chrono::{DateTime, Local};

pub(crate) fn stat(arguments: &[String]) {
    if arguments.is_empty() {
        println!("stat: missing file operand");
        return;
    }

    for filename in arguments {
        let metadata = match fs::metadata(filename) {
            Ok(m) => m,
            Err(e) => {
                println!("stat: cannot access '{}': {}", filename, e);
                continue;
            }
        };

        println!("File: {}", filename);

        let file_type = if metadata.is_dir() {
            "directory"
        } else if metadata.is_file() {
            "regular file"
        } else if metadata.file_type().is_symlink() {
            "symlink"
        } else {
            "other"
        };
        println!("Type: {}", file_type);

        let mode = metadata.mode();
        println!("Permissions: {:o}", mode & 0o7777);

        println!("UID: {}, GID: {}", metadata.uid(), metadata.gid());

        println!("Size: {} bytes", metadata.len());

        let accessed: DateTime<Local> = DateTime::from(metadata.accessed().unwrap_or_else(|_| std::time::SystemTime::UNIX_EPOCH));
        let modified: DateTime<Local> = DateTime::from(metadata.modified().unwrap_or_else(|_| std::time::SystemTime::UNIX_EPOCH));
        let created: DateTime<Local> = DateTime::from(metadata.created().unwrap_or_else(|_| std::time::SystemTime::UNIX_EPOCH));

        println!("Access:   {}", accessed.format("%Y-%m-%d %H:%M:%S"));
        println!("Modify:   {}", modified.format("%Y-%m-%d %H:%M:%S"));
        println!("Change:   {}", created.format("%Y-%m-%d %H:%M:%S"));

        println!();
    }
}
