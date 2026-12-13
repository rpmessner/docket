mod output;

use std::{env, io};

fn main() -> io::Result<()> {
    let mut arguments = env::args_os().skip(1);
    match (arguments.next(), arguments.next()) {
        (Some(argument), None) if argument == "--version" => output::version(),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: docket --version",
        )),
    }
}
