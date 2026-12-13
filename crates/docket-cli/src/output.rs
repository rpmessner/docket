//! All terminal output is written through locked handles with propagated errors.
use std::io::{self, Write};

pub(crate) fn version() -> io::Result<()> {
    writeln!(io::stdout().lock(), "docket {}", env!("CARGO_PKG_VERSION"))
}
