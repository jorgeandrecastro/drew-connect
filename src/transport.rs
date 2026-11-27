// Copyright (C) 2026 Jorge Andre Castro
// GPL-2.0-or-later

//! Abstraction for communication channels (sources of raw bytes).
//!
//! [`Transport`] knows nothing about the format being carried: the
//! [`crate::decoder::Decoder`] is responsible for making sense of the bytes
//! read. This separation makes it possible, for example, to test a
//! [`crate::Decoder`] with a mock transport and no real hardware.

use std::io::Result;

/// Abstraction trait for communication channels.
pub trait Transport: Send {
    /// Reads bytes into the provided buffer. Returns the number of bytes
    /// read (0 if none are available within the allotted time).
    fn read(&mut self, buf: &mut [u8]) -> Result<usize>;
}

/// Transport over a serial port (UART / USB). Requires the `serial` feature.
#[cfg(feature = "serial")]
pub struct SerialTransport {
    port: Box<dyn serialport::SerialPort>,
}

#[cfg(feature = "serial")]
impl SerialTransport {
    /// Opens a serial port at the given baud rate, with a 100 ms read timeout.
    pub fn new(port_name: &str, baud_rate: u32) -> serialport::Result<Self> {
        let port = serialport::new(port_name, baud_rate)
            .timeout(std::time::Duration::from_millis(100))
            .open()?;
        Ok(Self { port })
    }
}

#[cfg(feature = "serial")]
impl Transport for SerialTransport {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        self.port.read(buf)
    }
}

/// Transport over a UDP socket (Wi-Fi / Ethernet). Requires the `udp`
/// feature (no additional dependencies; uses only `std::net`).
#[cfg(feature = "udp")]
pub struct UdpTransport {
    socket: std::net::UdpSocket,
}

#[cfg(feature = "udp")]
impl UdpTransport {
    /// Opens a UDP socket listening on `addr`, with a 100 ms read timeout.
    pub fn bind(addr: &str) -> Result<Self> {
        let socket = std::net::UdpSocket::bind(addr)?;
        socket.set_read_timeout(Some(std::time::Duration::from_millis(100)))?;
        Ok(Self { socket })
    }
}

#[cfg(feature = "udp")]
impl Transport for UdpTransport {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        self.socket.recv(buf)
    }
}