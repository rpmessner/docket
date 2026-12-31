use std::{fs::File, io::Write as _, path::Path};

pub(super) fn write(path: impl AsRef<Path>, data: impl AsRef<[u8]>) {
    File::create(path.as_ref())
        .and_then(|mut file| file.write_all(data.as_ref()))
        .unwrap_or_else(|error| panic!("write fixture {}: {error}", path.as_ref().display()));
}
