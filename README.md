# drew-connect

[![Crates.io](https://img.shields.io/crates/v/drew-connect.svg)](https://crates.io/crates/drew-connect)
[![Downloads](https://img.shields.io/crates/d/drew-connect.svg)](https://crates.io/crates/drew-connect)
[![docs.rs](https://img.shields.io/docsrs/drew-connect)](https://docs.rs/drew-connect)
[![License](https://img.shields.io/crates/l/drew-connect.svg)](LICENSE)

An **agnostic and modular** telemetry I/O and decoding layer designed to connect embedded hardware to [drew-sim](https://github.com/jorgeandrecastro/drew-sim), or to any application that needs to read a byte stream in the background and retrieve decoded packets without blocking its main loop.

## The three building blocks

The library consists of three independently replaceable components:

| Component | Role | Provided implementations |
|--------|------|---------------------------|
| `Transport` | Provides raw bytes | `SerialTransport` (UART/USB), `UdpTransport` (Wi-Fi/Ethernet) |
| `Decoder` | Converts those bytes into a typed packet | `BinaryDecoder`, `JsonDecoder` (both produce `TelemetryPacket`) |
| `ConnectionWorker` | Runs `Transport` + `Decoder` in a thread and exposes a non-blocking channel | — |

`Transport` and `Decoder` are independent: `ConnectionWorker` is the only component that connects them. You can therefore change the transport without touching the decoder, and vice versa.

## Installation

No features are enabled by default; add only what you need:

```toml
[dependencies]
drew-connect = { version = "0.2", features = ["udp"] }
```

| Feature  | Adds                     | Enables |
|----------|--------------------------|----------|
| `json`   | `serde`, `serde_json`    | `JsonDecoder`, `Serialize`/`Deserialize` derives for `TelemetryPacket` |
| `serial` | `serialport`             | `SerialTransport` (UART/USB) |
| `udp`    | *(nothing, std only)*   | `UdpTransport` (Wi-Fi/Ethernet) |

`BinaryDecoder` and `TelemetryPacket` are always available, without a feature.

## Quick start

Three steps, regardless of the transport or format you choose:

**1. Open a transport**

```rust,no_run
use drew_connect::UdpTransport;

let transport = UdpTransport::bind("0.0.0.0:9000")?;
# Ok::<(), std::io::Error>(())
```

**2. Choose a decoder** — here, the compact binary format, suitable for a microcontroller:

```rust
use drew_connect::BinaryDecoder;

let decoder = BinaryDecoder;
```

**3. Start the worker and read packets**

```rust,no_run
# use drew_connect::{UdpTransport, BinaryDecoder, ConnectionWorker};
# let transport = UdpTransport::bind("0.0.0.0:9000")?;
let worker = ConnectionWorker::spawn(transport, BinaryDecoder);

// In your render or update loop:
if let Some(packet) = worker.try_recv() {
    println!("{packet:?}");
}
# Ok::<(), std::io::Error>(())
```

`worker` continuously reads on a separate thread; `try_recv` / `drain_latest` never block, so they are safe to call from a 60 FPS render loop.

## Complete example

A loop that listens for binary frames over UDP and displays only the latest packet received on each tick (useful when the transmission rate exceeds the display refresh rate):

```rust,no_run
use drew_connect::{BinaryDecoder, ConnectionWorker, UdpTransport};
use std::time::Duration;

fn main() -> std::io::Result<()> {
    let transport = UdpTransport::bind("0.0.0.0:9000")?;
    let worker = ConnectionWorker::spawn(transport, BinaryDecoder);

    println!("Listening on udp://0.0.0.0:9000 ...");

    loop {
        // drain_latest() empties the channel and keeps only the most recent
        // packet: no backlog builds up if the microcontroller transmits
        // faster than the loop can consume.
        if let Some(packet) = worker.drain_latest() {
            println!(
                "pos={:?} rot={:?} t={}ms",
                packet.position, packet.rotation, packet.timestamp_ms
            );
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}
```

Run this same code directly from the crate:

```sh
cargo run --example udp_binary --features udp
```

To prototype with JSON instead of binary, only step 2 changes:

```rust,no_run
# use drew_connect::{UdpTransport, ConnectionWorker};
use drew_connect::JsonDecoder;
# let transport = UdpTransport::bind("0.0.0.0:9000")?;
let worker = ConnectionWorker::spawn(transport, JsonDecoder);
# Ok::<(), std::io::Error>(())
```

(requires the `json` feature and a microcontroller that sends lines such as `{"position":[0.0,1.2,0.5],"rotation":[0.1,0.0,0.3],"timestamp_ms":1024}`).

## Using a serial port

The same approach, using `SerialTransport` (the `serial` feature) instead of `UdpTransport`:

```rust,no_run
use drew_connect::{BinaryDecoder, ConnectionWorker, SerialTransport};

let transport = SerialTransport::new("/dev/ttyUSB0", 115_200)?;
let worker = ConnectionWorker::spawn(transport, BinaryDecoder);
# Ok::<(), serialport::Error>(())
```

## Creating your own transport or decoder

A custom format or channel does not need to live in this crate; simply implement the corresponding trait in your own code:

```rust
use drew_connect::Decoder;

struct MyPacket { value: u16 }

struct MyDecoder;

impl Decoder for MyDecoder {
    type Output = MyPacket;

    fn decode(&mut self, raw_data: &[u8]) -> Option<MyPacket> {
        raw_data.get(0..2).map(|b| MyPacket {
            value: u16::from_le_bytes([b[0], b[1]]),
        })
    }
}
```

`ConnectionWorker::spawn(my_transport, MyDecoder)` then works exactly like it does with the types provided by the crate.

## 🛡️ License

Licensed under either of:

    MIT license (http://opensource.org/licenses/MIT)

    Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0)

at your option.

## 🦅 About

Developed by Jorge Andre Castro.