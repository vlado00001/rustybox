use chrono::*;

pub(crate) fn date(arguments: &[String]) {
    let mut utc = false;
    if let Some(argument) = arguments.get(0) {
        if argument == "-u" || argument == "--utc" {
            utc = true;
        }
    }
    if utc == false {
        let dt = Local::now();
        println!("{}", dt);
    } else {
        let dt = Utc::now();
        println!("{}", dt);
    }
}