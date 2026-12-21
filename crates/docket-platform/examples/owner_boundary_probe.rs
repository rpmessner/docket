//! Scratch-only probe. Never install in the owner environment.
#[cfg(all(feature = "client", target_os = "linux"))]
fn main() -> std::io::Result<()> {
    use docket_platform::owner_boundary::{Verdict, check};
    use std::{io::Write, path::Path};

    let checkout = Path::new("/var/lib/docket-phone/owner/projects/fixture");
    let common = std::env::args_os()
        .nth(1)
        .map_or_else(|| checkout.join(".git"), Into::into);
    match check(checkout, &common) {
        Verdict::NotProved(reason) => writeln!(std::io::stdout(), "NOT PROVED: {reason}"),
        Verdict::Proved => {
            writeln!(std::io::stdout(), "PROVED: ready for fixture input")?;
            let mut input = String::new();
            std::io::stdin().read_line(&mut input)?;
            if input.trim() == "fixture" && check(checkout, &common) == Verdict::Proved {
                let store = common.join("docket");
                docket_platform::write_private_atomic(
                    &store,
                    &store.join("record"),
                    b"written by owner\n",
                )?;
                writeln!(std::io::stdout(), "FIXTURE SAVED")?;
            }
            Ok(())
        }
    }
}

#[cfg(not(all(feature = "client", target_os = "linux")))]
fn main() {}
