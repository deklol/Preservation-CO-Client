//! Bounded asynchronous image decoding for an entered online scene.
use crate::{assets::Assets, online_world::Texture};
use std::{
    collections::HashSet,
    sync::mpsc::{self, Receiver, SyncSender, TrySendError},
};
pub struct Stream {
    requests: SyncSender<String>,
    results: Receiver<Texture>,
    pending: HashSet<String>,
}
impl Stream {
    pub fn idle(&self) -> bool {
        self.pending.is_empty()
    }
    pub fn start(mut assets: Assets) -> std::io::Result<Self> {
        Self::with_decoder(move |path| match assets.image(path) {
            Ok(image) => Some(image),
            Err(e) => {
                eprintln!("Skipped texture {path}: {e}");
                None
            }
        })
    }
    fn with_decoder(
        mut decode: impl FnMut(&str) -> Option<image::RgbaImage> + Send + 'static,
    ) -> std::io::Result<Self> {
        let (requests, rx) = mpsc::sync_channel::<String>(64);
        let (tx, results) = mpsc::sync_channel(4);
        std::thread::Builder::new()
            .name("scene-textures".into())
            .spawn(move || {
                while let Ok(path) = rx.recv() {
                    let image = decode(&path);
                    if tx.send((path, image)).is_err() {
                        break;
                    }
                }
            })?;
        Ok(Self {
            requests,
            results,
            pending: HashSet::new(),
        })
    }
    pub fn request(&mut self, path: &str) {
        if self.pending.contains(path) {
            return;
        }
        match self.requests.try_send(path.to_owned()) {
            Ok(()) => {
                self.pending.insert(path.to_owned());
            }
            Err(TrySendError::Full(_)) => {}
            Err(TrySendError::Disconnected(_)) => {}
        }
    }
    pub fn poll(&mut self) -> Option<Texture> {
        let value = self.results.try_recv().ok()?;
        self.pending.remove(&value.0);
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blocked_decoder_cannot_block_ui_requests_and_duplicates_stay_bounded() {
        let (entered, ready) = mpsc::sync_channel(1);
        let (release, gate) = mpsc::sync_channel(1);
        let mut first = true;
        let mut stream = Stream::with_decoder(move |_| {
            if first {
                first = false;
                entered.send(()).unwrap();
                let _ = gate.recv();
            }
            None
        })
        .unwrap();
        stream.request("first");
        ready
            .recv_timeout(std::time::Duration::from_secs(2))
            .unwrap();
        for _ in 0..100 {
            stream.request("first");
        }
        assert_eq!(stream.pending.len(), 1);
        assert!(stream.poll().is_none());
        for n in 0..200 {
            stream.request(&format!("texture-{n}"));
        }
        assert_eq!(stream.pending.len(), 65);
        release.send(()).unwrap();
        let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
        let value = loop {
            if let Some(value) = stream.poll() {
                break value;
            }
            assert!(std::time::Instant::now() < until);
            std::thread::yield_now();
        };
        assert_eq!(value.0, "first");
        assert!(value.1.is_none());
    }
}
