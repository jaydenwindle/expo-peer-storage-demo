uniffi::setup_scaffolding!();

use iroh::{Endpoint, protocol::Router};
use iroh_blobs::{ALPN, net_protocol::Blobs};
use std::sync::OnceLock;
use tokio::{
    sync::{Mutex, oneshot},
    task::JoinHandle,
};

static ROUTER_HANDLE: OnceLock<Mutex<Option<JoinHandle<()>>>> = OnceLock::new();
static ROUTER_STOP: OnceLock<Mutex<Option<oneshot::Sender<()>>>> = OnceLock::new();

#[uniffi::export]
pub async fn start() {
    // Panic if the server is already running.
    if ROUTER_HANDLE.get().is_some() {
        panic!("Server already started");
    }

    // Bind the endpoint or panic.
    let endpoint = Endpoint::builder()
        .discovery_n0()
        .bind()
        .await
        .expect("failed to bind endpoint");

    let blobs = Blobs::memory().build(&endpoint);
    let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();

    let router_fut = async move {
        // Spawn the router or panic.
        let router = Router::builder(endpoint)
            .accept(ALPN, blobs.clone())
            .spawn()
            .await
            .expect("failed to spawn router");
        // Wait for shutdown signal.
        let _ = shutdown_rx.await;
        router.shutdown().await.expect("failed to shutdown router");
    };

    // Spawn the router future.
    let handle = tokio::spawn(router_fut);

    ROUTER_HANDLE
        .set(Mutex::new(Some(handle)))
        .expect("failed to set router handle");

    ROUTER_STOP
        .set(Mutex::new(Some(shutdown_tx)))
        .expect("failed to set shutdown sender");
}

#[uniffi::export]
pub async fn stop() {
    // If we have a shutdown sender, send the shutdown signal.
    if let Some(mutex_tx) = ROUTER_STOP.get() {
        let mut tx_opt = mutex_tx.lock().await;
        if let Some(tx) = tx_opt.take() {
            let _ = tx.send(());
        }
    }

    // Await the background router task.
    if let Some(mutex_handle) = ROUTER_HANDLE.get() {
        let mut handle_opt = mutex_handle.lock().await;
        if let Some(handle) = handle_opt.take() {
            handle.await.expect("failed to await router handle");
        }
    }
}

#[uniffi::export]
pub fn greet(who: String) -> String {
    format!("Hello, {who}!")
}
