use std::{convert::Infallible, net::SocketAddr};

use bytes::Bytes;
use http_body_util::Full;
use hyper::{
    Request, Response, StatusCode, body::Incoming, header::CONTENT_TYPE, server::conn::http1,
    service::service_fn,
};
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;

use crate::store::MockStore;

pub fn spawn(addr: SocketAddr, store: MockStore) {
    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().expect("failed to create runtime");
        if let Err(err) = rt.block_on(run(addr, store)) {
            eprintln!("server error: {err}")
        }
    });
}

async fn run(addr: SocketAddr, store: MockStore) -> anyhow::Result<()> {
    let listener = TcpListener::bind(addr).await?;
    println!("Listening on http://{addr}");

    loop {
        let (stream, _) = listener.accept().await?;
        let io = TokioIo::new(stream);
        let store = store.clone();

        tokio::spawn(async move {
            let service = service_fn(move |req| {
                let store = store.clone();
                handle(req, store)
            });
            if let Err(err) = http1::Builder::new().serve_connection(io, service).await {
                eprintln!("connection error: {err}")
            }
        });
    }
}

async fn handle(
    req: Request<Incoming>,
    store: MockStore,
) -> Result<Response<Full<Bytes>>, Infallible> {
    let method = req.method().as_str();
    let path = req.uri().path();
    println!("{method} {path}");

    let (status, body) = match store.find(method, path) {
        Some(route) => (
            StatusCode::from_u16(route.status).unwrap_or(StatusCode::OK),
            route.body,
        ),
        None => (
            StatusCode::NOT_FOUND,
            format!(r#"{{"error":"no mock registered for {method} {path}"}}"#),
        ),
    };

    let response = Response::builder()
        .status(status)
        .header(CONTENT_TYPE, "application/json")
        .body(Full::new(Bytes::from(body)))
        .expect("valid response");
    Ok(response)
}
