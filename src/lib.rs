// Copyright (C) 2026 Jorge Andre Castro
// GPL-2.0-or-later

//! # drew-connect
//!
//! **Agnostic and modular** telemetry I/O and decoding layer.
//!
//! The library is built around two completely independent traits:
//!
//! - [`Transport`]: a source of raw bytes (serial port, UDP socket, file,
//!   test mock, etc.)
//! - [`Decoder`]: converts those bytes into any packet type (the trait is
//!   generic over `Output`, so it knows nothing specific to telemetry)
//!
//! [`ConnectionWorker`] combines them in a background thread and exposes a
//! non-blocking channel. This separation means:
//!
//! - a transport can be replaced without changing the decoder (and vice
//!   versa)
//! - a proprietary format can be decoded without depending on JSON or
//!   `serde`
//! - tests can use a mock `Transport`/`Decoder` without real hardware
//!
//! ## Features
//!
//! | Feature  | Adds                     | Enables |
//! |----------|--------------------------|----------|
//! | `json`   | `serde`, `serde_json`    | `JsonDecoder`, `Serialize`/`Deserialize` derives for `TelemetryPacket` |
//! | `serial` | `serialport`             | `SerialTransport` (UART/USB) |
//! | `udp`    | *(nothing, std only)*   | `UdpTransport` (Wi-Fi/Ethernet) |
//!
//! [`BinaryDecoder`] is always available: it only depends on `core`/`std`,
//! and requires no feature.
//!
//! No features are enabled by default: add only those your binary needs.
//!
//! ## Minimal example
//!
//! ```no_run
//! # #[cfg(feature = "udp")]
//! # fn main() -> std::io::Result<()> {
//! use drew_connect::{ConnectionWorker, UdpTransport, BinaryDecoder};
//!
//! let transport = UdpTransport::bind("0.0.0.0:9000")?;
//! let worker = ConnectionWorker::spawn(transport, BinaryDecoder);
//!
//! if let Some(packet) = worker.try_recv() {
//!     println!("{packet:?}");
//! }
//! # Ok(())
//! # }
//! # #[cfg(not(feature = "udp"))]
//! # fn main() {}
//! ```
//!
//! ## Extending the library
//!
//! A custom decoder or transport does not need to live in this crate:
//! implement [`Decoder`] or [`Transport`] in your own code, then pass it to
//! [`ConnectionWorker::spawn`] just like any implementation provided here.

pub mod decoder;
pub mod transport;
pub mod worker;

pub use decoder::{BinaryDecoder, Decoder, TelemetryPacket};
#[cfg(feature = "json")]
pub use decoder::JsonDecoder;

pub use transport::Transport;
#[cfg(feature = "serial")]
pub use transport::SerialTransport;
#[cfg(feature = "udp")]
pub use transport::UdpTransport;

pub use worker::ConnectionWorker;