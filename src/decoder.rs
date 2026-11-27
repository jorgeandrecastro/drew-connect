// Copyright (C) 2026 Jorge Andre Castro
// GPL-2.0-or-later

//! Decoding raw bytes into typed packets.
//!
//! [`Decoder`] is generic over its output type: a decoder implementation
//! does not need to know about [`TelemetryPacket`] or any other specific
//! type. [`TelemetryPacket`] is provided as a ready-to-use default
//! structure, but a decoder can produce any `Send` type — including a type
//! defined outside this crate.

/// Trait for decoding specific frame formats.
///
/// `Output` is the packet type produced by this decoder; it must be `Send`
/// to pass through the [`crate::worker::ConnectionWorker`] channel.
pub trait Decoder: Send {
    /// Packet type produced by this decoder.
    type Output: Send;

    /// Attempts to decode a raw frame.
    ///
    /// Returns `None` if the frame is invalid or incomplete (partial frame,
    /// unexpected format, etc.). The caller may ignore or log the frame,
    /// depending on its context.
    fn decode(&mut self, raw_data: &[u8]) -> Option<Self::Output>;
}

/// Default, standard telemetry structure.
///
/// It is independent of any particular encoding format: a simple data
/// container that can be reused by any [`Decoder`] (including a custom
/// decoder outside this crate).
#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub struct TelemetryPacket {
    /// Position \[x, y, z\]
    pub position: [f32; 3],
    /// Rotation \[roll, pitch, yaw\] en radians
    pub rotation: [f32; 3],
    /// Horodatage en millisecondes
    pub timestamp_ms: u64,
}

/// Line-by-line JSON decoder (plain text, very useful for prototyping).
/// Requires the `json` feature.
///
/// Example of an expected frame:
///
/// ```json
/// {"position":[0.0, 1.2, 0.5], "rotation":[0.1, 0.0, 0.3], "timestamp_ms":1024}
/// ```
#[cfg(feature = "json")]
pub struct JsonDecoder;

#[cfg(feature = "json")]
impl Decoder for JsonDecoder {
    type Output = TelemetryPacket;

    fn decode(&mut self, raw_data: &[u8]) -> Option<TelemetryPacket> {
        serde_json::from_slice(raw_data).ok()
    }
}

/// Compact binary decoder (ideal for microcontrollers with limited
/// bandwidth/RAM). No dependencies; always available without a feature.
///
/// Expected format (28 fixed-length bytes, little-endian):
/// - 3 x f32 (12 bytes): Position X, Y, Z
/// - 3 x f32 (12 bytes): Rotation Roll, Pitch, Yaw
/// - 1 x u32 (4 bytes): Timestamp in milliseconds
pub struct BinaryDecoder;

impl Decoder for BinaryDecoder {
    type Output = TelemetryPacket;

    fn decode(&mut self, raw_data: &[u8]) -> Option<TelemetryPacket> {
        const LEN: usize = 28;
        if raw_data.len() < LEN {
            return None;
        }

        let read_f32 = |offset: usize| -> f32 {
            let bytes: [u8; 4] = raw_data[offset..offset + 4].try_into().unwrap();
            f32::from_le_bytes(bytes)
        };

        let read_u32 = |offset: usize| -> u32 {
            let bytes: [u8; 4] = raw_data[offset..offset + 4].try_into().unwrap();
            u32::from_le_bytes(bytes)
        };

        Some(TelemetryPacket {
            position: [read_f32(0), read_f32(4), read_f32(8)],
            rotation: [read_f32(12), read_f32(16), read_f32(20)],
            timestamp_ms: read_u32(24) as u64,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_decoder_rejects_short_frames() {
        assert_eq!(BinaryDecoder.decode(&[0u8; 10]), None);
    }

    #[test]
    fn binary_decoder_round_trip() {
        let mut raw = Vec::new();
        for v in [1.0f32, 2.0, 3.0, 0.1, 0.2, 0.3] {
            raw.extend_from_slice(&v.to_le_bytes());
        }
        raw.extend_from_slice(&42u32.to_le_bytes());

        let packet = BinaryDecoder.decode(&raw).expect("valid frame");
        assert_eq!(packet.position, [1.0, 2.0, 3.0]);
        assert_eq!(packet.rotation, [0.1, 0.2, 0.3]);
        assert_eq!(packet.timestamp_ms, 42);
    }
}