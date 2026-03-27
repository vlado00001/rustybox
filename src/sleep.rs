use std::thread::sleep as thread_sleep;
use std::time::Duration;

pub(crate) fn sleep(arguments: &[String]) {
    if arguments.len() == 0 {
        println!("sleep: missing time argument");
        println!("usage: sleep -s SECONDS | -m MILLISECONDS");
        return;
    }

    let mut duration = Duration::from_secs(0);
    let mut i = 0;

    while i < arguments.len() {
        match arguments[i].as_str() {
            "-s" | "--seconds" => {
                if let Some(val) = arguments.get(i + 1) {
                    match val.parse::<u64>() {
                        Ok(sec) => duration += Duration::from_secs(sec),
                        Err(_) => {
                            println!("sleep: invalid seconds value '{}'", val);
                            return;
                        }
                    }
                    i += 1;
                } else {
                    println!("sleep: missing seconds value after '{}'", arguments[i]);
                    return;
                }
            }
            "-m" | "--milliseconds" => {
                if let Some(val) = arguments.get(i + 1) {
                    match val.parse::<u64>() {
                        Ok(ms) => duration += Duration::from_millis(ms),
                        Err(_) => {
                            println!("sleep: invalid milliseconds value '{}'", val);
                            return;
                        }
                    }
                    i += 1;
                } else {
                    println!("sleep: missing milliseconds value after '{}'", arguments[i]);
                    return;
                }
            }
            _ => {
                println!("sleep: unknown option '{}'", arguments[i]);
                return;
            }
        }
        i += 1;
    }

    if duration.as_secs() == 0 && duration.subsec_millis() == 0 {
        println!("sleep: duration not specified");
    } else {
        thread_sleep(duration);
    }
}
