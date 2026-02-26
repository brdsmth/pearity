use std::{path::PathBuf, sync::Arc};
use pearity_core::{LocalStore, RefStore, RunIndex};

#[derive(Clone)]
pub struct AppState {
    pub pearity_dir: PathBuf,
    pub store: Arc<LocalStore>,
    pub ref_store: Arc<RefStore>,
    pub index: Arc<RunIndex>,
}

impl AppState {
    pub fn new(pearity_dir: PathBuf) -> Self {
        let store = Arc::new(LocalStore::new(&pearity_dir));
        let ref_store = Arc::new(RefStore::new(&pearity_dir));
        let index = Arc::new(RunIndex::new(&pearity_dir));
        Self { pearity_dir, store, ref_store, index }
    }
}
