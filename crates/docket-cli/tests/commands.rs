#![cfg(unix)]

#[cfg(test)]
#[path = "support/child.rs"]
mod child;
#[cfg(test)]
#[path = "support/fixture_io.rs"]
mod fixture_io;
#[cfg(test)]
#[path = "support/pty.rs"]
mod pty;

#[cfg(test)]
#[path = "commands/board.rs"]
mod board;
#[cfg(test)]
#[path = "commands/branch.rs"]
mod branch;
#[cfg(test)]
#[path = "commands/capacity.rs"]
mod capacity;
#[cfg(test)]
#[path = "commands/fixture.rs"]
mod fixture;
#[cfg(test)]
#[path = "commands/read.rs"]
mod read;
