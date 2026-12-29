//! Where the files a diagram names come from: the table in a `<read>` and the
//! picture in an `<image>`. Python has no counterpart, since it always opens them
//! from disk. A build in the browser has no disk, so there the page supplies them.

/// Supplies the files a diagram names.
pub trait FileReader {
    /// The contents of the file at `path`, or None if it can't be read. `path` is
    /// the name in the source, after the `data/` prefix or external root that
    /// Python would add.
    fn read(&self, path: &str) -> Option<Vec<u8>>;
}

/// Reads from disk, relative to the working directory, like Python.
pub struct LocalFiles;

impl FileReader for LocalFiles {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        std::fs::read(path).ok()
    }
}
