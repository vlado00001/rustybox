use std::env::*;

pub(crate) fn env() -> () {
    let env_vars = vars();
    for (key, val) in env_vars {
        println!("{} = {}", key, val);
    }
}