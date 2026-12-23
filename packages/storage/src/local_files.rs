use std::path::PathBuf;
use std::sync::Arc;

use inkspace_core::{Caller, LocalFiles, Source, SourceId, SourceInfo, SourceKind};

use crate::folder_source::FolderSource;

/// A folder of the server that the operator listed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Folder {
    pub id: SourceId,
    pub name: String,
    pub path: PathBuf,
    pub is_writable: bool,
    /// `false` when only administrators see it.
    pub is_for_everyone: bool,
}

/// The sources on this machine: a folder per person, and the folders the operator listed.
#[derive(Clone, Debug)]
pub struct LocalStore {
    /// Holds one folder per person, named with their id.
    people: PathBuf,
    folders: Vec<Folder>,
    max_file_size: u64,
}

impl LocalStore {
    pub fn new(people: PathBuf, folders: Vec<Folder>, max_file_size: u64) -> Self {
        Self {
            people,
            folders,
            max_file_size,
        }
    }
}

impl LocalFiles for LocalStore {
    fn my_files(&self, caller: &Caller) -> Arc<dyn Source> {
        let info = SourceInfo {
            id: SourceId::my_files(),
            name: "Inkspace Storage".to_owned(),
            kind: SourceKind::MyFiles,
            account: None,
            address: None,
            is_writable: true,
        };
        let root = self.people.join(caller.user_id.to_string());
        Arc::new(FolderSource::new(info, root, self.max_file_size))
    }

    fn folders(&self, caller: &Caller) -> Vec<Arc<dyn Source>> {
        self.folders
            .iter()
            .filter(|folder| folder.is_for_everyone || caller.is_admin)
            .map(|folder| {
                let info = SourceInfo {
                    id: folder.id.clone(),
                    name: folder.name.clone(),
                    kind: SourceKind::Folder,
                    account: None,
                    // Where things are on the server concerns those who run it.
                    address: caller.is_admin.then(|| folder.path.display().to_string()),
                    is_writable: folder.is_writable,
                };
                Arc::new(FolderSource::new(
                    info,
                    folder.path.clone(),
                    self.max_file_size,
                )) as Arc<dyn Source>
            })
            .collect()
    }
}
