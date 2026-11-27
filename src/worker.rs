// Copyright (C) 2026 Jorge Andre Castro
// GPL-2.0-or-later

//! Background thread connecting a [`Transport`] to a [`Decoder`] through a
//! non-blocking channel.

use crate::decoder::Decoder;
use crate::transport::Transport;
use crossbeam_channel::Receiver;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

/// Default read buffer size, in bytes.
const DEFAULT_BUFFER_SIZE: usize = 1024;
/// Default capacity of the decoded packet channel.
const DEFAULT_CHANNEL_CAPACITY: usize = 100;

/// Starts a background listening thread and exposes decoded packets through
/// a non-blocking channel.
///
/// Generic over `P`, the packet type produced by the [`Decoder`] supplied
/// at construction — `ConnectionWorker` knows nothing specific to
/// telemetry and works with any [`Transport`]/[`Decoder`] combination,
/// including implementations defined outside this crate.
pub struct ConnectionWorker<P: Send + 'static> {
    receiver: Receiver<P>,
    running: Arc<AtomicBool>,
}

impl<P: Send + 'static> ConnectionWorker<P> {
    /// Starts the thread with the selected transport and decoder, using a
    /// 1024-byte read buffer and a channel capacity of 100. Use
    /// [`Self::spawn_with_capacity`] to customize these values.
    pub fn spawn<T, D>(transport: T, decoder: D) -> Self
    where
        T: Transport + 'static,
        D: Decoder<Output = P> + 'static,
    {
        Self::spawn_with_capacity(
            transport,
            decoder,
            DEFAULT_BUFFER_SIZE,
            DEFAULT_CHANNEL_CAPACITY,
        )
    }

    /// Like [`Self::spawn`], but with a custom read buffer size and channel
    /// capacity (useful for larger frames or to limit memory on constrained
    /// targets).
    pub fn spawn_with_capacity<T, D>(
        mut transport: T,
        mut decoder: D,
        buffer_size: usize,
        channel_capacity: usize,
    ) -> Self
    where
        T: Transport + 'static,
        D: Decoder<Output = P> + 'static,
    {
        let (sender, receiver) = crossbeam_channel::bounded(channel_capacity);
        let running = Arc::new(AtomicBool::new(true));
        let running_clone = Arc::clone(&running);

        thread::spawn(move || {
            let mut buffer = vec![0u8; buffer_size];

            while running_clone.load(Ordering::Relaxed) {
                match transport.read(&mut buffer) {
                    Ok(bytes_read) if bytes_read > 0 => {
                        if let Some(packet) = decoder.decode(&buffer[..bytes_read]) {
                            // Send the packet without blocking if the channel is full
                            // (the newest packet takes priority over older ones).
                            let _ = sender.try_send(packet);
                        }
                    }
                    _ => {
                        thread::sleep(std::time::Duration::from_millis(5));
                    }
                }
            }
        });

        Self { receiver, running }
    }

    /// Retrieves a received packet (non-blocking).
    pub fn try_recv(&self) -> Option<P> {
        self.receiver.try_recv().ok()
    }

    /// Empties the channel and returns only the most recent packet — useful
    /// for a render loop that must not build up a backlog.
    pub fn drain_latest(&self) -> Option<P> {
        let mut latest = None;
        while let Ok(pkt) = self.receiver.try_recv() {
            latest = Some(pkt);
        }
        latest
    }
}

impl<P: Send + 'static> Drop for ConnectionWorker<P> {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
    }
}