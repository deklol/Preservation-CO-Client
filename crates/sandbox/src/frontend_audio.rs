//! Original INI-driven frontend cues, sharing the world's output device.
use crate::{
    assets::{Assets, Result},
    frontend::{Action, Field, Frontend, Page},
};
use rodio::{Source, buffer::SamplesBuffer, mixer::Mixer};
use sandbox_data::ini::SectionCatalog;
use std::collections::HashMap;

pub struct FrontendAudio {
    music_volume: f32,
    sound_volume: f32,
    configs: [SectionCatalog; 2],
    clips: HashMap<String, SamplesBuffer>,
    voices: Vec<rodio::Player>,
    music: Option<rodio::Player>,
    last_page: Option<Page>,
    last_hover: Option<Action>,
    dialog: bool,
    key_index: usize,
}

fn creation(page: Page) -> usize {
    usize::from(matches!(page, Page::Class | Page::Details | Page::Confirm))
}
fn cue(action: Action, hover: bool, page: Page) -> Option<(&'static str, &'static str)> {
    let pair = match action {
        Action::Group(_) => ("serverSelection", "rollOver_region", "click_region"),
        Action::Server(_) => ("serverSelection", "rollOver_server", "click_server"),
        Action::GroupPage(_) | Action::ServerPage(_) => {
            ("serverSelection", "rollOver_leftPage", "click_leftPage")
        }
        Action::Card(_) => ("classSelection", "rollOver_char", "click_char"),
        Action::Large(true) => ("bodySelection", "rollOver_big", "click_big"),
        Action::Large(false) => ("bodySelection", "rollOver_small", "click_small"),
        Action::Next => ("classSelection", "rollOver_next", "click_next"),
        Action::Back => ("classSelection", "rollOver_return", "click_return"),
        Action::Create => ("bodySelection", "rollOver_create", "click_create"),
        Action::Accept | Action::Dismiss | Action::DialogAccept => {
            ("dialogBox", "rollOver_OK", "click_OK")
        }
        Action::Cancel | Action::DialogCancel => ("dialogBox", "rollOver_Cancel", "click_cancel"),
        Action::Login => ("accountPanel", "rollOver_enterBtn", "click_enterBtn"),
        Action::Exit => ("accountPanel", "rollOver_exitBtn", "click_exitBtn"),
        Action::ToggleHistory | Action::ChooseAccount(_) => {
            ("accountPanel", "rollOver_popBtn", "click_popBtn")
        }
        Action::Remember => ("accountPanel", "rollOver_saveBtn", "click_saveBtn"),
        Action::ClearAccount => ("accountPanel", "rollOver_clsBtn", "click_clsBtn"),
        Action::Link(crate::frontend::Link::SignUp) => {
            ("accountPanel", "rollOver_registerBtn", "click_registerBtn")
        }
        Action::Link(crate::frontend::Link::Purchase) => {
            ("accountPanel", "rollOver_chargeBtn", "click_chargeBtn")
        }
        Action::Link(crate::frontend::Link::Help) => {
            ("accountPanel", "rollOver_helpBtn", "click_helpBtn")
        }
        Action::Focus(Field::Account) if hover => ("accountPanel", "rollOver_account", ""),
        Action::Focus(Field::Password) if hover => ("accountPanel", "rollOver_password", ""),
        _ => return None,
    };
    // Body-page Back uses the same return cue authored in classSelection.
    let _ = page;
    Some((pair.0, if hover { pair.1 } else { pair.2 }))
}

