uniffi::setup_scaffolding!();

use core::fmt;
use std::path::PathBuf;

use iroh::{Endpoint, protocol::Router};
use iroh_blobs::{
    net_protocol::Blobs,
    rpc::client::blobs::{MemClient, WrapOption},
    store::{ExportFormat, ExportMode},
    ticket::BlobTicket,
    util::SetTagOption,
};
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
    blobs_client: Mutex<Option<MemClient>>,
}

#[uniffi::export]
impl PeerStorageClient {
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self {
            router: Mutex::new(None),
            blobs_client: Mutex::new(None),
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

        let mut router_guard = self.router.lock().await;
        *router_guard = Some(router);

        let mut blobs_guard = self.blobs_client.lock().await;
        *blobs_guard = Some(blobs.client().clone());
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

    /// Sends a file.
    ///
    /// Given a file path as a string, this async method will hash the file (keeping it in place)
    /// and return a ticket string. The ticket can then be used to download the file.
    ///
    /// # Errors
    ///
    /// Returns a `PeerStorageError` if any operation fails.
    pub async fn send(&self, filename: String) -> Result<String, PeerStorageError> {
        // Parse the input filename and get the absolute path.
        let path: PathBuf = filename
            .parse::<PathBuf>()
            .map_err(|e| PeerStorageError::RouterError(e.to_string()))?;

        // Retrieve the blobs client.
        let blobs_client_guard = self.blobs_client.lock().await;
        let client = blobs_client_guard.as_ref().ok_or_else(|| {
            PeerStorageError::RouterError("Blobs client not initialized".to_string())
        })?;

        // Add the file from the given path.
        let blob = client
            .add_from_path(path, true, SetTagOption::Auto, WrapOption::NoWrap)
            .await
            .map_err(|e| PeerStorageError::RouterError(e.to_string()))?
            .finish()
            .await
            .map_err(|e| PeerStorageError::RouterError(e.to_string()))?;

        // Retrieve the router to get the node id.
        let router_guard = self.router.lock().await;
        let router = router_guard
            .as_ref()
            .ok_or_else(|| PeerStorageError::RouterError("Router not initialized".to_string()))?;
        let node_id = router.endpoint().node_id();

        // Create a BlobTicket.
        let ticket = BlobTicket::new(node_id.into(), blob.hash, blob.format)
            .map_err(|e| PeerStorageError::RouterError(e.to_string()))?;

        Ok(ticket.to_string())
    }

    /// Receives a file.
    ///
    /// Given a ticket (as a string) and a destination file path, this async method
    /// downloads the file and exports it to the specified location.
    ///
    /// # Errors
    ///
    /// Returns a `PeerStorageError` if any operation fails.
    pub async fn receive(
        &self,
        ticket_str: String,
        filename: String,
    ) -> Result<(), PeerStorageError> {
        let path: PathBuf = filename
            .parse::<PathBuf>()
            .map_err(|e| PeerStorageError::RouterError(e.to_string()))?;
        let ticket: BlobTicket = ticket_str
            .parse::<BlobTicket>()
            .map_err(|e| PeerStorageError::RouterError(e.to_string()))?;

        let blobs_client_guard = self.blobs_client.lock().await;
        let client = blobs_client_guard.as_ref().ok_or_else(|| {
            PeerStorageError::RouterError("Blobs client not initialized".to_string())
        })?;

        // Download the file.
        client
            .download(ticket.hash(), ticket.node_addr().clone())
            .await
            .map_err(|e| PeerStorageError::RouterError(e.to_string()))?
            .finish()
            .await
            .map_err(|e| PeerStorageError::RouterError(e.to_string()))?;

        // Export (copy) the file to the destination.
        client
            .export(ticket.hash(), path, ExportFormat::Blob, ExportMode::Copy)
            .await
            .map_err(|e| PeerStorageError::RouterError(e.to_string()))?
            .finish()
            .await
            .map_err(|e| PeerStorageError::RouterError(e.to_string()))?;

        Ok(())
    }
}
