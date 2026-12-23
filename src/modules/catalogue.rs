//! Finds the readings among the files of a directory.

use std::io;
use std::path::{Path, PathBuf};

use super::{Diagnostic, Library, parse};
use crate::hermeneutic::Hermeneutic;

/// A file that is a reading, or was meant to be one.
#[derive(Debug)]
pub struct Entry {
    /// The path that selects the reading.
    pub path: PathBuf,
    /// The reading, or what is wrong with it.
    pub reading: Result<Hermeneutic, Diagnostic>,
}

/// Whether `path` has the extension of a module or a narration.
#[must_use]
pub fn is_source(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "hn")
}

/// The readings among the `.hn` files directly inside `directory`, in order of file name.
///
/// Narrations and modules with no `reading` line are left out. Each reading is loaded as `compile`
/// loads it, so its imports come from `directory` too. A `.hn` file that cannot be read is an entry
/// with a `read_error`, because it may be a reading.
///
/// # Errors
/// Returns an error if `directory` itself cannot be read.
pub fn readings(directory: &Path) -> io::Result<Vec<Entry>> {
    Ok(sources(directory)?.into_iter().filter_map(entry).collect())
}

/// The `.hn` files directly inside `directory`, in order of file name.
pub(super) fn sources(directory: &Path) -> io::Result<Vec<PathBuf>> {
    let mut paths = std::fs::read_dir(directory)?
        .map(|file| Ok(directory.join(file?.file_name())))
        .collect::<io::Result<Vec<_>>>()?;
    // A dangling link has no metadata. It is kept, so that its read error is reported.
    paths.retain(|path| is_source(path) && path.metadata().map_or(true, |data| data.is_file()));
    paths.sort();
    Ok(paths)
}

/// The entry for the file at `path`, unless it is something other than a reading.
fn entry(path: PathBuf) -> Option<Entry> {
    // When the text cannot be read, loading fails too and says why.
    if std::fs::read_to_string(&path).is_ok_and(|text| !parse::declares_reading(&text)) {
        return None;
    }
    let reading = if path.to_str().is_some() {
        Library::load_reading(&path, None)
    } else {
        let at = parse::start(&path.file_name().unwrap_or_default().to_string_lossy());
        Err(at.error("read_error", "the file name is not UTF-8"))
    };
    Some(Entry { path, reading })
}
