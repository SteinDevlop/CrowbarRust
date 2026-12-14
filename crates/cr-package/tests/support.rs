use std::collections::HashMap;

use cr_app::package::*;
use cr_app::ports::RelPath;
use cr_domain::path::PathError;

pub struct MemoryPackage {
    files: HashMap<String, Vec<u8>>,
}

impl MemoryPackage {
    pub fn new(files: Vec<(String, Vec<u8>)>) -> Self {
        Self {
            files: files.into_iter().collect(),
        }
    }
}

impl cr_app::package::PackageReader for MemoryPackage {
    fn entries(&self) -> Result<Vec<cr_app::package::PackageEntry>, cr_app::package::PackageError> {
        let mut entries: Vec<cr_app::package::PackageEntry> = self
            .files
            .iter()
            .map(|(path, data)| {
                Ok(cr_app::package::PackageEntry {
                    path: RelPath::new(path).unwrap(),
                    size: data.len() as u64,
                    crc32: cr_domain::ids::Checksum(0),
                })
            })
            .collect::<Result<_, _>>()?;
        entries.sort_by(|a, b| a.path.as_str().cmp(b.path.as_str()));
        Ok(entries)
    }

    fn read(&self, path: &RelPath) -> Result<Vec<u8>, cr_app::package::PackageError> {
        if path.as_str().contains("..")
            || path.as_str().starts_with('/')
            || path.as_str().starts_with("C:")
        {
            return Err(cr_app::package::PackageError::UnsafePath(
                PathError::Traversal(path.as_str().to_string()),
            ));
        }
        self.files
            .get(path.as_str())
            .cloned()
            .ok_or_else(|| cr_app::package::PackageError::NotFound(path.as_str().to_string()))
    }
}
