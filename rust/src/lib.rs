uniffi::setup_scaffolding!();

use core::fmt;

use iroh::{Endpoint, protocol::Router};
use iroh_blobs::net_protocol::Blobs;
use std::sync::OnceLock;
use tokio::{runtime::Runtime, sync::Mutex};

static GLOBAL_RUNTIME: OnceLock<Runtime> = OnceLock::new();

fn get_global_runtime() -> &'static Runtime {
    GLOBAL_RUNTIME.get_or_init(|| Runtime::new().expect("Failed to create Tokio runtime"))
}

#[derive(Debug, uniffi::Object)]
pub enum PeerStorageError {
    EndpointError(String),
    RouterError(String),
}

impl fmt::Display for PeerStorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PeerStorageError::EndpointError(msg) => write!(f, "Endpoint error: {}", msg),
            PeerStorageError::RouterError(msg) => write!(f, "Router error: {}", msg),
        }
    }
}

#[derive(Debug, uniffi::Object)]
pub struct PeerStorageClient {
    router: Mutex<Option<Router>>,
}

#[uniffi::export]
impl PeerStorageClient {
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self {
            router: Mutex::new(None),
        }
    }

    /// The inner async implementation for starting the router.
    async fn inner_start(&self) -> Result<(), PeerStorageError> {
        let endpoint = Endpoint::builder()
            .discovery_n0()
            .bind()
            .await
            .map_err(|e| PeerStorageError::EndpointError(e.to_string()))?;

        let blobs = Blobs::memory().build(&endpoint);

        // Log the node_id
        let node_id = endpoint.node_id();
        println!("Node ID: {}", node_id);

        let router = iroh::protocol::Router::builder(endpoint)
            .accept(iroh_blobs::ALPN, blobs.clone())
            .spawn()
            .await
            .map_err(|e| PeerStorageError::RouterError(e.to_string()))?;

        let mut guard = self.router.lock().await;
        *guard = Some(router);
        Ok(())
    }

    /// Starts the router process.
    ///
    /// This async method creates the endpoint, initializes the in‑memory blobs protocol,
    /// and spawns the router that handles blob connections.
    ///
    /// # Errors
    ///
    /// Returns a `PeerStorageError` if any step fails.
    pub async fn start(&self) -> Result<(), PeerStorageError> {
        // If no runtime is running, we use our global runtime.
        if tokio::runtime::Handle::try_current().is_err() {
            get_global_runtime().block_on(self.inner_start())
        } else {
            self.inner_start().await
        }
    }

    /// The inner async implementation for stopping the router.
    async fn inner_stop(&self) -> Result<(), PeerStorageError> {
        let mut guard = self.router.lock().await;
        if let Some(router) = guard.take() {
            router
                .shutdown()
                .await
                .map_err(|e| PeerStorageError::RouterError(e.to_string()))?;
        }
        Ok(())
    }

    /// Shuts down the router process.
    ///
    /// This async method gracefully shuts down the router that was started.
    ///
    /// # Errors
    ///
    /// Returns a `PeerStorageError` if shutdown fails.
    pub async fn stop(&self) -> Result<(), PeerStorageError> {
        if tokio::runtime::Handle::try_current().is_err() {
            get_global_runtime().block_on(self.inner_stop())
        } else {
            self.inner_stop().await
        }
    }
}
