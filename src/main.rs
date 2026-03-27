mod echo;
mod cat;
mod ls;
mod pwd;
mod date;
mod env;
mod head;
mod tail;
mod ln;
mod grep;
mod mkdir;
mod touch;
mod rmdir;
mod mv;
mod time;
mod sleep;
mod wc;
mod stat;
mod chown;
mod chmod;
mod cp;
mod rm;

fn main() {
    // Retrieves the list of arguments
    let arguments: Vec<String> = std::env::args().collect();
    let command: &String = match arguments.get(1) {
        None => {
            return
        },
        Some(command) => command,
    };

    // Checks what command the user specified
    match command.as_str() {
        "echo" => echo::echo(&arguments[2..]),
        "cat" => cat::cat(&arguments[2..]),
        "pwd" => pwd::pwd(),
        "date" => date::date(&arguments[2..]),
        "env" => env::env(),
        "head" => head::head(&arguments[2..]),
        "tail" => tail::tail(&arguments[2..]),
        "ls" => ls::ls(&arguments[2..]),
        "ln" => ln::ln(&arguments[2..]),
        "grep" => grep::grep(&arguments[2..]),
        "mkdir" => mkdir::mkdir(&arguments[2..]),
        "touch" => touch::touch(&arguments[2..]),
        "mv" => mv::mv(&arguments[2..]),
        "rmdir" => rmdir::rmdir(&arguments[2..]),
        "time" => time::time(&arguments[2..]),
        "sleep" => sleep::sleep(&arguments[2..]),
        "wc" => wc::wc(&arguments[2..]),
        "stat" => stat::stat(&arguments[2..]),
        "chown" => chown::chown(&arguments[2..]),   // Incomplete
        "chmod" => chmod::chmod(&arguments[2..]),
        "cp" => cp::cp(&arguments[2..]),   // Incomplete
        "rm" => rm::rm(&arguments[2..]),
        _ => {
            println!("\nAvailable commands:\n[ echo | ls | ln | cat |\
             chmod | chown | cp | date | env | grep | head | mkdir |\
             mv | pwd | rm | rmdir | sleep | stat | tail | time | touch | wc ]");
            println!();
        },
    }
}