impl FrontendAudio {
    pub fn load(assets: &mut Assets) -> Result<Self> {
        let configs = [
            SectionCatalog::parse(&assets.read("ini/flashLogin.ini")?),
            SectionCatalog::parse(&assets.read("ini/selectCharacter.ini")?),
        ];
        let mut clips = HashMap::new();
        for config in &configs {
            for section in config.sections() {
                if !matches!(
                    section.name.as_str(),
                    "bgMusic"
                        | "dialogBox"
                        | "serverSelection"
                        | "accountPanel"
                        | "classSelection"
                        | "bodySelection"
                ) {
                    continue;
                }
                for property in section.properties() {
                    let name = property.value.to_ascii_lowercase();
                    if !name.ends_with(".mp3")
                        || name.contains(['/', '\\', ':'])
                        || clips.contains_key(&name)
                    {
                        continue;
                    }
                    let clip =
                        crate::audio::decode_audio_bytes(assets.read(&format!("sound/{name}"))?)?;
                    clips.insert(name, clip);
                }
            }
        }
        println!("Frontend audio OK: {} decoded original clips", clips.len());
        Ok(Self {
            music_volume: 1.0,
            sound_volume: 1.0,
            configs,
            clips,
            voices: Vec::new(),
            music: None,
            last_page: None,
            last_hover: None,
            dialog: false,
            key_index: 0,
        })
    }
    fn volume(&self, page: Page, section: &str, fallback: f32) -> f32 {
        let base = self.configs[creation(page)]
            .section(section)
            .and_then(|s| s.first("volume"))
            .and_then(|s| s.parse::<f32>().ok())
            .filter(|v| v.is_finite())
            .map_or(fallback, |v| v.clamp(0.0, 100.0) / 100.0);
        base * if section == "bgMusic" {
            self.music_volume
        } else {
            self.sound_volume
        }
    }
    pub fn set_levels(&mut self, music: f32, sound: f32) {
        if self.music_volume == music && self.sound_volume == sound {
            return;
        }
        self.music_volume = music;
        self.sound_volume = sound;
        let page = self.last_page.unwrap_or(Page::Login);
        let volume = self.volume(page, "bgMusic", 0.4);
        if let Some(voice) = &self.music {
            voice.set_volume(volume);
        }
        let volume = self.volume(page, "sound", 1.0);
        for voice in &self.voices {
            voice.set_volume(volume);
        }
    }
    fn play(&mut self, mixer: Option<&Mixer>, page: Page, section: &str, key: &str) {
        let Some(mixer) = mixer else { return };
        let Some(name) = self.configs[creation(page)]
            .section(section)
            .and_then(|s| s.first(key))
        else {
            return;
        };
        let Some(clip) = self.clips.get(&name.to_ascii_lowercase()) else {
            return;
        };
        self.voices.retain(|v| !v.empty());
        if self.voices.len() >= 16 {
            self.voices.remove(0).stop();
        }
        let voice = rodio::Player::connect_new(mixer);
        voice.set_volume(self.volume(page, "sound", 1.0));
        voice.append(clip.clone());
        self.voices.push(voice);
    }
    pub fn click(&mut self, mixer: Option<&Mixer>, page: Page, action: Action) {
        if let Some((section, key)) = cue(action, false, page) {
            self.play(mixer, page, section, key);
        }
        if matches!(action, Action::Group(_)) {
            self.play(mixer, page, "serverSelection", "dragonMov");
        }
    }
    pub fn typing(&mut self, mixer: Option<&Mixer>, page: Page) {
        let section = if page == Page::Details {
            "bodySelection"
        } else {
            "accountPanel"
        };
        let key = format!("keyboardDown_{}", self.key_index % 3);
        self.key_index = self.key_index.wrapping_add(1);
        self.play(mixer, page, section, &key);
    }
    pub fn update(&mut self, mixer: Option<&Mixer>, f: &Frontend) {
        self.voices.retain(|v| !v.empty());
        if f.page == Page::World {
            if let Some(music) = self.music.take() {
                music.stop();
            }
            for voice in self.voices.drain(..) {
                voice.stop();
            }
            self.last_page = Some(f.page);
            self.last_hover = None;
            return;
        }
        if self.music.is_none()
            && let Some(mixer) = mixer
        {
            let config = &self.configs[creation(f.page)];
            if let Some(clip) = config
                .section("bgMusic")
                .and_then(|s| s.first("path"))
                .and_then(|n| self.clips.get(&n.to_ascii_lowercase()))
            {
                let voice = rodio::Player::connect_new(mixer);
                voice.set_volume(self.volume(f.page, "bgMusic", 0.4));
                voice.append(clip.clone().repeat_infinite());
                self.music = Some(voice);
            }
        }
        // The intro and login share one continuous music voice. Delay only
        // interactive page/hover cues until the opening releases its input gate.
        if f.intro.is_some() {
            return;
        }
        if self.last_page != Some(f.page) {
            match f.page {
                Page::Login => self.play(mixer, f.page, "serverSelection", "show"),
                Page::Class => self.play(mixer, f.page, "classSelection", "show"),
                Page::Details => self.play(mixer, f.page, "bodySelection", "show"),
                Page::Loading(..) if self.last_page == Some(Page::Confirm) => {
                    self.play(mixer, Page::Details, "bodySelection", "hide")
                }
                _ => {}
            }
            if self.last_page == Some(Page::Class) {
                self.play(mixer, Page::Class, "classSelection", "hide");
            }
            self.last_page = Some(f.page);
        }
        let dialog = f.has_modal() || f.page == Page::Confirm;
        if dialog != self.dialog {
            self.play(
                mixer,
                f.page,
                "dialogBox",
                if dialog { "show" } else { "hide" },
            );
            self.dialog = dialog;
        }
        if self.last_hover != f.hover {
            if let Some(action) = f.hover
                && let Some((section, key)) = cue(action, true, f.page)
            {
                self.play(mixer, f.page, section, key);
            }
            self.last_hover = f.hover;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn server_and_class_selection_keep_distinct_original_cues() {
        assert_eq!(
            cue(Action::Server(1), false, Page::Login),
            Some(("serverSelection", "click_server"))
        );
        assert_eq!(
            cue(Action::Card(1), false, Page::Class),
            Some(("classSelection", "click_char"))
        );
        assert_eq!(cue(Action::Focus(Field::Name), true, Page::Details), None);
    }
}
