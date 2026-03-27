pub(crate) fn echo(arguments: &[String]) {
    let mut start_index = 0;
    let mut has_newline = 1;
    if let Some(argument) = arguments.get(0) {
        if argument == "-n" || argument == "--no-newline" {
            start_index = 1;
            has_newline = 0;
        }
    }
    print!("{}", arguments[start_index..].join(" "));
    if has_newline == 1 {
        println!(); 
    }
}
