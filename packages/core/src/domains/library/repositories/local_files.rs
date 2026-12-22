use std::sync::Arc;

use crate::domains::library::repositories::Source;
use crate::ports::accounts::Caller;

/// The sources on this machine.
pub trait LocalFiles: Send + Sync {
    /// The files `caller` keeps on the service.
    fn my_files(&self, caller: &Caller) -> Arc<dyn Source>;

    /// The folders of the server that are open to `caller`.
    fn folders(&self, caller: &Caller) -> Vec<Arc<dyn Source>>;
}
