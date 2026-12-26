//! Asks the simulator's router over a local port, as a GitLab client would.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use tokio::net::TcpListener;

use factory_simulator::http_api::simulator_router::simulator_router;
use factory_simulator::http_api::simulator_state::SimulatorState;
use serde_json::Value;

/// Serves the simulator on a free local port and returns its address.
pub async fn serve_on_free_port(simulator_state: SimulatorState) -> SocketAddr {
    let tcp_listener: TcpListener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let simulator_address: SocketAddr = tcp_listener.local_addr().unwrap();
    tokio::spawn(axum::serve(tcp_listener, simulator_router(simulator_state)).into_future());
    simulator_address
}

/// The answer to one GET request.
pub struct RouterAnswer {
    /// The status line and the headers, one per line.
    pub head: String,
    pub body: String,
}

impl RouterAnswer {
    /// Asks for a path of the simulator. Blocks: call it outside the threads that serve.
    pub fn get(simulator_address: SocketAddr, path: &str) -> Self {
        let mut tcp_stream: TcpStream = TcpStream::connect(simulator_address).unwrap();
        write!(
            tcp_stream,
            "GET {path} HTTP/1.1\r\nHost: {simulator_address}\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut answer_text: String = String::new();
        tcp_stream.read_to_string(&mut answer_text).unwrap();
        let (head, body): (&str, &str) = answer_text.split_once("\r\n\r\n").unwrap();
        Self {
            head: head.to_string(),
            body: body.to_string(),
        }
    }

    pub fn status_line(&self) -> &str {
        self.head.lines().next().unwrap()
    }

    pub fn header(&self, header_name: &str) -> &str {
        self.head
            .lines()
            .find_map(|line: &str| line.strip_prefix(&format!("{header_name}: ")))
            .unwrap_or_else(|| panic!("no header {header_name} in {}", self.head))
    }

    pub fn listed_json(&self) -> Vec<Value> {
        serde_json::from_str(&self.body).unwrap_or_else(|error: serde_json::Error| {
            panic!("no JSON list in {}: {error}", self.body)
        })
    }
}
