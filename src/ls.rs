use std::fs;
use std::path::Path;
use chrono::{DateTime, Local};
use std::os::unix::fs::{MetadataExt, PermissionsExt};

pub(crate) fn ls(args: &[String]) {
    let mut show_all = false;
    let mut recursive = false;
    let mut long_listing = false;

    let mut paths: Vec<String> = vec![];

    for arg in args {
        match arg.as_str() {
            "-a" | "--all" => show_all = true,
            "-r" | "--recursive" => recursive = true,
            "-l" => long_listing = true,
            _ => paths.push(arg.clone()),
        }
    }

    if paths.is_empty() {
        paths.push(".".to_string());
    }

    for path in paths {
        ls_path(Path::new(&path), show_all, recursive, long_listing);
    }
}


fn ls_path(path: &Path, show_all: bool, recursive: bool, long_listing: bool) {
    if path.is_file() {
        print_entry(path, long_listing);
        return;
    }

    println!("{}:", path.display());

    let Ok(entries) = fs::read_dir(path) else {
        println!("ls: cannot access '{}'", path.display());
        return;
    };

    let mut dirs = vec![];

    for entry in entries {
        if let Ok(entry) = entry {
            let p = entry.path();
            let name = match entry.file_name().into_string() {
                Ok(n) => n,
                Err(_) => continue,
            };

            if !show_all && name.starts_with('.') {
                continue;
            }

            print_entry(&p, long_listing);

            if recursive && p.is_dir() && name != "." && name != ".." {
                dirs.push(p);
            }
        }
    }

    if recursive {
        for d in dirs {
            println!();
            ls_path(&d, show_all, recursive, long_listing);
        }
    }
}

fn print_entry(path: &Path, long_listing: bool) {
    if !long_listing {
        println!("{}", path.file_name().unwrap().to_string_lossy());
        return;
    }

    let Ok(metadata) = fs::metadata(path) else {
        return;
    };

    let file_type = if metadata.is_dir() { 'd' }
    else if metadata.file_type().is_symlink() { 'l' }
    else { '-' };

    let mode = metadata.permissions().mode();
    let perms = format!(
        "{}{}{}{}{}{}{}{}{}",
        if mode & 0o400 != 0 { 'r' } else { '-' },
        if mode & 0o200 != 0 { 'w' } else { '-' },
        if mode & 0o100 != 0 { 'x' } else { '-' },
        if mode & 0o040 != 0 { 'r' } else { '-' },
        if mode & 0o020 != 0 { 'w' } else { '-' },
        if mode & 0o010 != 0 { 'x' } else { '-' },
        if mode & 0o004 != 0 { 'r' } else { '-' },
        if mode & 0o002 != 0 { 'w' } else { '-' },
        if mode & 0o001 != 0 { 'x' } else { '-' },
    );

    let size = metadata.size();
    let modified: DateTime<Local> = DateTime::from(metadata.modified().unwrap());

    println!(
        "{}{} {:>8} {} {}",
        file_type,
        perms,
        size,
        modified.format("%b %d %H:%M"),
        path.file_name().unwrap().to_string_lossy()
    );
}
