//! Écoute des paquets de télémétrie binaire sur UDP et les affiche.
//!
//! `cargo run --example udp_binary --features udp`

use drew_connect::{BinaryDecoder, ConnectionWorker, UdpTransport};
use std::time::Duration;

fn main() -> std::io::Result<()> {
    let transport = UdpTransport::bind("0.0.0.0:9000")?;
    let worker = ConnectionWorker::spawn(transport, BinaryDecoder);

    println!("En écoute sur udp://0.0.0.0:9000 ...");

    loop {
        if let Some(packet) = worker.drain_latest() {
            println!("{packet:?}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}