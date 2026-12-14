use std::collections::HashMap;
use std::sync::Mutex;

use cr_app::package::{PackageEntry, PackageReader};
use cr_app::ports::{FileStore, ProgressSink, RelPath, StoreError};

#[allow(dead_code)]
pub struct MemoryPackage {
    files: HashMap<String, Vec<u8>>,
    fail_on_path: Option<String>,
}

#[allow(dead_code)]
impl MemoryPackage {
    pub fn new(files: Vec<(String, Vec<u8>)>) -> Self {
        Self {
            files: files.into_iter().collect(),
            fail_on_path: None,
        }
    }

    pub fn with_fail_on_path(mut self, path: &str) -> Self {
        self.fail_on_path = Some(path.to_string());
        self
    }
}

impl PackageReader for MemoryPackage {
    fn entries(&self) -> Result<Vec<PackageEntry>, cr_app::package::PackageError> {
        let mut entries: Vec<PackageEntry> = self
            .files
            .iter()
            .map(|(path, data)| {
                Ok(PackageEntry {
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
        if let Some(fail_path) = &self.fail_on_path
            && path.as_str() == fail_path
        {
            return Err(cr_app::package::PackageError::UnsafePath(
                cr_domain::path::PathError::Traversal(path.as_str().to_string()),
            ));
        }
        if path.as_str().contains("..")
            || path.as_str().starts_with('/')
            || path.as_str().starts_with("C:")
        {
            return Err(cr_app::package::PackageError::UnsafePath(
                cr_domain::path::PathError::Traversal(path.as_str().to_string()),
            ));
        }
        self.files
            .get(path.as_str())
            .cloned()
            .ok_or_else(|| cr_app::package::PackageError::NotFound(path.as_str().to_string()))
    }
}

pub struct MemoryStore {
    pub written: Mutex<HashMap<String, Vec<u8>>>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self {
            written: Mutex::new(HashMap::new()),
        }
    }
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl FileStore for MemoryStore {
    fn write(&self, path: &RelPath, contents: &[u8]) -> Result<(), StoreError> {
        self.written
            .lock()
            .unwrap()
            .insert(path.as_str().to_string(), contents.to_vec());
        Ok(())
    }
}

pub struct MemorySink {
    events: Mutex<Vec<cr_app::ports::ProgressEvent>>,
}

impl MemorySink {
    pub fn new() -> Self {
        Self {
            events: Mutex::new(Vec::new()),
        }
    }
}

impl Default for MemorySink {
    fn default() -> Self {
        Self::new()
    }
}

impl MemorySink {
    #[allow(dead_code)]
    pub fn events(&self) -> Vec<cr_app::ports::ProgressEvent> {
        self.events.lock().unwrap().clone()
    }
}

impl ProgressSink for MemorySink {
    fn report(&self, event: cr_app::ports::ProgressEvent) {
        self.events.lock().unwrap().push(event);
    }
}
