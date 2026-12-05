//! Authored MusicRegion.ini playlists. Decoding never runs on the redraw thread.
use crate::assets::{Assets, Result};
use rodio::{buffer::SamplesBuffer, mixer::Mixer};
use sandbox_data::ini::SectionCatalog;
use std::{
    path::PathBuf,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Debug)]
struct Track {
    path: String,
    seconds: u64,
}
#[derive(Debug)]
struct Region {
    id: u32,
    map: u32,
    bounds: [u32; 4],
    title: Option<Track>,
    tracks: Vec<Track>,
    delay: u64,
}
fn regions(bytes: &[u8]) -> Result<Vec<Region>> {
    if bytes.len() > 1024 * 1024 {
        return Err("Music regions exceed limit".into());
    }
    let ini = SectionCatalog::parse(bytes);
    let mut result = Vec::new();
    for s in ini
        .sections()
        .iter()
        .filter(|s| s.name.starts_with("MusicRegion"))
    {
        let n = |key: &str| -> Result<u32> {
            Ok(s.first(key).ok_or("Missing music-region field")?.parse()?)
        };
        let track = |key: &str, time: &str| -> Result<Option<Track>> {
            let path = s
                .first(key)
                .unwrap_or("NULL")
                .replace('\\', "/")
                .to_ascii_lowercase();
            if path == "null" || path.is_empty() {
                return Ok(None);
            }
            sandbox_data::VirtualPath::try_from(path.as_str())?;
            if !path.starts_with("sound/") || !path.ends_with(".mp3") {
                return Err("Invalid regional music path".into());
            }
            let seconds = s.first(time).unwrap_or("0").parse::<u64>()?;
            if seconds > 3600 {
                return Err("Invalid regional music duration".into());
            }
            Ok(Some(Track { path, seconds }))
        };
        let count = n("Amount")?;
        if count > 32 || result.len() >= 1024 {
            return Err("Excessive music regions/tracks".into());
        }
        let tracks = (0..count)
            .map(|i| track(&format!("Music{i}"), &format!("MusicTime{i}")))
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .flatten()
            .collect();
        let delay = u64::from(n("DelayTime")?);
        if delay > 3600 {
            return Err("Invalid music delay".into());
        }
        result.push(Region {
            id: s
                .name
                .strip_prefix("MusicRegion")
                .ok_or("Missing music region ID")?
                .parse()?,
            map: n("Mapid")?,
            bounds: [n("Bound_X")?, n("Bound_Y")?, n("Bound_CX")?, n("Bound_CY")?],
            title: track("TitleMusic", "TitleMusicTime")?,
            tracks,
            delay,
        });
    }
    Ok(result)
}
fn selected(regions: &[Region], map: u32, p: [u32; 2]) -> Option<usize> {
    regions.iter().position(|r| {
        r.map == map
            && p[0] >= r.bounds[0]
            && p[1] >= r.bounds[1]
            && p[0] - r.bounds[0] < r.bounds[2]
            && p[1] - r.bounds[1] < r.bounds[3]
    })
}
type Reply = (u64, std::result::Result<SamplesBuffer, String>);
type Worker = (mpsc::SyncSender<(u64, String)>, mpsc::Receiver<Reply>);
pub struct WorldAudio {
    root: PathBuf,
    regions: Vec<Region>,
    region: Option<usize>,
    generation: u64,
    index: usize,
    title: bool,
    voice: Option<rodio::Player>,
    deadline: Option<Instant>,
    loading: bool,
    worker: Option<Worker>,
}
impl WorldAudio {
    pub fn check(&self, assets: &mut Assets) -> Result<serde_json::Value> {
        use rodio::Source;
        let paths: std::collections::BTreeSet<_> = self
            .regions
            .iter()
            .flat_map(|r| r.title.iter().chain(&r.tracks).map(|t| t.path.clone()))
            .collect();
        let mut tracks = Vec::new();
        for path in paths {
            let clip = crate::audio::decode_audio_bytes(assets.read(&path)?)?;
            let duration = clip
                .total_duration()
                .ok_or("Missing decoded music duration")?
                .as_secs_f64();
            if duration <= 0.0 {
                return Err("Empty regional music clip".into());
            }
            tracks.push(serde_json::json!({"path":path,"decodedSeconds":duration}));
        }
        let probes=[(1002,[430,335]),(1002,[500,500]),(1002,[500,700]),(1002,[200,500]),(1036,[50,50])].map(|(map,position)|serde_json::json!({"map":map,"position":position,"region":selected(&self.regions,map,position).map(|i|self.regions[i].id)}));
        Ok(
            serde_json::json!({"schema":1,"regionCount":self.regions.len(),"tracks":tracks,"selectionProbes":probes,"audioDeviceOpened":false,"audiblePlaybackVerified":false}),
        )
    }
    pub fn load(assets: &mut Assets) -> Result<Self> {
        Ok(Self {
            root: assets.root().to_owned(),
            regions: regions(&assets.read("ini/MusicRegion.ini")?)?,
            region: None,
            generation: 0,
            index: 0,
            title: false,
            voice: None,
            deadline: None,
            loading: false,
            worker: None,
        })
    }
    fn stop(&mut self) {
        if let Some(voice) = self.voice.take() {
            voice.stop();
        }
        self.generation = self.generation.wrapping_add(1);
        self.loading = false;
        self.deadline = None;
    }
    pub fn update(
        &mut self,
        map: u32,
        p: [u32; 2],
        mixer: Option<&Mixer>,
        volume: f32,
        active: bool,
    ) {
        let target = if active && mixer.is_some() {
            selected(&self.regions, map, p)
        } else {
            None
        };
        if target != self.region {
            self.stop();
            self.region = target;
            self.index = 0;
            self.title = target.is_some_and(|i| self.regions[i].title.is_some());
        }
        let Some(i) = self.region else {
            return;
        };
        if let Some(voice) = &self.voice {
            voice.set_volume(volume.clamp(0.0, 1.0));
        }
        if let Some((_, rx)) = &self.worker
            && let Ok((generation, clip)) = rx.try_recv()
            && generation == self.generation
        {
            self.loading = false;
            match clip {
                Ok(clip) => {
                    let track = if self.title {
                        self.regions[i].title.as_ref()
                    } else {
                        self.regions[i].tracks.get(self.index)
                    };
                    let seconds = track.map_or(0, |t| t.seconds);
                    let voice = rodio::Player::connect_new(mixer.expect("active mixer"));
                    voice.set_volume(volume.clamp(0.0, 1.0));
                    voice.append(clip);
                    self.voice = Some(voice);
                    self.deadline =
                        (seconds > 0).then(|| Instant::now() + Duration::from_secs(seconds));
                }
                Err(error) => {
                    eprintln!("Regional music unavailable: {error}");
                    self.deadline =
                        Some(Instant::now() + Duration::from_secs(self.regions[i].delay.max(1)));
                    if self.title {
                        self.title = false;
                    } else if !self.regions[i].tracks.is_empty() {
                        self.index = (self.index + 1) % self.regions[i].tracks.len();
                    }
                }
            }
        }
        let now = Instant::now();
        if self.voice.is_some()
            && (self.voice.as_ref().is_some_and(|v| v.empty())
                || self.deadline.is_some_and(|t| now >= t))
        {
            if let Some(v) = self.voice.take() {
                v.stop();
            }
            self.deadline = Some(now + Duration::from_secs(self.regions[i].delay.max(1)));
            if self.title {
                self.title = false;
            } else if !self.regions[i].tracks.is_empty() {
                self.index = (self.index + 1) % self.regions[i].tracks.len();
            }
        }
        if self.loading || self.voice.is_some() || self.deadline.is_some_and(|t| now < t) {
            return;
        }
        self.deadline = None;
        let track = if self.title {
            self.regions[i].title.as_ref()
        } else {
            self.regions[i].tracks.get(self.index)
        };
        let Some(track) = track else {
            return;
        };
        if self.worker.is_none() {
            let root = self.root.clone();
            let (tx, rx) = mpsc::sync_channel::<(u64, String)>(1);
            let (done, results) = mpsc::sync_channel(1);
            thread::spawn(move || {
                let mut assets = match Assets::open(&root) {
                    Ok(a) => a,
                    Err(_) => return,
                };
                while let Ok((generation, path)) = rx.recv() {
                    let clip = assets
                        .read(&path)
                        .and_then(crate::audio::decode_audio_bytes)
                        .map_err(|e| e.to_string());
                    if done.send((generation, clip)).is_err() {
                        break;
                    }
                }
            });
            self.worker = Some((tx, results));
        }
        if self
            .worker
            .as_ref()
            .expect("worker ready")
            .0
            .try_send((self.generation, track.path.clone()))
            .is_ok()
        {
            self.loading = true;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn music_catalog_rejects_traversal_and_excessive_lists() {
        let fixture = |path: &str, count: u32| {
            format!(
                "[MusicRegion001]\nMapid=1002\nBound_X=1\nBound_Y=2\nBound_CX=10\nBound_CY=10\nTitleMusic={path}\nTitleMusicTime=30\nAmount={count}\nDelayTime=5\n"
            )
        };
        assert!(regions(fixture("sound/music03.mp3", 0).as_bytes()).is_ok());
        assert!(regions(fixture("sound/../secret.mp3", 0).as_bytes()).is_err());
        assert!(regions(fixture("sound/music03.mp3", 33).as_bytes()).is_err());
    }
    #[test]
    fn region_bounds_are_map_specific_and_do_not_overflow() {
        let r = vec![Region {
            id: 1,
            map: 1002,
            bounds: [345, 210, 185, 243],
            title: None,
            tracks: vec![],
            delay: 5,
        }];
        assert_eq!(selected(&r, 1002, [400, 300]), Some(0));
        assert_eq!(selected(&r, 1002, [530, 300]), None);
        assert_eq!(selected(&r, 1000, [400, 300]), None);
        assert_eq!(selected(&r, 1002, [u32::MAX, 0]), None);
    }
}
