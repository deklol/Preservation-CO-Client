#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
mod account_history;
mod action;
mod actors;
mod assets;
mod audio;
mod character;
mod currency;
mod cursors;
mod frontend;
mod frontend_audio;
mod frontend_layout;
mod frontend_view;
mod hotbar;
mod inventory_slots;
mod item_catalog;
mod labels;
mod login_intro;
mod map;
mod minimap;
mod motion_math;
mod movement;
#[path = "../native_icon.rs"]
mod native_icon;
mod npc;
mod npc_dialog;
mod online_world;
mod paperdoll;
mod pickup;
mod purchase;
mod renderer;
mod scene_zoom;
mod simulation_clock;
mod texture_stream;
mod transfer_view;
mod unicode_text;
mod validation;
mod vitals;
mod warmup_check;
mod weapon_effects;
mod world_audio;
mod world_dialog;
mod world_effects;
mod world_handoff;
mod world_info;
mod world_ui;
mod xp_timer;
use action::Action;
use assets::{Assets, Result};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    event::{ElementState, Ime, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};
const GAME_ICON: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/original.ico"));
fn app_icon(size: u16) -> Result<Option<winit::window::Icon>> {
    if GAME_ICON.is_empty() {
        return Ok(None);
    }
    let frame = cursors::cur(&native_icon::for_size(GAME_ICON, size)?)?;
    Ok(Some(winit::window::Icon::from_rgba(
        frame.rgba,
        u32::from(frame.width),
        u32::from(frame.height),
    )?))
}
struct App {
    appearance_revision: Option<u64>,
    appearance_job:
        Option<std::thread::JoinHandle<std::result::Result<online_world::Appearance, String>>>,
    world_ui: world_ui::View,
    warmup_check: Option<warmup_check::Check>,
    front: frontend::Frontend,
    front_view: frontend_view::View,
    world_dialog: world_dialog::View,
    npc_dialog: npc_dialog::View,
    npc_pressed: Option<npc_dialog::Hit>,
    interaction_since: Instant,
    front_started: Instant,
    session: Option<sandbox_net::session::Session>,
    ui_pressed: Option<frontend::Action>,
    profile_path: PathBuf,
    cursors: Option<cursors::Cursors>,
    asset_root: PathBuf,
    character_job:
        Option<std::thread::JoinHandle<std::result::Result<character::Character, String>>>,
    world_job: Option<std::thread::JoinHandle<std::result::Result<online_world::Loaded, String>>>,
    world_ready: bool,
    world_transfer: bool,
    transfer_view: transfer_view::View,
    transfer_presented: bool,
    world_started: Option<Instant>,
    world_handoff: Option<world_handoff::Handoff>,
    world_progress: Option<Arc<online_world::Progress>>,
    world_textures: Option<std::sync::mpsc::Receiver<online_world::Texture>>,
    npcs: npc::Scene,
    initial_spawn: [i32; 2],
    assets: Assets,
    map: map::Map,
    character: character::Character,
    player: movement::Player,
    audio: Option<audio::MovementAudio>,
    frontend_audio: frontend_audio::FrontendAudio,
    world_audio: world_audio::WorldAudio,
    window: Option<Arc<Window>>,
    renderer: Option<renderer::Renderer>,
    cursor: [f32; 2],
    last: Instant,
    clock: simulation_clock::SimulationClock,
    previous_pose: movement::Pose,
    focused: bool,
    npc_hover: bool,
    fps_limit: Option<u32>,
    next_redraw: Instant,
    frame_stats_since: Instant,
    frame_stats_count: u32,
    world_fps: Option<u32>,
    error: Option<String>,
    modifiers: winit::keyboard::ModifiersState,
    held: bool,
    queued_jump: Option<[i32; 2]>,
    online_goal: Option<([i32; 2], bool, bool)>,
    pending_pickup: Option<pickup::Intent>,
    pending_attack: Option<(u32, u32, u64, Instant, bool, bool)>,
    movement_epoch: u64,
}
impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let result = (|| -> Result<_> {
            let icon = app_icon(if cfg!(target_os = "windows") { 16 } else { 32 })?;
            let window = Arc::new(
                event_loop.create_window(
                    Window::default_attributes()
                        .with_window_icon(icon)
                        .with_title(if self.front.online {
                            "Conquer 5065 | Online | FPS: -- | Frame: -- ms"
                        } else {
                            "Conquer 5065 | Offline preview | FPS: -- | Frame: -- ms"
                        })
                        .with_inner_size(winit::dpi::PhysicalSize::new(1366, 768))
                        .with_min_inner_size(winit::dpi::PhysicalSize::new(640, 480)),
                )?,
            );
            #[cfg(target_os = "windows")]
            {
                use winit::platform::windows::WindowExtWindows;
                window.set_taskbar_icon(app_icon(32)?);
            }
            let mut renderer = pollster::block_on(renderer::Renderer::new(window.clone()))?;
            if !self.front.online {
                renderer.set_map_effects(world_effects::load(&mut self.assets, &self.map.data)?);
            }
            window.set_ime_allowed(true);
            self.front_view.set_viewport([
                window.inner_size().width as f32,
                window.inner_size().height as f32,
            ]);
            let cursors = cursors::Cursors::load(&mut self.assets, event_loop)?;
            #[cfg(target_os = "windows")]
            {
                // Restore once after initialization; background launchers may
                // supply a minimized startup state. Later user minimization wins.
                window.set_visible(true);
                window.set_minimized(false);
                window.focus_window();
            }
            Ok((window, renderer, cursors))
        })();
        match result {
            Ok((window, renderer, cursors)) => {
                self.window = Some(window);
                self.renderer = Some(renderer);
                self.cursors = Some(cursors);
                self.last = Instant::now();
                self.clock.reset();
                self.previous_pose = self.player.pose();
                self.next_redraw = self.last;
                self.frame_stats_since = self.last;
                self.frame_stats_count = 0;
            }
            Err(e) => {
                self.error = Some(e.to_string());
                event_loop.exit();
            }
        }
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                self.world_ui
                    .set_viewport([size.width as f32, size.height as f32]);
                if let Some(gate) = &mut self.world_handoff {
                    gate.invalidate();
                }
                self.front_view
                    .set_viewport([size.width as f32, size.height as f32]);
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size.width, size.height)
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(cursors) = &mut self.cursors {
                    cursors.invalidate();
                }
                self.cursor = [position.x as f32, position.y as f32];
                let viewport = self.viewport();
                if self.front.page == frontend::Page::World && !self.front.has_modal() {
                    let cursor = if self.npc_dialog.contains(self.cursor, viewport)
                        && !self.world_ui.modal()
                    {
                        [-1.; 2]
                    } else {
                        self.cursor
                    };
                    self.world_ui.pointer(cursor, viewport);
                }
                self.npc_dialog.pointer(self.cursor, self.viewport());
                // Pick on pointer changes, not on every redraw. Reuse the same
                // native-model hit test as clicking a shopkeeper/NPC.
                self.npc_hover = self.focused
                    && self.world_ready
                    && self.front.online
                    && self.front.page == frontend::Page::World
                    && !self.front.has_modal()
                    && !self.world_ui.contains(self.cursor, viewport)
                    && !self.npc_dialog.contains(self.cursor, viewport)
                    && self.renderer.as_ref().is_some_and(|r| {
                        !r.minimap_contains(self.cursor)
                            && r.npc_at(
                                renderer::Scene {
                                    map: &self.map,
                                    character: &self.character,
                                    player: &self.player.pose(),
                                    npcs: &self.npcs,
                                },
                                self.cursor,
                                self.clock.presentation_seconds(),
                            )
                            .is_some()
                    });
                if self.front.online
                    && self.held
                    && self.front.page == frontend::Page::World
                    && !self.front.has_modal()
                    && !self.npc_dialog.contains(self.cursor, self.viewport())
                {
                    self.move_cursor();
                }
                if let Some(point) = frontend_view::stage_position(self.cursor, self.viewport()) {
                    self.front.pointer = point;
                }
                if self.front.page != frontend::Page::World || self.front.has_modal() {
                    let hover = self.ui_hit();
                    if self.front.hover != hover {
                        self.front.hover = hover;
                        self.front.revision = self.front.revision.wrapping_add(1);
                    }
                }
            }
            WindowEvent::CursorLeft { .. } => {
                self.ui_pressed = None;
                self.cursor = [-1.0, -1.0];
                self.npc_dialog.pointer(self.cursor, self.viewport());
                self.front.hover = None;
                self.front.pressed = None;
                self.front.revision += 1;
            }
            WindowEvent::Ime(Ime::Commit(text)) if self.front.page != frontend::Page::World => {
                self.frontend_audio
                    .typing(self.audio.as_ref().and_then(|a| a.mixer()), self.front.page);
                self.front.insert(&text)
            }
            WindowEvent::Ime(Ime::Commit(text))
                if self.npc_dialog.visible() && self.npc_dialog.input_focused =>
            {
                self.npc_dialog.insert(&text);
            }
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers = modifiers.state(),
            WindowEvent::Focused(focused) => {
                if let Some(cursors) = &mut self.cursors {
                    cursors.invalidate();
                }
                self.focused = focused;
                self.last = Instant::now();
                self.next_redraw = self.last;
                self.clock.reset();
                self.previous_pose = self.player.pose();
                if !focused {
                    self.world_ui.cancel_pointer();
                    self.ui_pressed = None;
                    self.held = false;
                    self.queued_jump = None;
                    self.player.stop();
                    if let Some(session) = &self.session {
                        session.stop();
                    }
                    self.online_goal = None;
                    self.pending_pickup = None;
                }
            }
            WindowEvent::MouseWheel { delta, .. }
                if self.focused
                    && !self.world_transfer
                    && self.npc_dialog.contains(self.cursor, self.viewport())
                    && !self.front.has_modal() =>
            {
                let y = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32,
                };
                self.npc_dialog.scroll(if y > 0.0 { -1 } else { 1 });
            }
            WindowEvent::MouseWheel { delta, .. }
                if self.focused
                    && !self.world_transfer
                    && self.front.page == frontend::Page::World
                    && !self.front.has_modal()
                    && !self.world_ui.contains(self.cursor, self.viewport())
                    && !self.npc_dialog.contains(self.cursor, self.viewport()) =>
            {
                let lines = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(position) => position.y as f32 / 120.0,
                };
                if let Some(renderer) = &mut self.renderer {
                    renderer.scroll_zoom(lines);
                }
                self.npc_hover = false;
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Right,
                ..
            } if self.focused
                && self.front.page == frontend::Page::World
                && !self.front.has_modal()
                && self.world_ready =>
            {
                if self.npc_dialog.contains(self.cursor, self.viewport()) && !self.world_ui.modal()
                {
                    return;
                }
                if self.front.online
                    && !self.world_ui.contains(self.cursor, self.viewport())
                    && let Some(skill) = self.world_ui.selected_skill
                    && let (Some(renderer), Some(session)) = (&self.renderer, &self.session)
                    && !renderer.minimap_contains(self.cursor)
                {
                    if let Some(status) = session.status(None)
                        && !self.world_ui.skill_enabled_for(&status, skill)
                    {
                        self.world_ui.update(status);
                        return;
                    }
                    let scene = renderer::Scene {
                        map: &self.map,
                        character: &self.character,
                        player: &self.player.pose(),
                        npcs: &self.npcs,
                    };
                    let target = renderer.actor_at(scene, self.cursor).unwrap_or(0);
                    let cursor = renderer.unzoom_cursor(self.cursor);
                    let camera = renderer.camera(&self.map, self.player.pose().position);
                    let p = self
                        .map
                        .unproject([cursor[0] + camera[0], cursor[1] + camera[1]])
                        .map(|n| n.round() as i32);
                    if let (Ok(x), Ok(y)) = (u16::try_from(p[0]), u16::try_from(p[1])) {
                        self.held = false;
                        self.online_goal = None;
                        self.pending_pickup = None;
                        self.queued_jump = None;
                        self.pending_attack = None;
                        session.stop();
                        let result = session
                            .movement()
                            .ok_or_else(|| -> Box<dyn std::error::Error> {
                                "World is not ready".into()
                            })
                            .and_then(|movement| {
                                self.world_ui.cast_target(
                                    skill,
                                    (movement.identity, movement.destination()),
                                    self.npcs
                                        .actors
                                        .records
                                        .get(&target)
                                        .map(|a| (target, a.position)),
                                    [x, y],
                                )
                            })
                            .and_then(|(target, position)| session.cast(skill, target, position));
                        if let Err(error) = result {
                            if let Some(status) = session.status(None)
                                && !self.world_ui.skill_enabled_for(&status, skill)
                            {
                                self.world_ui.update(status);
                                return;
                            }
                            self.front.notice = Some(error.to_string());
                            self.front.edited();
                        }
                    }
                    return;
                }
                let command = self.world_ui.right_click(self.cursor, self.viewport());
                self.pending_attack = None;
                self.held = false;
                self.world_ui_command(command, event_loop);
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                if state == ElementState::Released {
                    self.held = false;
                }
                if state == ElementState::Pressed {
                    self.cancel_attack_intent();
                }
                if !self.focused {
                    return;
                }
                if self.world_transfer
                    && !self.world_ready
                    && self.front.page == frontend::Page::World
                {
                    return;
                }
                if self.front.page != frontend::Page::World || self.front.has_modal() {
                    let action = self.ui_hit();
                    if state == ElementState::Pressed {
                        self.ui_pressed = action;
                        self.front.pressed = action;
                        if self.front.history_open
                            && !matches!(
                                action,
                                Some(
                                    frontend::Action::ChooseAccount(_)
                                        | frontend::Action::ToggleHistory
                                )
                            )
                        {
                            self.front.history_open = false;
                        }
                        self.front.revision = self.front.revision.wrapping_add(1);
                    } else {
                        self.front.pressed = None;
                        self.front.revision = self.front.revision.wrapping_add(1);
                        let pressed = self.ui_pressed.take();
                        if let Some(action) = action.filter(|action| Some(*action) == pressed) {
                            self.frontend_audio.click(
                                self.audio.as_ref().and_then(|a| a.mixer()),
                                self.front.page,
                                action,
                            );
                            let event = self.front.apply(action, self.front_started.elapsed());
                            self.front_event(event, event_loop);
                        }
                    }
                    return;
                }
                if self.world_ui.contains(self.cursor, self.viewport())
                    && (!self.npc_dialog.contains(self.cursor, self.viewport())
                        || self.world_ui.modal())
                    || self.world_ui.pointer_captured()
                {
                    self.held = false;
                    if state == ElementState::Pressed {
                        let viewport = self.viewport();
                        self.world_ui.press(self.cursor, viewport);
                    } else {
                        let floor = !self.world_ui.contains(self.cursor, self.viewport())
                            && !self.npc_dialog.contains(self.cursor, self.viewport())
                            && !self
                                .renderer
                                .as_ref()
                                .is_some_and(|r| r.minimap_contains(self.cursor));
                        let command = self.world_ui.release_at(floor);
                        self.world_ui_command(command, event_loop);
                        if let Err(error) = self.world_ui.save() {
                            self.front.notice =
                                Some(format!("Settings could not be saved: {error}"));
                            self.front.edited();
                        }
                    }
                    return;
                }
                if self.npc_dialog.contains(self.cursor, self.viewport())
                    || self.npc_pressed.is_some()
                {
                    let hit = self.npc_dialog.hit(self.cursor, self.viewport());
                    if state == ElementState::Pressed {
                        self.npc_pressed = hit;
                    } else {
                        let pressed = self.npc_pressed.take();
                        if let Some(action) = hit.filter(|action| Some(*action) == pressed)
                            && let Some(link) = self.npc_dialog.activate(action)
                        {
                            if self
                                .npc_dialog
                                .page
                                .input
                                .as_ref()
                                .is_some_and(|i| i.0 == link)
                            {
                                self.npc_dialog.input_focused = true;
                            } else {
                                self.npc_answer(link);
                            }
                        }
                    }
                    return;
                }
                self.npc_dialog.input_focused = false;
                if self.renderer.as_mut().is_some_and(|renderer| {
                    renderer.minimap_pointer(self.cursor, state == ElementState::Pressed)
                }) {
                    if state == ElementState::Pressed {
                        self.pending_pickup = None;
                    }
                    self.held = false;
                    return;
                }
                if state == ElementState::Pressed && self.modifiers.shift_key() {
                    self.held = false;
                    self.move_cursor();
                    return;
                }
                if state == ElementState::Pressed
                    && self.front.online
                    && let Some(target) = self.renderer.as_ref().and_then(|r| {
                        r.actor_at(
                            renderer::Scene {
                                map: &self.map,
                                character: &self.character,
                                player: &self.player.pose(),
                                npcs: &self.npcs,
                            },
                            self.cursor,
                        )
                    })
                {
                    self.held = false;
                    self.online_goal = None;
                    self.pending_pickup = None;
                    self.queued_jump = None;
                    if let Some(session) = &self.session {
                        session.stop();
                        if let Some(m) = session.movement() {
                            self.pending_attack = Some((
                                target,
                                m.location.map,
                                m.epoch,
                                Instant::now(),
                                self.modifiers.control_key(),
                                false,
                            ));
                        }
                    }
                    return;
                }
                if state == ElementState::Pressed
                    && self.front.online
                    && !self.modifiers.control_key()
                    && let Some(id) = self.renderer.as_ref().and_then(|r| {
                        r.ground_at(
                            renderer::Scene {
                                map: &self.map,
                                character: &self.character,
                                player: &self.player.pose(),
                                npcs: &self.npcs,
                            },
                            self.cursor,
                        )
                    })
                {
                    self.held = false;
                    self.online_goal = None;
                    self.pending_pickup = None;
                    self.queued_jump = None;
                    let target = self
                        .session
                        .as_ref()
                        .and_then(|s| s.status(None))
                        .and_then(|s| {
                            s.ground
                                .iter()
                                .find(|i| i.identity == id)
                                .map(|i| [i.x, i.y])
                        });
                    if let Some(target) = target {
                        let movement = self.session.as_ref().and_then(|s| s.movement());
                        if let Some(movement) = movement {
                            self.move_online_to(target.map(i32::from), false);
                            self.pending_pickup = Some(pickup::Intent::new(id, target, movement));
                        }
                    }
                    return;
                }
                if state == ElementState::Pressed
                    && self.front.online
                    && let Some(id) = self.renderer.as_ref().and_then(|r| {
                        r.npc_at(
                            renderer::Scene {
                                map: &self.map,
                                character: &self.character,
                                player: &self.player.pose(),
                                npcs: &self.npcs,
                            },
                            self.cursor,
                            self.clock.presentation_seconds(),
                        )
                    })
                {
                    self.held = false;
                    self.online_goal = None;
                    self.pending_pickup = None;
                    self.queued_jump = None;
                    if let Some(session) = &self.session {
                        let warehouse = session.npcs(None).is_some_and(|s| {
                            s.npcs.iter().any(|n| n.identity == id && n.kind == 3)
                        });
                        let shop = session.npcs(None).is_some_and(|s| {
                            s.npcs.iter().any(|n| n.identity == id && n.kind == 1)
                        });
                        if warehouse {
                            session.stop();
                            match session.warehouse_request(id, 0, 0, None) {
                                Ok(()) => self.world_ui.warehouse(id),
                                Err(e) => {
                                    self.front.notice = Some(e.to_string());
                                    self.front.edited();
                                }
                            }
                        } else if shop && self.world_ui.shop(id, &mut self.assets) {
                            session.stop();
                        } else if let Err(e) = session.contact(id) {
                            self.front.notice = Some(e.to_string());
                            self.front.edited();
                        }
                    }
                    return;
                }
                self.held = state == ElementState::Pressed;
                if self.held {
                    self.move_cursor();
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                if self.world_transfer && !self.world_ready {
                    return;
                }
                if self.front.page == frontend::Page::World
                    && !self.front.has_modal()
                    && event.physical_key == PhysicalKey::Code(KeyCode::Escape)
                    && !event.repeat
                    && self.world_ui.close()
                {
                    return;
                }
                if self.front.page == frontend::Page::World
                    && self.world_ui.editing()
                    && !self.front.has_modal()
                {
                    if !event.repeat {
                        match event.physical_key {
                            PhysicalKey::Code(KeyCode::Enter) => {
                                let command = self.world_ui.accept();
                                self.world_ui_command(command, event_loop);
                            }
                            PhysicalKey::Code(KeyCode::Backspace) => {
                                self.world_ui.bank_text("", true)
                            }
                            _ => {
                                if let Some(text) = event.text {
                                    self.world_ui.bank_text(&text, false);
                                }
                            }
                        }
                    }
                    return;
                }
                if self.front.page == frontend::Page::World
                    && self.world_ui.modal()
                    && !self.front.has_modal()
                {
                    if !event.repeat && event.physical_key == PhysicalKey::Code(KeyCode::Enter) {
                        let command = self.world_ui.accept();
                        self.world_ui_command(command, event_loop);
                    }
                    return;
                }
                if self.front.page == frontend::Page::World
                    && self.npc_dialog.visible()
                    && (self.npc_dialog.input_focused
                        || event.physical_key == PhysicalKey::Code(KeyCode::Escape))
                    && !self.front.has_modal()
                {
                    if !event.repeat {
                        match event.physical_key {
                            PhysicalKey::Code(KeyCode::Escape) => self.npc_answer(255),
                            PhysicalKey::Code(KeyCode::Enter) => {
                                if let Some((link, _, _)) = self.npc_dialog.page.input {
                                    if self.npc_dialog.input_focused {
                                        self.npc_answer(link);
                                    } else {
                                        self.npc_dialog.input_focused = true;
                                    }
                                }
                            }
                            PhysicalKey::Code(KeyCode::Backspace) => self.npc_dialog.backspace(),
                            _ => {
                                if let Some(text) = event.text {
                                    self.npc_dialog.insert(&text);
                                }
                            }
                        }
                    }
                    return;
                }
                if self.front.page != frontend::Page::World
                    || self.front.has_modal()
                    || event.physical_key == PhysicalKey::Code(KeyCode::Escape)
                {
                    self.front_key(&event, event_loop);
                    return;
                }
                match event.physical_key {
                    PhysicalKey::Code(code)
                        if !event.repeat
                            && !self.modifiers.control_key()
                            && !self.modifiers.alt_key()
                            && [
                                KeyCode::F1,
                                KeyCode::F2,
                                KeyCode::F3,
                                KeyCode::F4,
                                KeyCode::F5,
                                KeyCode::F6,
                                KeyCode::F7,
                                KeyCode::F8,
                                KeyCode::F9,
                                KeyCode::F10,
                            ]
                            .contains(&code) =>
                    {
                        let index = [
                            KeyCode::F1,
                            KeyCode::F2,
                            KeyCode::F3,
                            KeyCode::F4,
                            KeyCode::F5,
                            KeyCode::F6,
                            KeyCode::F7,
                            KeyCode::F8,
                            KeyCode::F9,
                            KeyCode::F10,
                        ]
                        .iter()
                        .position(|c| *c == code)
                        .expect("function key");
                        let command = self.world_ui.activate_hotbar(index);
                        self.world_ui_command(command, event_loop);
                    }
                    PhysicalKey::Code(code)
                        if !event.repeat && format!("{code:?}").starts_with("Key") =>
                    {
                        let name = format!("{code:?}");
                        if let Some(key) = name.as_bytes().get(3).copied()
                            && let Some(command) = self.world_ui.shortcut(key)
                        {
                            self.world_ui_command(command, event_loop);
                            if let Err(error) = self.world_ui.save() {
                                self.front.notice = Some(error.to_string());
                                self.front.edited();
                            }
                        }
                    }
                    PhysicalKey::Code(KeyCode::F2)
                        if !event.repeat && self.modifiers.control_key() =>
                    {
                        self.session = None;
                        self.appearance_job = None;
                        self.appearance_revision = None;
                        self.world_ui.clear();
                        self.world_job = None;
                        self.world_handoff = None;
                        self.world_progress = None;
                        self.world_textures = None;
                        self.npcs = npc::Scene::default();
                        self.front.return_login();
                        self.held = false;
                        self.queued_jump = None;
                        self.player.stop();
                        if let Some(session) = &self.session {
                            session.stop();
                        }
                        self.online_goal = None;
                        self.pending_pickup = None;
                    }
                    PhysicalKey::Code(KeyCode::Space) => {
                        self.pending_attack = None;
                        self.held = false;
                        self.queued_jump = None;
                        self.player.stop();
                        if let Some(session) = &self.session {
                            session.stop();
                        }
                        self.online_goal = None;
                        self.pending_pickup = None;
                    }
                    PhysicalKey::Code(KeyCode::Slash) if !event.repeat => {
                        self.player.running = !self.player.running;
                        if self.front.online
                            && let Some((target, _, false)) = self.online_goal
                        {
                            self.online_goal = None;
                            self.pending_pickup = None;
                            self.move_online_to(target, false);
                        }
                    }
                    PhysicalKey::Code(KeyCode::F6)
                        if !event.repeat && self.modifiers.control_key() =>
                    {
                        self.fps_limit = match self.fps_limit {
                            None => Some(30),
                            Some(30) => Some(60),
                            Some(60) => Some(144),
                            _ => None,
                        };
                        self.next_redraw = Instant::now();
                    }
                    _ => {}
                }
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                if now < self.next_redraw {
                    return;
                }
                let elapsed = now.duration_since(self.last);
                if elapsed > simulation_clock::MAX_GAP {
                    self.previous_pose = self.player.pose();
                }
                self.last = now;
                self.next_redraw = self.fps_limit.map_or(now, |fps| {
                    now + Duration::from_secs_f64(1.0 / f64::from(fps))
                });
                if self.front.page != frontend::Page::World {
                    self.last = now;
                    self.clock.reset();
                    self.previous_pose = self.player.pose();
                    self.draw_front(event_loop);
                    return;
                }
                // Native in-world transfer message; no login loading page/timer.
                if self.world_transfer && !self.world_ready {
                    let size = self.viewport().map(|v| v.max(1.) as u32);
                    let result = self
                        .transfer_view
                        .render(size)
                        .and_then(|(image, revision)| {
                            self.renderer
                                .as_mut()
                                .ok_or("Missing renderer")?
                                .draw_front(image, revision)
                        });
                    match result {
                        Ok(true) => {
                            self.transfer_presented = true;
                            if let Some(gate) = &mut self.world_handoff {
                                gate.transfer_presented = true;
                            }
                        }
                        Ok(false) => {}
                        Err(error) => {
                            eprintln!("Map transfer presentation: {error}");
                            event_loop.exit();
                        }
                    }
                    return;
                }
                if self.front.online
                    && let Some(snapshot) =
                        self.session.as_ref().and_then(|session| session.movement())
                {
                    // Movement is published by the network worker before the
                    // queued World event can be observed by the UI. Retain the
                    // old frame until that destination is installed.
                    if snapshot.location.map != self.map.id {
                        self.held = false;
                        self.queued_jump = None;
                        self.online_goal = None;
                        self.pending_pickup = None;
                        self.poll_network();
                        return;
                    }
                    if snapshot.epoch != self.movement_epoch {
                        self.movement_epoch = snapshot.epoch;
                        self.online_goal = None;
                        self.pending_pickup = None;
                        self.held = false;
                        self.queued_jump = None;
                    }
                    if let Err(error) = self.player.present_network(&self.map, snapshot, now) {
                        self.online_load_failed(error);
                        self.draw_front(event_loop);
                        return;
                    }
                    if let Some(audio) = &mut self.audio {
                        audio.update(&self.player);
                    }
                }
                let steps = self.clock.advance(elapsed);
                for _ in 0..steps {
                    if self.front.online {
                        continue;
                    }
                    self.previous_pose = self.player.pose();
                    if !self.player.moving()
                        && let Some(target) = self.queued_jump.take()
                    {
                        self.player
                            .jump(&self.map, target, self.character.duration(Action::Jump));
                    } else if self.held && !self.player.moving() {
                        self.move_cursor();
                    }
                    self.player.tick(simulation_clock::STEP.as_secs_f32());
                    if let Some(audio) = &mut self.audio {
                        audio.update(&self.player);
                    }
                }
                let pose = if self.front.online {
                    self.player.pose()
                } else {
                    movement::Pose::interpolate(
                        self.previous_pose,
                        self.player.pose(),
                        self.clock.alpha(),
                    )
                };
                let server = self.front.server_label();
                let telemetry = self
                    .session
                    .as_ref()
                    .map(|s| s.telemetry())
                    .unwrap_or_default();
                let cell = if self.front.online {
                    self.session
                        .as_ref()
                        .and_then(|s| s.movement())
                        .map(|s| [s.location.x, s.location.y])
                } else {
                    let [x, y] = self.player.cell();
                    Some([x.max(0) as u16, y.max(0) as u16])
                };
                let banner = world_info::line(
                    server,
                    cell,
                    telemetry.ping_ms,
                    self.world_fps,
                    telemetry.calendar(now),
                );
                let viewport = self.viewport();
                let overlay = if self.front.has_modal() {
                    self.world_dialog
                        .render(&self.front)
                        .map(|(i, r)| (i, r.wrapping_mul(2), world_dialog::panel(viewport)))
                } else {
                    self.npc_dialog.overlay(viewport)
                };
                if let Some(renderer) = &mut self.renderer {
                    let draw_started = Instant::now();
                    let result = renderer.set_world_info(&banner).and_then(|()| {
                        renderer.draw(
                            &mut self.assets,
                            renderer::Scene {
                                map: &self.map,
                                character: &self.character,
                                player: &pose,
                                npcs: &self.npcs,
                            },
                            self.clock.presentation_seconds(),
                            overlay,
                        )
                    });
                    match result {
                        Ok(true) => {
                            self.frame_stats_count += 1;
                            if self
                                .warmup_check
                                .as_mut()
                                .is_some_and(|check| check.frame(elapsed, draw_started.elapsed()))
                            {
                                self.finish_warmup_check(event_loop, None);
                                return;
                            }
                        }
                        Ok(false) => {}
                        Err(error) => {
                            self.error = Some(error.to_string());
                            event_loop.exit();
                            return;
                        }
                    }
                }
                if let Some(window) = &self.window {
                    let elapsed = self.frame_stats_since.elapsed();
                    if elapsed.as_secs_f64() >= 0.5 {
                        let seconds = elapsed.as_secs_f64();
                        let frames = f64::from(self.frame_stats_count);
                        self.world_fps = Some((frames / seconds).round() as u32);
                        let frame_time = if frames > 0.0 {
                            format!("{:.2} ms", seconds * 1000.0 / frames)
                        } else {
                            "-- ms".to_owned()
                        };
                        window.set_title(&format!(
                            "Conquer 5065 | {} | [{server}] | {} | {} | Zoom: {:.0}% | FPS: {:.1} | Frame: {frame_time} | Cap: {}",
                            if self.front.online {"Online"} else {"Offline preview"},
                            self.character.name,
                            self.character.profession_name(),
                            self.renderer.as_ref().map_or(100.0, |renderer| renderer.zoom_factor() * 100.0),
                            frames / seconds,
                            self.fps_limit
                                .map_or_else(|| "display".to_owned(), |fps| fps.to_string()),
                        ));
                        self.frame_stats_since = Instant::now();
                        self.frame_stats_count = 0;
                    }
                }
            }
            _ => {}
        }
    }
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.poll_network();
        self.update_status();
        if self.front.page == frontend::Page::World
            && (!self.front.online || self.world_ui.status.is_some())
        {
            let identity = self
                .world_ui
                .status
                .as_ref()
                .map_or(0, |s| s.character.identity);
            match self
                .world_ui
                .select_hotbar_profile(self.front.server_label(), identity)
            {
                Ok(true) => {
                    let kinds = self.world_ui.hotbar.item_types();
                    self.world_ui.catalog.prepare(&mut self.assets, kinds);
                }
                Ok(false) => {}
                Err(error) => eprintln!("Shortcut settings: {error}"),
            }
        }
        let viewport = self.viewport();
        self.world_ui.set_viewport(viewport);
        if self.front.has_modal() || self.front.page != frontend::Page::World {
            self.world_ui.cancel_pointer();
        }
        self.world_ui.pointer(
            if self.front.page == frontend::Page::World && !self.front.has_modal() {
                self.cursor
            } else {
                [-1.0, -1.0]
            },
            viewport,
        );
        let show_names = self.world_ui.preferences.show_names;
        let portrait = self.world_ui.portrait_rect(viewport);
        let layers = self.world_ui.gpu_layers(&self.character);
        if let Some(renderer) = &mut self.renderer {
            renderer.set_hud(layers, world_ui::viewport_rect(viewport), portrait);
            renderer.show_names = show_names;
            renderer.hud_above_dialog = !self.front.has_modal();
        }
        let preferences = &self.world_ui.preferences;
        if let Some(audio) = &mut self.audio {
            audio.set_volume(preferences.sound);
        }
        self.frontend_audio
            .set_levels(preferences.music, preferences.sound);
        self.world_audio.update(
            self.map.id,
            self.player.cell().map(|v| v.max(0) as u32),
            self.audio.as_ref().and_then(|a| a.mixer()),
            preferences.music,
            self.front.page == frontend::Page::World && self.world_ready,
        );
        self.update_npcs();
        if let Err(error) = self.update_world_handoff() {
            self.online_load_failed(error.to_string());
        }
        if self.warmup_check.is_some() {
            let error = self.front.error.clone().or_else(|| {
                self.warmup_check
                    .as_ref()
                    .filter(|check| check.timed_out())
                    .map(|_| "World warm-up check timed out".into())
            });
            if error.is_some() {
                self.finish_warmup_check(event_loop, error);
                return;
            }
        }
        self.update_attack();
        self.update_interactions();
        self.frontend_audio
            .update(self.audio.as_ref().and_then(|a| a.mixer()), &self.front);
        let pickup_hover = self.floor_hover().is_some();
        if self.player.moving() || !self.world_ready {
            self.npc_hover = false;
        }
        let npc_hover = self.npc_hover
            && self.focused
            && !self.player.moving()
            && self.front.page == frontend::Page::World
            && !self.front.has_modal()
            && !self.world_ui.contains(self.cursor, self.viewport())
            && !self.npc_dialog.contains(self.cursor, self.viewport());
        let over_dialog =
            self.npc_dialog.contains(self.cursor, self.viewport()) && !self.world_ui.modal();
        if let (Some(cursors), Some(window)) = (&mut self.cursors, &self.window) {
            let ui = self.front.page != frontend::Page::World || self.front.has_modal();
            let text = ui && matches!(self.front.hover, Some(frontend::Action::Focus(_)));
            let button =
                ui && self.front.hover.is_some() && !text || !ui && self.world_ui.hovered();
            let kind = if !ui && over_dialog {
                if self.npc_dialog.text_hovered() {
                    cursors::Kind::Text
                } else if self.npc_dialog.hovered() {
                    cursors::Kind::Button
                } else {
                    cursors::Kind::Normal
                }
            } else if text {
                cursors::Kind::Text
            } else if !ui && self.world_ui.repair_cursor() {
                cursors::Kind::Repair
            } else if !ui && self.world_ui.item_hovered() {
                cursors::Kind::Normal
            } else if button {
                cursors::Kind::Button
            } else if pickup_hover {
                cursors::Kind::Pickup
            } else if npc_hover {
                cursors::Kind::Npc
            } else {
                cursors::Kind::Normal
            };
            cursors.update(window, self.front_started.elapsed(), kind);
        }
        if let Some(window) = &self.window {
            if Instant::now() >= self.next_redraw {
                window.request_redraw();
                event_loop.set_control_flow(ControlFlow::Wait);
            } else {
                event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_redraw));
            }
        }
    }
}
impl App {
    fn floor_hover(&self) -> Option<u32> {
        if !self.focused
            || !self.world_ready
            || !self.front.online
            || self.front.page != frontend::Page::World
            || self.front.has_modal()
            || self.world_ui.contains(self.cursor, self.viewport())
            || self.npc_dialog.contains(self.cursor, self.viewport())
        {
            return None;
        }
        let renderer = self.renderer.as_ref()?;
        if renderer.minimap_contains(self.cursor) {
            return None;
        }
        renderer.ground_at(
            renderer::Scene {
                map: &self.map,
                character: &self.character,
                player: &self.player.pose(),
                npcs: &self.npcs,
            },
            self.cursor,
        )
    }
    fn world_ui_command(&mut self, command: world_ui::Command, event_loop: &ActiveEventLoop) {
        self.cancel_attack_intent();
        if self.world_ui.modal()
            || matches!(
                &command,
                world_ui::Command::Exit | world_ui::Command::Notice(_)
            )
        {
            self.held = false;
            self.online_goal = None;
            self.pending_pickup = None;
            self.queued_jump = None;
            self.player.stop();
            if let Some(session) = &self.session {
                session.stop();
            }
        }
        match command {
            world_ui::Command::CastSelf(skill) => {
                if let Some(session) = &self.session
                    && let Some(m) = session.movement()
                    && let Some(status) = session.status(None)
                    && self.world_ui.skill_enabled_for(&status, skill)
                    && let Err(error) = session.cast(skill, m.identity, m.destination())
                {
                    eprintln!("Skill activation: {error}");
                }
            }
            world_ui::Command::Purchase {
                revision,
                npc,
                item,
                quantity,
            } => {
                if let Err(e) = self
                    .session
                    .as_ref()
                    .ok_or_else(|| "An online character is required".into())
                    .and_then(|s| s.purchase(revision, npc, item, quantity))
                {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::OpenMall => {
                if !self.front.online || self.session.is_none() {
                    self.front.notice =
                        Some("The Shopping Mall requires an online character.".into());
                    self.front.edited();
                } else {
                    self.held = false;
                    self.online_goal = None;
                    self.pending_pickup = None;
                    self.queued_jump = None;
                    if let Some(session) = &self.session {
                        session.stop();
                    }
                    if !self
                        .world_ui
                        .shop(sandbox_net::items::MALL_ID, &mut self.assets)
                    {
                        self.front.notice =
                            Some("The Shopping Mall catalog is unavailable.".into());
                        self.front.edited();
                    }
                }
            }
            world_ui::Command::Repair {
                revision,
                npc,
                item,
            } => {
                let result = self
                    .session
                    .as_ref()
                    .ok_or_else(|| "Repair requires an online character".into())
                    .and_then(|s| s.repair_request(revision, npc, item));
                if let Err(error) = result {
                    self.front.notice = Some(error.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::Social(action) => {
                self.held = false;
                self.online_goal = None;
                self.pending_pickup = None;
                self.queued_jump = None;
                if self.front.online {
                    if let Some(session) = &self.session
                        && let Err(error) = session.social(action)
                    {
                        self.front.notice = Some(error.to_string());
                        self.front.edited();
                    }
                } else {
                    self.player.play_social(action);
                }
            }
            world_ui::Command::WalkRun => {
                self.player.running = !self.player.running;
                if self.front.online
                    && let Some((target, _, false)) = self.online_goal
                {
                    self.online_goal = None;
                    self.pending_pickup = None;
                    self.move_online_to(target, false);
                }
            }
            world_ui::Command::Bank {
                npc,
                amount,
                withdraw,
            } => {
                let result = self
                    .session
                    .as_ref()
                    .ok_or_else(|| "Warehouse actions require an online character".into())
                    .and_then(|s| s.warehouse_money(npc, amount, withdraw));
                if let Err(e) = result {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::Warehouse {
                revision,
                npc,
                action,
                item,
            } => {
                let result = self
                    .session
                    .as_ref()
                    .ok_or_else(|| "Warehouse actions require an online character".into())
                    .and_then(|s| s.warehouse_request(npc, action, item, Some(revision)));
                if let Err(e) = result {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::Drop { revision, identity } => {
                use std::hash::BuildHasher;
                let seed = std::collections::hash_map::RandomState::new().hash_one(identity);
                let result = self
                    .session
                    .as_ref()
                    .ok_or_else(|| "Dropping requires an online character".into())
                    .and_then(|s| {
                        let m = s.movement().ok_or("World is not ready")?;
                        let npcs = s.npcs(None).ok_or("NPC state is not ready")?;
                        let snapshot = s.status(None).ok_or("Character state is not ready")?;
                        let origin = [m.location.x, m.location.y];
                        let target = sandbox_net::items::drop_tile_random(origin, seed, |p| {
                            self.map.walkable([i32::from(p[0]), i32::from(p[1])])
                                && !npcs.npcs.iter().any(|n| [n.x, n.y] == p)
                                && !snapshot.ground.iter().any(|i| [i.x, i.y] == p)
                        })
                        .ok_or("No empty nearby tile is available for this item")?;
                        s.item_request(
                            revision,
                            identity,
                            3,
                            sandbox_net::items::drop_position(target[0], target[1]),
                        )
                    });
                if let Err(e) = result {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::Shop {
                revision,
                npc,
                item,
                sell,
            } => {
                let result = self
                    .session
                    .as_ref()
                    .ok_or_else(|| "Shop actions require an online character".into())
                    .and_then(|s| s.shop_request(revision, npc, item, sell));
                if let Err(e) = result {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::Allocate { revision, points } => {
                let result = self
                    .session
                    .as_ref()
                    .ok_or_else(|| "Attribute allocation requires an online character".into())
                    .and_then(|s| s.allocate(revision, points));
                if let Err(e) = result {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                } else {
                    self.world_ui.allocation_sent(points);
                }
            }
            world_ui::Command::Item {
                revision,
                identity,
                kind,
                parameter,
            } => {
                let result = self
                    .session
                    .as_ref()
                    .ok_or_else(|| "Item actions require an online character".into())
                    .and_then(|s| s.item_request(revision, identity, kind, parameter));
                if let Err(e) = result {
                    self.front.notice = Some(e.to_string());
                    self.front.edited();
                }
            }
            world_ui::Command::None => {}
            world_ui::Command::Notice(text) => {
                self.front.notice = Some(text);
                self.front.edited();
            }
            world_ui::Command::Exit => {
                self.world_ui.close();
                let event = self
                    .front
                    .apply(frontend::Action::Exit, self.front_started.elapsed());
                self.front_event(event, event_loop);
            }
            world_ui::Command::Resize(size) => {
                if let Some(window) = &self.window {
                    window.set_fullscreen(None);
                    let _ =
                        window.request_inner_size(winit::dpi::PhysicalSize::new(size[0], size[1]));
                }
            }
            world_ui::Command::Fullscreen => {
                if let Some(window) = &self.window {
                    window.set_fullscreen(Some(winit::window::Fullscreen::Borderless(None)));
                }
            }
        }
    }
    fn update_status(&mut self) {
        let Some(session) = &self.session else {
            return;
        };
        if let Some(status) = session.status(self.world_ui.status.as_ref().map(|s| s.revision)) {
            if let Some(renderer) = &mut self.renderer {
                renderer.set_ground(
                    status
                        .ground
                        .iter()
                        .cloned()
                        .map(|i| {
                            let path = self.world_ui.catalog.floor_path(i.kind, i.color);
                            (i, path)
                        })
                        .collect(),
                );
            }
            self.world_ui.catalog.prepare_colored(
                &mut self.assets,
                status.items.iter().map(|i| (i.kind, i.color)),
            );
            if let Some(w) = &status.warehouse {
                self.world_ui.catalog.prepare_colored(
                    &mut self.assets,
                    w.items.iter().map(|i| (i.kind, i.color())),
                );
            }
            self.world_ui.update(status);
        }
        if self
            .appearance_job
            .as_ref()
            .is_some_and(|job| job.is_finished())
        {
            let result = self
                .appearance_job
                .take()
                .expect("finished appearance job")
                .join();
            if self.world_ui.status.as_ref().map(|s| s.appearance_revision)
                == self.appearance_revision
            {
                match result {
                    Ok(Ok(appearance)) => {
                        self.character = appearance.character;
                        if let Some(renderer) = &mut self.renderer {
                            for (path, image) in appearance.textures {
                                renderer.prepare_texture(&path, Some(image));
                            }
                            renderer.reset_character();
                        }
                        if let Some(audio) = &mut self.audio {
                            audio.apply(appearance.audio);
                        }
                    }
                    _ => {
                        self.front.notice=Some("The server changed your appearance, but its assets could not be loaded.".into());
                        self.front.edited();
                    }
                }
            }
        }
        let Some(status) = &self.world_ui.status else {
            return;
        };
        if self.world_ready
            && self.appearance_job.is_none()
            && Some(status.appearance_revision) != self.appearance_revision
            && let Some(movement) = session.movement()
        {
            let world = sandbox_net::packet::World {
                character: status.character.clone(),
                items: status.items.clone(),
                location: movement.location,
            };
            let root = self.asset_root.clone();
            self.appearance_revision = Some(status.appearance_revision);
            self.appearance_job = Some(std::thread::spawn(move || {
                online_world::Appearance::prepare(&root, &world).map_err(|e| e.to_string())
            }));
        }
        let health = status
            .attributes
            .get(&0)
            .copied()
            .unwrap_or(0)
            .min(u32::MAX as u64) as u32;
        let maximum = self
            .world_ui
            .maximum_health()
            .unwrap_or(0)
            .min(u32::MAX as u64) as u32;
        if (self.character.health, self.character.maximum_health) != (health, maximum) {
            self.character.health = health;
            self.character.maximum_health = maximum;
            if let Some(renderer) = &mut self.renderer {
                renderer.reset_character();
            }
        }
    }
    fn ui_hit(&self) -> Option<frontend::Action> {
        if self.front.page == frontend::Page::World {
            world_dialog::hit(&self.front, self.cursor, self.viewport())
        } else {
            frontend_view::hit(&self.front, self.cursor, self.viewport())
        }
    }
    fn viewport(&self) -> [f32; 2] {
        self.window.as_ref().map_or([1024.0, 768.0], |w| {
            [w.inner_size().width as f32, w.inner_size().height as f32]
        })
    }
    fn front_event(&mut self, event: frontend::Event, event_loop: &ActiveEventLoop) {
        match event {
            frontend::Event::None => {}
            frontend::Event::Disconnect => {
                self.session = None;
                self.appearance_job = None;
                self.appearance_revision = None;
                self.world_ui.clear();
                self.world_job = None;
                self.world_handoff = None;
                self.world_progress = None;
                self.world_textures = None;
                self.world_ready = false;
                self.npcs = npc::Scene::default();
            }
            frontend::Event::Connect(login) => {
                self.online_goal = None;
                self.pending_pickup = None;
                self.movement_epoch = 0;
                self.session = None;
                self.appearance_job = None;
                self.appearance_revision = None;
                self.world_ui.clear();
                self.world_job = None;
                self.world_handoff = None;
                self.world_progress = None;
                self.world_textures = None;
                self.world_ready = false;
                self.npcs = npc::Scene::default();
                match sandbox_net::session::Session::start(
                    self.asset_root.join("Conquer.exe"),
                    login,
                ) {
                    Ok(session) => self.session = Some(session),
                    Err(error) => {
                        self.front.return_login();
                        self.front.error = Some(format!("Could not start connection: {error}"));
                    }
                }
            }
            frontend::Event::Exit => event_loop.exit(),
            frontend::Event::SaveHistory => {
                if let Err(error) = account_history::write(&self.profile_path, &self.front.history)
                {
                    self.front.error = Some(format!("Could not save account history: {error}"));
                    self.front.revision += 1;
                }
            }
            frontend::Event::Prepare(created) => {
                self.world_ready = false;
                let root = self.asset_root.clone();
                self.character_job = Some(std::thread::spawn(move || {
                    if ![10, 20, 40, 100].contains(&created.profession) {
                        return Err("Invalid starting profession".into());
                    }
                    let mut assets = Assets::open(&root).map_err(|e| e.to_string())?;
                    let mut character = character::Character::load_preview(
                        &mut assets,
                        created.body,
                        created.profession,
                    )
                    .map_err(|e| e.to_string())?;
                    character.name = created.name;
                    Ok(character)
                }));
            }
            frontend::Event::CreateOnline(created) => {
                let body = created.body + if created.body <= 2 { 2000 } else { 1000 };
                let result = self
                    .session
                    .as_ref()
                    .ok_or("Creation session is closed")
                    .and_then(|session| {
                        session
                            .create_character(&created.name, body as u16, created.profession)
                            .map_err(|_| "Character creation request was not accepted")
                    });
                if let Err(error) = result {
                    self.front.page = frontend::Page::Details;
                    self.front.error = Some(error.into());
                }
            }
        }
    }
    fn front_key(&mut self, event: &winit::event::KeyEvent, event_loop: &ActiveEventLoop) {
        let now = self.front_started.elapsed();
        let page = self.front.page;
        if self.front.has_modal()
            && !matches!(
                event.physical_key,
                PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Escape)
            )
        {
            return;
        }
        match event.physical_key {
            PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) if !event.repeat => {
                let cue = if self.front.has_modal() {
                    self.front.modal_action()
                } else if self.front.history_open {
                    frontend::Action::ChooseAccount(self.front.history_index)
                } else {
                    match self.front.page {
                        frontend::Page::Login => frontend::Action::Login,
                        frontend::Page::Class => frontend::Action::Next,
                        frontend::Page::Details => frontend::Action::Create,
                        _ => frontend::Action::Accept,
                    }
                };
                self.frontend_audio.click(
                    self.audio.as_ref().and_then(|a| a.mixer()),
                    self.front.page,
                    cue,
                );
                let action = self.front.enter(now);
                self.front_event(action, event_loop);
            }
            PhysicalKey::Code(KeyCode::Escape) if !event.repeat => {
                if self.front.has_modal() {
                    self.frontend_audio.click(
                        self.audio.as_ref().and_then(|a| a.mixer()),
                        page,
                        frontend::Action::DialogCancel,
                    );
                }
                self.ui_pressed = None;
                self.front.pressed = None;
                if page == frontend::Page::World {
                    self.held = false;
                    self.queued_jump = None;
                    self.player.stop();
                    if let Some(session) = &self.session {
                        session.stop();
                    }
                    self.online_goal = None;
                    self.pending_pickup = None;
                }
                let event = self.front.escape(now);
                self.front.hover = self.ui_hit();
                self.front_event(event, event_loop);
            }
            PhysicalKey::Code(KeyCode::Tab) => self.front.tab(self.modifiers.shift_key()),
            PhysicalKey::Code(KeyCode::ArrowDown | KeyCode::ArrowUp)
                if self.front.page == frontend::Page::Login
                    && self.front.focus == frontend::Field::Account =>
            {
                if !self.front.history_open {
                    self.front.history_open = true;
                    self.front.history_index = 0;
                } else if !self.front.history.is_empty() {
                    let len = self.front.history.len();
                    self.front.history_index =
                        if event.physical_key == PhysicalKey::Code(KeyCode::ArrowDown) {
                            (self.front.history_index + 1) % len
                        } else {
                            (self.front.history_index + len - 1) % len
                        };
                }
                self.front.edited();
            }
            _ => {
                let control = self.modifiers.control_key();
                let visual = self.front.focus != frontend::Field::Password;
                if let Some(input) = self.front.input() {
                    match event.physical_key {
                        PhysicalKey::Code(KeyCode::Backspace) => input.backspace(),
                        PhysicalKey::Code(KeyCode::Delete) => input.delete(),
                        PhysicalKey::Code(KeyCode::ArrowLeft) => {
                            if let Some(caret) = visual
                                .then(|| {
                                    unicode_text::visual_move(&input.value, input.caret, false)
                                })
                                .flatten()
                            {
                                input.caret = caret;
                                input.selected = false;
                            } else {
                                input.left();
                            }
                        }
                        PhysicalKey::Code(KeyCode::ArrowRight) => {
                            if let Some(caret) = visual
                                .then(|| unicode_text::visual_move(&input.value, input.caret, true))
                                .flatten()
                            {
                                input.caret = caret;
                                input.selected = false;
                            } else {
                                input.right();
                            }
                        }
                        PhysicalKey::Code(KeyCode::Home) => {
                            input.caret = 0;
                            input.selected = false;
                        }
                        PhysicalKey::Code(KeyCode::End) => {
                            input.caret = input.value.len();
                            input.selected = false;
                        }
                        PhysicalKey::Code(KeyCode::KeyA) if control => input.selected = true,
                        _ if !control && !self.modifiers.alt_key() => {
                            if let Some(text) = &event.text {
                                self.frontend_audio
                                    .typing(self.audio.as_ref().and_then(|a| a.mixer()), page);
                                input.insert(text);
                            }
                        }
                        _ => {}
                    }
                    self.front.edited();
                }
            }
        }
    }
    fn poll_network(&mut self) {
        let events = self
            .session
            .as_ref()
            .map_or_else(Vec::new, |s| s.events.try_iter().take(16).collect());
        for event in events {
            match event {
                sandbox_net::session::Event::Phase(phase) => {
                    self.front.online_phase = Some(phase);
                    self.front.revision = self.front.revision.wrapping_add(1);
                }
                sandbox_net::session::Event::Character(character) => {
                    if self.warmup_check.is_some() && character.name != "Test[PM]" {
                        self.online_load_failed(
                            "Warm-up check expected the private Test[PM] fixture".into(),
                        );
                        continue;
                    }
                    eprintln!(
                        "Received character {} (level {})",
                        character.name, character.level
                    );
                    self.front.revision = self.front.revision.wrapping_add(1);
                }
                sandbox_net::session::Event::CreationRequired => {
                    self.front.page = frontend::Page::Class;
                    self.front.online_phase = None;
                    self.front.online_progress = None;
                    self.front.edited();
                }
                sandbox_net::session::Event::CreationRejected(error) => {
                    self.front.page = frontend::Page::Details;
                    self.front.error = Some(error);
                    self.front.edited();
                }
                sandbox_net::session::Event::CreationAccepted => {
                    self.front.page = frontend::Page::Loading(
                        frontend::Destination::World,
                        self.front_started.elapsed(),
                    );
                    self.front.online_phase =
                        Some(sandbox_net::session::Phase::WaitingForCharacter);
                    self.front.edited();
                }
                sandbox_net::session::Event::World(world) => {
                    self.world_started = Some(Instant::now());
                    eprintln!(
                        "Preparing server map {} at ({},{})",
                        world.location.map, world.location.x, world.location.y
                    );
                    self.world_transfer = self.front.page == frontend::Page::World;
                    self.transfer_presented = false;
                    let appearance_revision = self
                        .session
                        .as_ref()
                        .and_then(|s| s.status(None))
                        .map(|s| s.appearance_revision);
                    let reuse = online_world::Reuse {
                        character: (self.world_transfer
                            && appearance_revision.is_some()
                            && self.appearance_revision == appearance_revision
                            && self.appearance_job.is_none())
                        .then(|| self.character.clone()),
                        textures: if self.world_transfer {
                            self.renderer
                                .as_ref()
                                .map_or_else(Default::default, |r| r.prepared_paths())
                        } else {
                            Default::default()
                        },
                    };
                    self.appearance_job = None;
                    self.appearance_revision = appearance_revision;
                    self.world_handoff = None;
                    if let Some(renderer) = &mut self.renderer {
                        renderer.stop_streaming();
                    }
                    if !self.world_transfer {
                        self.front.page = frontend::Page::Loading(
                            frontend::Destination::World,
                            self.front_started.elapsed(),
                        );
                    }
                    self.front.online_phase = Some(sandbox_net::session::Phase::WorldReceived);
                    self.front.notice = None;
                    self.front.confirmation = None;
                    self.front.edited();
                    self.world_ready = false;
                    self.held = false;
                    self.queued_jump = None;
                    self.online_goal = None;
                    self.pending_pickup = None;
                    self.npcs = npc::Scene::default();
                    self.npc_dialog
                        .replace(&mut self.assets, sandbox_net::dialog::Snapshot::default());
                    let root = self.asset_root.clone();
                    let progress = Arc::new(online_world::Progress::default());
                    self.world_progress = Some(progress.clone());
                    let (sender, receiver) = std::sync::mpsc::sync_channel(4);
                    self.world_textures = Some(receiver);
                    let viewport = self.viewport();
                    self.world_job = Some(std::thread::spawn(move || {
                        online_world::Loaded::prepare_with_reuse(
                            &root, &world, &progress, sender, viewport, reuse,
                        )
                        .map_err(|e| e.to_string())
                    }));
                }
                sandbox_net::session::Event::Failed(error) => {
                    eprintln!("Online session failed: {error}");
                    self.session = None;
                    self.appearance_job = None;
                    self.appearance_revision = None;
                    self.world_ui.clear();
                    self.world_job = None;
                    self.world_handoff = None;
                    self.world_progress = None;
                    self.world_textures = None;
                    self.world_ready = false;
                    self.npcs = npc::Scene::default();
                    self.front.return_login();
                    self.front.error = Some(format!("Connection failed: {error}"));
                }
            }
        }
        let mut textures_pending = self.world_textures.is_some();
        if let (Some(receiver), Some(renderer)) = (&self.world_textures, &mut self.renderer) {
            let started = Instant::now();
            for _ in 0..2 {
                match receiver.try_recv() {
                    Ok((path, image)) => {
                        renderer.prepare_texture(&path, image);
                        if let Some(progress) = &self.world_progress {
                            progress
                                .uploaded
                                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        }
                        textures_pending = true;
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        textures_pending = false;
                        break;
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                }
                if started.elapsed() >= Duration::from_millis(4) {
                    break;
                }
            }
        }
        if let Some(progress) = &self.world_progress {
            self.front.online_progress = Some(progress.status());
        }
        if !textures_pending && self.world_job.as_ref().is_some_and(|job| job.is_finished()) {
            let result = self.world_job.take().expect("finished world job").join();
            match result {
                Ok(Ok(mut world)) if self.session.is_some() => {
                    if let (Some(renderer), Some(assets)) =
                        (&mut self.renderer, world.stream_assets.take())
                        && let Err(error) = renderer.enable_streaming(assets)
                    {
                        self.online_load_failed(error.to_string());
                        return;
                    }
                    self.map = world.map;
                    self.character = world.character;
                    self.player = world.player;
                    if let Some(audio) = &mut self.audio {
                        audio.reset_combat();
                    }
                    self.previous_pose = self.player.pose();
                    self.initial_spawn = self.player.cell();
                    self.held = false;
                    self.queued_jump = None;
                    self.clock.reset();
                    self.last = Instant::now();
                    if let Some(renderer) = &mut self.renderer {
                        if !world.appearance_reused {
                            renderer.reset_character();
                        }
                        renderer.set_map_effects(std::mem::take(&mut world.effects));
                        renderer.prepare_minimap(self.map.id, world.minimap.take());
                    }
                    if let (Some(audio), Some(prepared)) = (&mut self.audio, world.audio.take()) {
                        audio.apply(prepared);
                    }
                    self.world_ready = false;
                    self.world_progress = None;
                    self.world_textures = None;
                    self.world_handoff = Some(world_handoff::Handoff {
                        requires_loading_frame: !self.world_transfer,
                        transfer_presented: self.transfer_presented,
                        animations_warmed: world.appearance_reused,
                        started: self.world_started.take().unwrap_or_else(Instant::now),
                        ..Default::default()
                    });
                    self.front.online_progress = Some((0.95, String::new()));
                    self.front.edited();
                }
                Ok(Err(error)) => self.online_load_failed(error),
                Err(_) => self.online_load_failed("Online world asset worker failed".into()),
                _ => {}
            }
        }
    }
    fn update_world_handoff(&mut self) -> Result<()> {
        let Some(gate) = &mut self.world_handoff else {
            return Ok(());
        };
        let Some(renderer) = &mut self.renderer else {
            return Ok(());
        };
        renderer.poll_gpu()?;
        if gate.revision != self.npcs.revision || !self.npcs.ready() || !renderer.assets_ready() {
            if gate.fence.is_some() {
                gate.invalidate();
            }
            gate.revision = self.npcs.revision;
        }
        if gate.ready() {
            let points = self
                .map
                .data
                .portals
                .iter()
                .filter_map(|p| Some([u16::try_from(p.x).ok()?, u16::try_from(p.y).ok()?]))
                .collect();
            if let Some(session) = &self.session
                && session.configure_portals(self.map.id, points)?
            {
                if let Some(check) = &mut self.warmup_check {
                    let snapshot = session.movement().ok_or("Missing warm-up movement state")?;
                    check.input_ready = session.plan(sandbox_net::movement::Plan::Route {
                        epoch: snapshot.epoch,
                        from: snapshot.destination(),
                        cells: Vec::new(),
                        running: false,
                        durations: [Duration::from_millis(200); 4],
                    })?;
                    check.handoff = Some(
                        serde_json::json!({"passes":gate.passes,"gpuComplete":gate.gpu_ready(),"barPresented":gate.bar_presented,"barComplete":self.front_view.loading_complete(),"npcsReady":self.npcs.ready(),"texturesIdle":renderer.assets_ready(),"warmupSeconds":gate.started.elapsed().as_secs_f64()}),
                    );
                }
                eprintln!(
                    "World handoff ready after {:.2}s: GPU complete, NPCs ready, {}",
                    gate.started.elapsed().as_secs_f64(),
                    if gate.requires_loading_frame {
                        "full bar presented"
                    } else {
                        "direct map transfer"
                    }
                );
                self.world_ready = true;
                self.world_transfer = false;
                self.front.page = frontend::Page::World;
                self.front.online_phase = None;
                self.front.online_progress = None;
                self.front.notice = None;
                self.front.edited();
                self.held = false;
                self.online_goal = None;
                self.pending_pickup = None;
                self.queued_jump = None;
                self.last = Instant::now();
                self.frame_stats_since = self.last;
                self.frame_stats_count = 0;
                self.clock.reset();
                self.previous_pose = self.player.pose();
                self.world_handoff = None;
            }
            return Ok(());
        }
        if gate.gpu_ready() {
            self.front.online_progress = Some((1.0, String::new()));
            return Ok(());
        }
        if gate.fence.is_some() {
            return Ok(());
        }
        if gate
            .last_draw
            .is_some_and(|last| last.elapsed() < Duration::from_millis(33))
        {
            return Ok(());
        }
        gate.last_draw = Some(Instant::now());
        let mut pose = self.player.pose();
        pose.action = if gate.animations_warmed {
            Action::Idle
        } else {
            Action::ALL[gate.passes % Action::ALL.len()]
        };
        pose.progress = (pose.action != Action::Idle).then_some(0.5);
        renderer.set_server_name(self.front.server_label())?;
        renderer.warm_scene(
            &mut self.assets,
            renderer::Scene {
                map: &self.map,
                character: &self.character,
                player: &pose,
                npcs: &self.npcs,
            },
            gate.passes as f32 * 0.1,
        )?;
        gate.passes += 1;
        if gate.passes >= gate.required_passes() && self.npcs.ready() && renderer.assets_ready() {
            gate.fence = Some(renderer.gpu_fence());
        }
        Ok(())
    }
    fn cancel_attack_intent(&mut self) {
        let approaching = self
            .pending_attack
            .take()
            .is_some_and(|(_, _, _, _, _, engaged)| !engaged);
        if let Some(session) = &self.session {
            if approaching {
                // Stop future chase steps; the last committed step can finish.
                self.online_goal = None;
                self.held = false;
                session.stop();
            } else {
                session.cancel_attack();
            }
        }
        // Do not clear combat presentation events or reset their animation clock.
        // Cancelling an intent never truncates the accepted attack's finite clip.
    }
    fn attack_animating(&self) -> bool {
        if self.session.as_ref().is_some_and(|s| s.attack_busy()) {
            return true;
        }
        self.npcs
            .actors
            .events
            .iter()
            .rev()
            .find_map(|(_, received, event)| {
                if let sandbox_net::combat::Event::AttackStarted(p) = event
                    && p.actor == self.npcs.local_identity
                {
                    Some(
                        received.elapsed()
                            < sandbox_net::combat::attack_duration(
                                self.character.duration(Action::Attack),
                                self.npcs.actors.local_flags,
                            ),
                    )
                } else {
                    None
                }
            })
            .unwrap_or(false)
    }
    fn update_attack(&mut self) {
        if !self.attack_animating()
            && self
                .session
                .as_ref()
                .and_then(|s| s.movement())
                .is_some_and(|m| m.step.is_none())
            && let Some(target) = self.queued_jump.take()
        {
            self.move_online_to(target, true);
        }
        let Some((target, map, epoch, next, repeating, engaged)) = self.pending_attack else {
            return;
        };
        if !self.focused
            || !self.world_ready
            || self.front.page != frontend::Page::World
            || self.front.has_modal()
            || self.world_ui.modal()
        {
            self.pending_attack = None;
            return;
        }
        let Some(session) = &self.session else {
            self.pending_attack = None;
            return;
        };
        let Some(m) = session.movement() else {
            self.pending_attack = None;
            return;
        };
        let Some(actor) = self.npcs.actors.records.get(&target) else {
            self.pending_attack = None;
            return;
        };
        if (m.location.map, m.epoch) != (map, epoch)
            || session.status(None).is_none_or(|s| {
                s.attributes
                    .get(&0)
                    .copied()
                    .unwrap_or(u64::from(s.character.health))
                    == 0
            })
            || actor.motion == sandbox_net::actors::Motion::Dead
            || actor
                .attributes
                .get(&0)
                .copied()
                .unwrap_or(u64::from(actor.spawn.health))
                == 0
        {
            self.pending_attack = None;
            session.cancel_attack();
            return;
        }
        let from = m.destination();
        let to = actor.position;
        let distance = from[0].abs_diff(to[0]).max(from[1].abs_diff(to[1]));
        if distance <= 1 {
            if engaged {
                return;
            }
            session.stop();
            self.online_goal = None;
            if m.step.is_none() && !self.player.moving() {
                let _ = session.set_attack_clip(
                    self.character
                        .duration(Action::Attack)
                        .clamp(Duration::from_millis(100), Duration::from_secs(5)),
                );
                let facing = u16::from(motion_math::direction_towards(
                    from.map(f32::from),
                    to.map(f32::from),
                ));
                if m.location.facing != facing {
                    let _ = session.plan(sandbox_net::movement::Plan::Face {
                        epoch: m.epoch,
                        facing,
                    });
                }
                self.pending_attack = repeating.then_some((target, map, epoch, next, true, true));
                let request = if repeating {
                    session.repeat_attack(
                        target,
                        self.character
                            .duration(Action::Attack)
                            .clamp(Duration::from_millis(100), Duration::from_secs(5)),
                    )
                } else {
                    session.attack(target)
                };
                if let Err(error) = request {
                    self.pending_attack = None;
                    self.front.notice = Some(error.to_string());
                    self.front.edited();
                }
            }
            return;
        }
        if engaged {
            session.cancel_attack();
        }
        if Instant::now() < next {
            return;
        }
        let mut candidates: Vec<_> = sandbox_net::movement::DIRECTIONS
            .into_iter()
            .map(|delta| [i32::from(to[0]) + delta[0], i32::from(to[1]) + delta[1]])
            .collect();
        candidates.sort_by_key(|goal| {
            goal[0].abs_diff(i32::from(from[0])) + goal[1].abs_diff(i32::from(from[1]))
        });
        let Some((goal, cells)) = candidates.into_iter().find_map(|goal| {
            movement::network_route(&self.map, from, goal).map(|cells| (goal, cells))
        }) else {
            self.pending_attack = None;
            return;
        };
        if self.online_goal != Some((goal, self.player.running, false)) {
            match session.plan(sandbox_net::movement::Plan::Route {
                epoch,
                from,
                cells,
                running: self.player.running,
                durations: self.character.step_durations(),
            }) {
                Ok(true) => self.online_goal = Some((goal, self.player.running, false)),
                Ok(false) => return,
                Err(error) => {
                    self.pending_attack = None;
                    self.front.notice = Some(error.to_string());
                    self.front.edited();
                    return;
                }
            }
        }
        self.pending_attack = Some((
            target,
            map,
            epoch,
            Instant::now() + Duration::from_millis(200),
            repeating,
            false,
        ));
    }
    fn update_interactions(&mut self) {
        if self.front.page != frontend::Page::World {
            return;
        }
        let Some(session) = &self.session else {
            return;
        };
        if let Some(intent) = self.pending_pickup {
            let state = session
                .movement()
                .zip(self.world_ui.status.as_ref())
                .map(|(m, s)| {
                    intent.poll(
                        m,
                        s.ground
                            .iter()
                            .find(|i| i.identity == intent.identity)
                            .map(|i| [i.x, i.y]),
                        self.player.position,
                    )
                });
            if !self.focused
                || !self.world_ready
                || self.front.has_modal()
                || self.world_ui.modal()
                || !matches!(state, Some(pickup::State::Waiting))
            {
                self.pending_pickup = None;
                if self.focused
                    && self.world_ready
                    && !self.front.has_modal()
                    && !self.world_ui.modal()
                    && state == Some(pickup::State::Ready)
                    && let Err(error) = session.pickup(intent.identity)
                {
                    self.front.notice = Some(error.to_string());
                    self.front.edited();
                }
            }
        }
        let page = session.dialog();
        if let Some(id) = self.world_ui.service() {
            let nearby = session
                .npcs(None)
                .zip(session.movement())
                .is_some_and(|(n, m)| {
                    n.npcs.iter().any(|n| {
                        n.identity == id
                            && n.x.abs_diff(m.location.x) <= 18
                            && n.y.abs_diff(m.location.y) <= 18
                    })
                });
            if !nearby {
                self.world_ui.close();
            }
        }
        if page.revision != self.npc_dialog.page.revision {
            self.interaction_since = Instant::now();
            self.npc_pressed = None;
            self.npc_dialog.replace(&mut self.assets, page);
            let pointer = if self.npc_dialog.contains(self.cursor, self.viewport())
                && !self.world_ui.modal()
            {
                [-1.; 2]
            } else {
                self.cursor
            };
            self.world_ui.pointer(pointer, self.viewport());
        }
        self.npc_dialog.pointer(self.cursor, self.viewport());
        if self.npc_dialog.visible()
            && self.npc_dialog.page.awaiting
            && self.interaction_since.elapsed() > Duration::from_secs(8)
        {
            let _ = session.answer(self.npc_dialog.page.revision, 255, "");
            self.front.notice=Some("The NPC did not return a dialog page. This special service may not be supported yet.".into());
            self.front.edited();
        }
    }
    fn finish_warmup_check(&mut self, event_loop: &ActiveEventLoop, error: Option<String>) {
        if error.is_none()
            && let Some(check) = &mut self.warmup_check
        {
            if let Some(status) = &self.world_ui.status
                && let Some(handoff) = &mut check.handoff
            {
                handoff["liveAttributes"] = serde_json::json!(status.attributes);
                handoff["displayCapacities"] =
                    serde_json::json!(self.world_ui.display_capacities());
                handoff["battlePower"] =
                    serde_json::json!(sandbox_net::battle_power::calculate(status).total());
                handoff["nobilityBonus"] =
                    serde_json::json!(status.nobility.as_ref().map(|n| n.bonus));
                handoff["nobilityPacketBytes"] =
                    serde_json::json!(status.nobility.as_ref().map(|n| n.raw.len()));
            }
            if let Err(error) = self
                .world_ui
                .export(&check.output.with_extension("ui"), &self.character)
            {
                self.error = Some(format!("UI export failed: {error}"));
            }
        }
        if let Some(check) = self.warmup_check.take()
            && let Err(failure) = check.finish(error.as_deref())
        {
            self.error = Some(failure.to_string());
        }
        self.session = None;
        self.appearance_job = None;
        self.appearance_revision = None;
        self.world_ui.clear();
        event_loop.exit();
    }
    fn npc_answer(&mut self, link: u8) {
        if let Some(session) = &self.session
            && let Err(error) =
                session.answer(self.npc_dialog.page.revision, link, &self.npc_dialog.input)
        {
            self.front.notice = Some(error.to_string());
            self.front.edited();
        }
    }
    fn update_npcs(&mut self) {
        if let Some(status) = &self.world_ui.status
            && self.npcs.actors.learned != status.skills
        {
            self.npcs.actors.learned = status.skills.clone();
        }
        if self.npcs.actors.magic.is_none() {
            self.npcs.actors.magic = Some(self.world_ui.magic.clone());
        }
        if self.npcs.actors.status_catalog.is_none() {
            self.npcs.actors.status_catalog = Some(self.world_ui.status_effects.clone());
        }
        if let Some(session) = &self.session {
            self.npcs.local_identity = session.movement().map_or(0, |s| s.identity);
            if let Some(snapshot) = session.npcs(self.npcs.revision) {
                self.npcs.replace(snapshot);
            }
            let flags = self
                .world_ui
                .status
                .as_ref()
                .and_then(|s| s.attributes.get(&26))
                .copied()
                .unwrap_or(0);
            self.npcs
                .actors
                .sync_status(self.npcs.local_identity, flags);
            if self.world_ready
                && self.front.page == frontend::Page::World
                && let Some(audio) = &mut self.audio
            {
                audio.combat(
                    &self.npcs.actors.events,
                    self.npcs.local_identity,
                    &self.npcs.actors,
                );
            }
            if self.front.page == frontend::Page::World
                || self.world_job.is_some()
                || self.world_handoff.is_some()
            {
                self.npcs.poll(&self.asset_root);
            }
        }
    }
    fn online_load_failed(&mut self, error: String) {
        eprintln!("Online world load failed: {error}");
        self.session = None;
        self.appearance_job = None;
        self.appearance_revision = None;
        self.world_ui.clear();
        self.world_handoff = None;
        self.world_progress = None;
        self.world_textures = None;
        self.world_ready = false;
        self.npcs = npc::Scene::default();
        self.front.return_login();
        self.front.error = Some(format!("Could not load server world: {error}"));
    }
    fn draw_front(&mut self, event_loop: &ActiveEventLoop) {
        if self
            .character_job
            .as_ref()
            .is_some_and(|job| job.is_finished())
        {
            let result = self.character_job.take().map(|job| job.join());
            match result {
                Some(Ok(Ok(character))) => {
                    match movement::Player::new(
                        &self.map,
                        Some(self.initial_spawn),
                        character.step_durations(),
                    ) {
                        Ok(player) => {
                            self.player = player;
                            self.previous_pose = self.player.pose();
                            if let Some(audio) = &mut self.audio
                                && let Err(error) = audio.reconfigure(&mut self.assets, &character)
                            {
                                eprintln!("Character audio unavailable: {error}");
                            }
                            self.character = character;
                            if let Some(renderer) = &mut self.renderer {
                                renderer.reset_character();
                            }
                            self.world_ready = true;
                        }
                        Err(error) => {
                            self.front.page = frontend::Page::Details;
                            self.front.error = Some(error);
                            self.front.revision += 1;
                        }
                    }
                }
                Some(Ok(Err(error))) => {
                    self.front.page = frontend::Page::Details;
                    self.front.error = Some(error);
                    self.front.revision += 1;
                }
                _ => {
                    self.front.page = frontend::Page::Details;
                    self.front.error =
                        Some("Character preview could not be loaded. Please retry.".into());
                    self.front.revision += 1;
                }
            }
        }
        let now = self.front_started.elapsed();
        self.front.update(now, self.world_ready);
        if self.front.page != frontend::Page::World {
            let hover = frontend_view::hit(&self.front, self.cursor, self.viewport());
            if hover != self.front.hover {
                self.front.hover = hover;
                self.front.revision += 1;
            }
        }
        if self.front.page == frontend::Page::World {
            self.last = Instant::now();
            self.clock.reset();
            self.previous_pose = self.player.pose();
            return;
        }
        let movie_frame = self
            .front
            .intro
            .as_ref()
            .map(|i| i.frame(now))
            .filter(|frame| *frame <= 24);
        let (image, revision) = if let Some(frame) = movie_frame {
            self.front_view
                .intro_movie_image(frame)
                .expect("predecoded intro movie frame")
        } else {
            self.front_view.render(&self.front, now)
        };
        if let Some(renderer) = &mut self.renderer {
            let result = if movie_frame.is_some() {
                renderer.draw_front_movie(image, revision)
            } else {
                renderer.draw_front(image, revision)
            };
            match result {
                Ok(true) => {
                    self.frame_stats_count += 1;
                    if let Some(intro) = &mut self.front.intro {
                        intro.presented(now);
                    }
                    if self.front_view.loading_complete()
                        && let Some(gate) = &mut self.world_handoff
                        && gate.gpu_ready()
                    {
                        gate.bar_presented = true;
                    }
                }
                Ok(false) => {}
                Err(error) => {
                    self.error = Some(error.to_string());
                    event_loop.exit();
                    return;
                }
            }
        }
        let elapsed = self.frame_stats_since.elapsed();
        if elapsed >= Duration::from_millis(500) {
            let phase = match self.front.page {
                frontend::Page::Login => "Login",
                frontend::Page::Loading(..) => "Loading",
                frontend::Page::Class | frontend::Page::Details => "Create character",
                frontend::Page::Confirm => "Confirm character",
                _ => "",
            };
            if let Some(window) = &self.window {
                let frames = f64::from(self.frame_stats_count);
                window.set_title(&format!(
                    "Conquer 5065 | {} | {} | FPS: {:.1} | Frame: {:.2} ms",
                    if self.front.online {
                        "Online"
                    } else {
                        "Offline preview"
                    },
                    phase,
                    frames / elapsed.as_secs_f64(),
                    elapsed.as_secs_f64() * 1000.0 / frames.max(1.0)
                ));
            }
            self.frame_stats_since = Instant::now();
            self.frame_stats_count = 0;
        }
    }
    fn move_cursor(&mut self) {
        self.pending_attack = None;
        self.pending_pickup = None;
        if self.world_ui.contains(self.cursor, self.viewport()) {
            return;
        }
        if self.front.online {
            if let Some(renderer) = &self.renderer {
                let camera = renderer.camera(&self.map, self.player.position);
                let cursor = renderer.unzoom_cursor(self.cursor);
                let target = self
                    .map
                    .unproject([cursor[0] + camera[0], cursor[1] + camera[1]])
                    .map(|v| v.round() as i32);
                if self.modifiers.shift_key() {
                    self.held = false;
                    self.online_goal = None;
                    if let Some(session) = &self.session
                        && let Some(m) = session.movement()
                    {
                        let facing = u16::from(motion_math::direction_towards(
                            m.destination().map(f32::from),
                            target.map(|v| v as f32),
                        ));
                        if let Err(error) = session.plan(sandbox_net::movement::Plan::Face {
                            epoch: m.epoch,
                            facing,
                        }) {
                            self.front.notice = Some(error.to_string());
                            self.front.edited();
                        }
                    }
                } else {
                    self.move_online_to(target, self.modifiers.control_key());
                }
            }
            return;
        }
        if let Some(renderer) = &self.renderer {
            let camera = renderer.camera(&self.map, self.player.position);
            let cursor = renderer.unzoom_cursor(self.cursor);
            let target = self
                .map
                .unproject([cursor[0] + camera[0], cursor[1] + camera[1]])
                .map(|v| v.round() as i32);
            if self.modifiers.control_key() {
                self.player.stop();
                if let Some(session) = &self.session {
                    session.stop();
                }
                self.online_goal = None;
                self.pending_pickup = None;
                if self.player.moving() {
                    self.queued_jump = Some(target);
                    return;
                }
                self.player
                    .jump(&self.map, target, self.character.duration(Action::Jump));
            } else if self.modifiers.shift_key() {
                self.player.face(target);
            } else {
                self.player.go(&self.map, target);
            }
        }
    }
    fn move_online_to(&mut self, target: [i32; 2], jump: bool) {
        self.pending_pickup = None;
        if !jump {
            self.queued_jump = None;
        }
        if !self.world_ready {
            return;
        }
        if jump && self.attack_animating() {
            self.queued_jump = Some(target);
            return;
        }
        let goal = (target, self.player.running, jump);
        if self.online_goal == Some(goal) {
            return;
        }
        let Some(session) = &self.session else {
            return;
        };
        for _ in 0..2 {
            let Some(snapshot) = session.movement() else {
                return;
            };
            if snapshot.epoch != self.movement_epoch {
                return;
            }
            let from = snapshot.destination();
            let plan = if jump {
                let Some(to) = movement::network_jump(&self.map, from, target) else {
                    return;
                };
                let motion = motion_math::jump_motion(
                    from.map(f32::from),
                    to.map(f32::from),
                    self.character.duration(Action::Jump),
                );
                sandbox_net::movement::Plan::Jump {
                    epoch: snapshot.epoch,
                    from,
                    to,
                    duration: motion.duration,
                    facing: u16::from(motion_math::direction_towards(
                        from.map(f32::from),
                        to.map(f32::from),
                    )),
                }
            } else {
                let Some(cells) = movement::network_route(&self.map, from, target) else {
                    return;
                };
                sandbox_net::movement::Plan::Route {
                    epoch: snapshot.epoch,
                    from,
                    cells,
                    running: self.player.running,
                    durations: self.character.step_durations(),
                }
            };
            match session.plan(plan) {
                Ok(true) => {
                    self.online_goal = Some(goal);
                    return;
                }
                Ok(false) => {}
                Err(error) => {
                    self.front.error = Some(format!("Movement failed: {error}"));
                    self.front.revision += 1;
                    return;
                }
            }
        }
    }
}
fn run() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let mut root = None;
    let mut map_id = 1002;
    let mut body =
        sandbox_data::ini::SectionCatalog::parse(include_bytes!("../../../character.ini"))
            .section("Character")
            .and_then(|section| section.first("Body"))
            .unwrap_or("3")
            .parse::<u32>()?;
    let mut spawn = None;
    let mut check = false;
    let mut check_creation = false;
    let mut check_login_intro = None;
    let mut experimental_unicode = false;
    let mut check_unicode = None;
    let mut check_online_world = None;
    let mut check_actor_assets = None;
    let mut check_world_ui = None;
    let mut check_online_warmup = None;
    let mut export_npc_dialog = None;
    let mut scene = false;
    let mut offline = false;
    let mut requested_online = false;
    let mut server_catalog = None;
    let mut ui_root = None;
    let mut preview_screens = None;
    let mut benchmark_ui = false;
    while let Some(arg) = args.next() {
        match arg.to_str().ok_or("Invalid argument encoding")? {
            "--assets" => {
                root = Some(PathBuf::from(
                    args.next().ok_or("--assets requires a directory")?,
                ))
            }
            "--map" => {
                map_id = args
                    .next()
                    .ok_or("--map requires an ID")?
                    .to_str()
                    .ok_or("Invalid map")?
                    .parse()?
            }
            "--body" => {
                body = args
                    .next()
                    .ok_or("--body requires 1..4")?
                    .to_str()
                    .ok_or("Invalid body")?
                    .parse()?
            }
            "--spawn" => {
                let x = args
                    .next()
                    .ok_or("--spawn requires X Y")?
                    .to_str()
                    .ok_or("Invalid X")?
                    .parse()?;
                let y = args
                    .next()
                    .ok_or("--spawn requires X Y")?
                    .to_str()
                    .ok_or("Invalid Y")?
                    .parse()?;
                spawn = Some([x, y]);
            }
            "--check-assets" => check = true,
            "--check-creation" => check_creation = true,
            "--check-login-intro" => {
                check_login_intro = Some(PathBuf::from(
                    args.next()
                        .ok_or("--check-login-intro requires a new directory")?,
                ))
            }
            "--check-actor-assets" => {
                let probe = PathBuf::from(args.next().ok_or("Missing actor probe")?);
                let output = PathBuf::from(args.next().ok_or("Missing actor output directory")?);
                check_actor_assets = Some((probe, output));
            }
            "--experimental-unicode" => experimental_unicode = true,
            "--check-unicode" => {
                check_unicode = Some(PathBuf::from(
                    args.next()
                        .ok_or("--check-unicode requires a new directory")?,
                ))
            }
            "--export-npc-dialog" => {
                export_npc_dialog = Some(PathBuf::from(
                    args.next().ok_or("Missing NPC dialog PNG destination")?,
                ));
            }
            "--check-online-world" => {
                check_online_world = Some(PathBuf::from(
                    args.next()
                        .ok_or("--check-online-world requires a private probe report")?,
                ));
            }
            "--check-world-ui" => {
                let input = PathBuf::from(
                    args.next()
                        .ok_or("--check-world-ui requires a private snapshot")?,
                );
                let output = PathBuf::from(
                    args.next()
                        .ok_or("--check-world-ui requires a new output directory")?,
                );
                check_world_ui = Some((input, output));
            }
            "--check-online-warmup" => {
                check_online_warmup = Some(PathBuf::from(
                    args.next()
                        .ok_or("--check-online-warmup requires a new private report")?,
                ));
            }
            "--scene" => scene = true,
            "--offline" => offline = true,
            "--online" => requested_online = true,
            "--server-catalog" => {
                server_catalog = Some(PathBuf::from(
                    args.next().ok_or("--server-catalog requires a file")?,
                ))
            }
            "--benchmark-ui" => benchmark_ui = true,
            "--ui-assets" => {
                ui_root = Some(PathBuf::from(
                    args.next().ok_or("--ui-assets requires a directory")?,
                ))
            }
            "--preview-screens" => {
                preview_screens = Some(PathBuf::from(
                    args.next()
                        .ok_or("--preview-screens requires a new directory")?,
                ))
            }
            "--help" | "-h" => {
                println!(
                    "Experimental text: --experimental-unicode enables Arabic shaping, bidi, fallback fonts and emoji; --check-unicode <new-directory> exports local text/NPC fixtures. Legacy server encoding remains GBK."
                );
                println!(
                    "You must supply your own Conquer Online 5065 installation.\nconquer-sandbox --assets <installation> [--online | --offline] [--server-catalog <file>] [--map 1002] [--spawn X Y] [--body 1..4] [--scene] [--ui-assets <directory>] [--preview-screens <new-directory>] [--check-assets] [--check-online-world <private-probe.json>] [--check-actor-assets <private-probe.json> <new-directory>] [--check-online-warmup <new-private-report.json>] [--check-world-ui <private-probe.json> <new-directory>]\nOnline is the default: real login, server characters/maps, movement, NPC dialogs, portals, shops, warehouse and inventory. Native moving actors and initial attacks/learned-skill casting are implemented; full multiplayer combat, spells and death/revive remain unfinished. --offline enables the independent local login/creation/world preview; --offline --scene opens Twin City directly. --check-online-world and --check-actor-assets replay private captured assets without sockets or audio. --check-online-warmup runs an explicit loopback admin/Test[PM] window/GPU startup check, without movement or grants. No bundled assets."
                );
                return Ok(());
            }
            _ => return Err("Unknown argument; use --help".into()),
        }
    }
    if offline && requested_online {
        return Err("Choose --online or --offline, not both".into());
    }
    if offline && check_online_warmup.is_some() {
        return Err("The explicit warm-up check requires online mode".into());
    }
    if scene && !offline {
        return Err(
            "--scene requires --offline; online mode never fabricates a world session".into(),
        );
    }
    if !offline && (preview_screens.is_some() || benchmark_ui) {
        return Err("Frontend preview exports/benchmarks require --offline".into());
    }
    let root = root
        .ok_or("You must supply your own 5065 installation: --assets <directory>")?
        .canonicalize()?;
    let ui_root = ui_root.unwrap_or_else(|| root.parent().unwrap_or(&root).join("ui/5065"));
    if experimental_unicode {
        unicode_text::enable(&root)?;
    }
    let mut assets = Assets::open(&root)?;
    if let Some((probe, output)) = check_actor_assets {
        return actors::check_assets(&mut assets, &probe, &output);
    }
    if let Some(directory) = check_login_intro {
        return frontend_view::export_intro(&ui_root, &mut assets, &directory);
    }
    if let Some(directory) = check_unicode {
        unicode_text::export(&directory)?;
        npc_dialog::View::export_unicode(&mut assets, &directory)?;
        frontend_view::export_unicode(&ui_root, &mut assets, &directory)?;
        return Ok(());
    }
    if let Some(path) = export_npc_dialog {
        if path.exists() {
            return Err("Use a new NPC dialog preview file".into());
        }
        let mut view = npc_dialog::View::load(&mut assets)?;
        view.replace(&mut assets,sandbox_net::dialog::Snapshot {revision:1,visible:true,text:"A native NPC dialog preview. Choices are supplied by the server, and outcomes remain server-owned.".into(),portrait:Some((1,10|(10<<16))),options:vec![(1,"Continue".into()),(255,"Goodbye".into())],..Default::default()});
        view.overlay([1024.0, 768.0])
            .ok_or("Missing NPC dialog preview")?
            .0
            .save(path)?;
        return Ok(());
    }
    if let Some(input) = check_online_world {
        return online_world::check_snapshot(&root, &input);
    }
    if let Some((input, output)) = check_world_ui {
        let (world, _) = online_world::read_snapshot(&input)?;
        let character = character::Character::load_online(&mut assets, &world)?;
        let mut state = sandbox_net::state::State::default();
        state.initialize(world.character)?;
        for item in world.items {
            state.item(item)?;
        }
        let captured: serde_json::Value = serde_json::from_slice(&std::fs::read(&input)?)?;
        if let Some(skills) = captured["skills"].as_array() {
            if skills.len() > 256 {
                return Err("Too many captured skills".into());
            }
            for skill in skills {
                // Visual reconstruction from observed fields; not a wire replay.
                state.skill(sandbox_net::combat::Skill {
                    identity: u16::try_from(
                        skill["identity"]
                            .as_u64()
                            .ok_or("Missing captured skill ID")?,
                    )?,
                    level: u16::try_from(
                        skill["level"]
                            .as_u64()
                            .ok_or("Missing captured skill level")?,
                    )?,
                    experience: u32::try_from(
                        skill["experience"]
                            .as_u64()
                            .ok_or("Missing captured skill EXP")?,
                    )?,
                    raw: [0; 12],
                })?;
            }
        }
        let status = state.snapshot().ok_or("Missing UI snapshot")?;
        let mut view = world_ui::View::load(&mut assets, root.join("nonpersistent-ui-check.json"))?;
        view.catalog
            .prepare_colored(&mut assets, status.items.iter().map(|i| (i.kind, i.color)));
        let shop_items = view
            .catalog
            .shops
            .get(&3)
            .map(|s| s.items.clone())
            .unwrap_or_default();
        view.catalog.prepare(&mut assets, shop_items);
        view.set_viewport([1366.0, 768.0]);
        view.update(status);
        view.panel = Some(world_ui::Panel::Equipment);
        view.prepare_portrait(&mut assets, &character);
        view.panel = None;
        view.export(&output, &character)?;
        view.export_input_checks(&output, &character)?;
        view.export_interaction_checks(&output, &character)?;
        view.export_hotbar_checks(&mut assets, &output, &character)?;
        view.export_skill_checks(&output, &character)?;
        std::fs::write(
            output.join("combat-audio.json"),
            serde_json::to_vec_pretty(&audio::Prepared::load(&mut assets, &character)?.report())?,
        )?;
        view.export_shop_checks(&mut assets, &output, &character)?;
        if unicode_text::enabled() {
            view.export_unicode(&character, &output)?;
        }
        npc_dialog::View::export_checks(&mut assets, &output)?;
        let sample = world_info::line(
            "Lab5065",
            Some([422, 370]),
            Some(47),
            Some(20),
            Some(sandbox_net::telemetry::Calendar {
                year: 1969,
                month: 12,
                day: 31,
                hour: 16,
                minute: 42,
                second: 0,
                weekday: 3,
            }),
        );
        labels::status_banner(&sample)?.save(output.join("world-info-synthetic.png"))?;
        let mut transfer = transfer_view::View::default();
        for size in [[1024, 768], [1366, 768]] {
            transfer
                .render(size)?
                .0
                .save(output.join(format!("map-transfer-{}x{}.png", size[0], size[1])))?;
        }
        let mut map_effects = Vec::new();
        for id in [1002, 1036] {
            let map = map::Map::load(&mut assets, id)?;
            let effects = world_effects::load(&mut assets, &map.data)?;
            let directory = output.join(format!("map-effects-{id}"));
            std::fs::create_dir(&directory)?;
            if let Some(effect) = effects.first() {
                effect.model.export(&mut assets, &directory)?;
            }
            map_effects.push(serde_json::json!({"map":id,"source":"native DMap portal records, Conquer.exe 0x48cc76","effects":effects.iter().map(|e|serde_json::json!({"name":e.model.name,"position":e.position,"textures":e.model.textures().collect::<Vec<_>>()})).collect::<Vec<_>>()}));
        }
        std::fs::write(
            output.join("map-effects.json"),
            serde_json::to_vec_pretty(&map_effects)?,
        )?;
        paperdoll::export_cool(&mut assets, &character, &output)?;
        actors::export_pickup(&mut assets, &character, &output)?;
        cursors::export_pickup(&mut assets, &output)?;
        if let Some(status) = &view.status {
            std::fs::write(
                output.join("item-display-coverage.json"),
                serde_json::to_vec_pretty(&view.catalog.display_report(&status.items))?,
            )?;
        }
        paperdoll::export(&mut assets, &character, &output)?;
        let music = world_audio::WorldAudio::load(&mut assets)?.check(&mut assets)?;
        std::fs::write(
            output.join("regional-music.json"),
            serde_json::to_vec_pretty(&music)?,
        )?;
        let icon_bytes = native_icon::extract(&assets.read("Conquer.exe")?)?;
        if GAME_ICON != icon_bytes {
            return Err("Compiled window icon differs from the original".into());
        }
        let icon = cursors::cur(&icon_bytes)?;
        let taskbar = cursors::cur(&native_icon::for_size(&icon_bytes, 32)?)?;
        image::save_buffer(
            output.join("original-taskbar-icon.png"),
            &taskbar.rgba,
            u32::from(taskbar.width),
            u32::from(taskbar.height),
            image::ColorType::Rgba8,
        )?;
        image::save_buffer(
            output.join("original-icon.png"),
            &icon.rgba,
            u32::from(icon.width),
            u32::from(icon.height),
            image::ColorType::Rgba8,
        )?;
        #[cfg(target_os = "windows")]
        {
            let linked = native_icon::extract(&std::fs::read(std::env::current_exe()?)?)?;
            if linked != icon_bytes {
                return Err("Linked executable icon differs from the original".into());
            }
            println!("Linked executable icon matches the original resource");
        }
        println!("World UI exported without sockets, audio or GPU");
        return Ok(());
    }
    if check_creation {
        for profession in [100, 10, 40, 20] {
            for body in 1..=4 {
                let character = character::Character::load_preview(&mut assets, body, profession)?;
                validation::weapon_hands(&character)?;
                for path in character.textures() {
                    assets.image(path)?;
                }
                paperdoll::check(&character)?;
                for part in &character.parts {
                    assets.image(&part.texture)?;
                    for action in Action::ALL {
                        for time in [0.0, 0.17, 0.53, 1.1] {
                            let vertices = character.vertices(part, time, action, 0.7, Some(0.5));
                            if vertices
                                .iter()
                                .any(|(p, uv)| p.iter().chain(uv).any(|v| !v.is_finite()))
                                || !part.opacity(time).is_finite()
                            {
                                return Err("Non-finite character/effect animation".into());
                            }
                        }
                    }
                }
                for effect in &character.particles {
                    assets.image(&effect.texture)?;
                    for action in Action::ALL {
                        for time in [0.0, 0.17, 0.53, 1.1] {
                            if character
                                .particle_vertices(effect, time, action, 0.7, Some(0.5))
                                .iter()
                                .any(|(p, uv, alpha)| {
                                    p.iter()
                                        .chain(uv)
                                        .chain(std::iter::once(alpha))
                                        .any(|v| !v.is_finite())
                                })
                            {
                                return Err("Non-finite weapon particle animation".into());
                            }
                        }
                    }
                }
                if !character.parts.iter().any(|p| p.effect.is_some())
                    && character.particles.is_empty()
                {
                    return Err("Selected class has no Super weapon effect".into());
                }
                audio::MovementAudio::load(&mut assets, &character)?.check()?;
                println!(
                    "Creation OK: {} body {} weapon action {} parts {}",
                    character.profession_name(),
                    body,
                    character.weapon_action,
                    character.parts.len()
                );
            }
        }
        return Ok(());
    }
    let map = map::Map::load(&mut assets, map_id)?;
    let character = character::Character::load(&mut assets, body)?;
    let spawn = spawn.or(if map_id == 1002 {
        Some([430, 380])
    } else {
        None
    });
    let player = movement::Player::new(&map, spawn, character.step_durations())?;
    let frontend_audio = frontend_audio::FrontendAudio::load(&mut assets)?;
    let world_audio = world_audio::WorldAudio::load(&mut assets)?;
    let mut audio = match audio::MovementAudio::load(&mut assets, &character) {
        Ok(audio) => Some(audio),
        Err(error) if check => return Err(error),
        Err(error) => {
            eprintln!("Audio unavailable: {error}");
            None
        }
    };
    if check {
        if let Some(audio) = &audio {
            audio.check()?;
        }
        for part in &character.parts {
            assets.image(&part.texture)?;
        }
        validation::movement(&map, &character, player.cell())?;
        if let Some(minimap) = minimap::Minimap::load(&mut assets, map.id)? {
            let center = map.project(player.position);
            let quads = minimap.quads(
                &map,
                player.position,
                [center[0] - 683.0, center[1] - 384.0],
                [1366.0, 768.0],
            );
            if quads.len() != 4 {
                return Err("Minimap crop/hero/control check failed".into());
            }
            println!("Minimap OK: original assets, projected hero, crop and controls");
        }
        println!(
            "Assets OK: map {map_id}, {}x{}, {} sprites; character dek at {:?}",
            map.data.width,
            map.data.height,
            map.sprites.len(),
            player.cell()
        );
        return Ok(());
    }
    let catalog_bytes = if let Some(path) = server_catalog {
        std::fs::read(path)?
    } else if offline {
        assets.read("Server.dat")?
    } else {
        let path = root
            .parent()
            .and_then(|p| p.parent())
            .ok_or("Cannot locate the repository online catalog; use --server-catalog")?
            .join("server/Server.dat");
        std::fs::read(path)?
    };
    let mut catalog = sandbox_data::servers::ServerCatalog::parse(&catalog_bytes)?;
    let mut front_view = frontend_view::View::new(&ui_root, &mut assets)?;
    if !scene && check_online_warmup.is_none() && preview_screens.is_none() && !benchmark_ui {
        front_view.prepare_intro()?;
    }
    for group in &mut catalog.groups {
        if let Some(name) = front_view.labels.get(&group.movie) {
            group.name = name.clone();
        }
    }
    let mut front = frontend::Frontend::new(catalog, scene);
    front.online = !offline;
    if !scene && check_online_warmup.is_none() && preview_screens.is_none() && !benchmark_ui {
        front.begin_intro();
    }
    let profile_path = ui_root.join(if offline {
        "account-history.json"
    } else {
        "online-account-history.json"
    });
    if preview_screens.is_none() && !benchmark_ui {
        match account_history::read(&profile_path) {
            Ok(names) => front.history = names,
            Err(_) => front.error = Some("Saved account history could not be read.".into()),
        }
    }
    if benchmark_ui {
        frontend_view::benchmark(&mut front_view, &mut front)?;
        return Ok(());
    }
    if let Some(output) = preview_screens {
        let normal = cursors::ani(&assets.read("data/Cursor/Normal.ani")?)?;
        let button = cursors::cur(&assets.read("data/Cursor/Button.cur")?)?;
        println!(
            "Validated {} native cursor frames and button cursor {}x{}",
            normal.frames.len(),
            button.width,
            button.height
        );
        if output.exists() {
            return Err("Choose a new preview screenshot directory".into());
        }
        std::fs::create_dir_all(&output)?;
        let first = &normal.frames[0];
        image::save_buffer(
            output.join("cursor-normal.png"),
            &first.rgba,
            u32::from(first.width),
            u32::from(first.height),
            image::ColorType::Rgba8,
        )?;
        image::save_buffer(
            output.join("cursor-button.png"),
            &button.rgba,
            u32::from(button.width),
            u32::from(button.height),
            image::ColorType::Rgba8,
        )?;
        front_view
            .render(&front, Duration::ZERO)
            .0
            .save(output.join("login.png"))?;
        front_view
            .render(&front, Duration::from_millis(500))
            .0
            .save(output.join("login-group-transition.png"))?;
        front.hover = Some(frontend::Action::Group(1));
        front.edited();
        front_view
            .render(&front, Duration::from_millis(750))
            .0
            .save(output.join("group-hover.png"))?;
        for (index, name) in [
            (9, "group-hover-second-column.png"),
            (7, "group-hover-bottom.png"),
        ] {
            if front.catalog.groups.len() > index {
                front.hover = Some(frontend::Action::Group(index));
                front.edited();
                front_view
                    .render(&front, Duration::from_millis(750))
                    .0
                    .save(output.join(name))?;
            }
        }
        front.hover = None;
        front.apply(frontend::Action::Server(1), Duration::from_millis(1000));
        front_view.render(&front, Duration::from_millis(1000));
        front_view
            .render(&front, Duration::from_millis(1500))
            .0
            .save(output.join("server-selection.png"))?;
        front.hover = Some(frontend::Action::Server(2));
        front.edited();
        front_view.render(&front, Duration::from_millis(1500));
        front_view
            .render(&front, Duration::from_millis(1650))
            .0
            .save(output.join("server-hover.png"))?;
        front.hover = None;
        front.account.insert("preview");
        front.password.insert("preview");
        front.enter(Duration::ZERO);
        front_view
            .render(&front, Duration::from_millis(1750))
            .0
            .save(output.join("loading-login.png"))?;
        // Exercise the rendered lettering with stationary online progress,
        // including the UI cache and original bitmap crops, without sockets.
        front.online = true;
        front.online_progress = Some((0.75, "Internal fixture only".into()));
        front.edited();
        let mut previous: Option<image::RgbaImage> = None;
        for (index, ms) in [0, 334, 667, 1000].into_iter().enumerate() {
            let image = front_view.render(&front, Duration::from_millis(ms)).0;
            if previous
                .as_ref()
                .is_some_and(|p| p.as_raw() == image.as_raw())
            {
                return Err("Loading lettering froze at stationary progress".into());
            }
            image.save(output.join(format!("loading-wait-{index}.png")))?;
            previous = Some(image.clone());
        }
        front.online = false;
        front.online_progress = None;
        front.edited();
        front.update(frontend::LOADING_TIME, true);
        front_view
            .render(&front, frontend::LOADING_TIME)
            .0
            .save(output.join("class.png"))?;
        front.apply(frontend::Action::Next, frontend::LOADING_TIME);
        front.name.insert("PreviewHero");
        front_view
            .render(&front, frontend::LOADING_TIME)
            .0
            .save(output.join("details.png"))?;
        front.apply(frontend::Action::Create, frontend::LOADING_TIME);
        front_view
            .render(&front, frontend::LOADING_TIME)
            .0
            .save(output.join("confirm.png"))?;
        front.enter(frontend::LOADING_TIME);
        front_view
            .render(&front, Duration::from_millis(5250))
            .0
            .save(output.join("loading-world.png"))?;
        front.return_login();
        front.history = vec!["PreviewOne".into(), "PreviewTwo".into()];
        front.history_open = true;
        front.edited();
        front_view
            .render(&front, Duration::from_secs(8))
            .0
            .save(output.join("account-history.png"))?;
        front.apply(
            frontend::Action::Link(frontend::Link::Help),
            Duration::from_secs(9),
        );
        front_view
            .render(&front, Duration::from_secs(9))
            .0
            .save(output.join("help-notice.png"))?;
        front.notice = None;
        front.page = frontend::Page::Class;
        front.hover = Some(frontend::Action::Card(4));
        front.edited();
        front_view.render(&front, Duration::from_secs(10));
        front_view
            .render(&front, Duration::from_millis(10400))
            .0
            .save(output.join("class-hover.png"))?;
        front.apply(frontend::Action::Card(4), Duration::from_secs(11));
        front.hover = None;
        front_view.render(&front, Duration::from_secs(11));
        front_view
            .render(&front, Duration::from_millis(11300))
            .0
            .save(output.join("class-selection-effect.png"))?;
        front_view.set_viewport([1366.0, 768.0]);
        front.edited();
        front_view
            .render(&front, Duration::from_secs(12))
            .0
            .save(output.join("class-wide.png"))?;
        front.page = frontend::Page::Details;
        front.edited();
        front_view
            .render(&front, Duration::from_secs(13))
            .0
            .save(output.join("details-wide.png"))?;
        front.return_login();
        front.hover = Some(frontend::Action::Remember);
        front.pointer = [800.0, 660.0];
        front_view.render(&front, Duration::from_secs(14));
        front_view
            .render(&front, Duration::from_millis(14400))
            .0
            .save(output.join("login-wide-tooltip.png"))?;
        front_view.set_viewport([1024.0, 768.0]);
        front.hover = None;
        front.password = frontend::Input::default();
        front.apply(frontend::Action::Login, Duration::from_secs(15));
        front_view
            .render(&front, Duration::from_secs(15))
            .0
            .save(output.join("login-error-dialog.png"))?;
        front.apply(frontend::Action::Dismiss, Duration::from_secs(15));
        front.apply(frontend::Action::Remember, Duration::from_secs(16));
        front_view
            .render(&front, Duration::from_secs(16))
            .0
            .save(output.join("remember-confirmation.png"))?;
        front.apply(frontend::Action::DialogCancel, Duration::from_secs(16));
        front.apply(frontend::Action::ClearAccount, Duration::from_secs(17));
        front_view
            .render(&front, Duration::from_secs(17))
            .0
            .save(output.join("clear-confirmation.png"))?;
        front.apply(frontend::Action::DialogCancel, Duration::from_secs(17));
        front.apply(frontend::Action::Exit, Duration::from_secs(18));
        front_view
            .render(&front, Duration::from_secs(18))
            .0
            .save(output.join("exit-confirmation.png"))?;
        front.apply(frontend::Action::DialogCancel, Duration::from_secs(18));
        front.page = frontend::Page::World;
        front.escape(Duration::from_secs(18));
        let mut dialog = world_dialog::View::load(&mut assets)?;
        dialog
            .render(&front)
            .expect("world exit panel")
            .0
            .save(output.join("world-exit-dialog.png"))?;
        front.apply(frontend::Action::OfflineTraining, Duration::from_secs(18));
        dialog
            .render(&front)
            .expect("offline training notice")
            .0
            .save(output.join("world-offline-notice.png"))?;
        front.escape(Duration::from_secs(18));
        front.page = frontend::Page::Details;
        front.focus = frontend::Field::Name;
        front.name = frontend::Input::default();
        front.apply(frontend::Action::Create, Duration::from_secs(19));
        front_view
            .render(&front, Duration::from_secs(19))
            .0
            .save(output.join("creation-error-dialog.png"))?;
        front_view.set_viewport([600.0, 900.0]);
        front.revision += 1;
        front_view
            .render(&front, Duration::from_secs(20))
            .0
            .save(output.join("creation-error-tall.png"))?;
        println!("Saved preview and interaction screens; no network or database changes.");
        return Ok(());
    }
    if let Some(audio) = &mut audio {
        audio.open_device();
    }
    let previous_pose = player.pose();
    let initial_spawn = player.cell();
    let mut app = App {
        appearance_revision: None,
        appearance_job: None,
        world_ui: world_ui::View::load(&mut assets, ui_root.join("settings.json"))?,
        warmup_check: None,
        world_dialog: world_dialog::View::load(&mut assets)?,
        npc_dialog: npc_dialog::View::load(&mut assets)?,
        npc_pressed: None,
        interaction_since: Instant::now(),
        front,
        front_view,
        front_started: Instant::now(),
        session: None,
        ui_pressed: None,
        profile_path,
        cursors: None,
        asset_root: root,
        character_job: None,
        world_job: None,
        world_progress: None,
        world_textures: None,
        world_ready: false,
        world_transfer: false,
        transfer_view: Default::default(),
        transfer_presented: false,
        world_started: None,
        world_handoff: None,
        npcs: npc::Scene::default(),
        initial_spawn,
        assets,
        map,
        character,
        player,
        audio,
        frontend_audio,
        world_audio,
        window: None,
        renderer: None,
        cursor: [0.0; 2],
        last: Instant::now(),
        clock: Default::default(),
        previous_pose,
        focused: true,
        npc_hover: false,
        fps_limit: None,
        next_redraw: Instant::now(),
        frame_stats_since: Instant::now(),
        frame_stats_count: 0,
        world_fps: None,
        error: None,
        modifiers: Default::default(),
        held: false,
        queued_jump: None,
        online_goal: None,
        pending_pickup: None,
        pending_attack: None,
        movement_epoch: 0,
    };
    if let Some(output) = check_online_warmup {
        app.warmup_check = Some(warmup_check::Check::new(output, &app.asset_root)?);
        app.front.page =
            frontend::Page::Loading(frontend::Destination::World, app.front_started.elapsed());
        app.front.online_phase = Some(sandbox_net::session::Phase::ConnectingAccount);
        app.front.edited();
        app.session = Some(sandbox_net::session::Session::start(
            app.asset_root.join("Conquer.exe"),
            sandbox_net::session::Login::new(
                "127.0.0.1:9958".parse()?,
                Some("127.0.0.1:5816".parse()?),
                "Lab5065",
                "admin",
                "admin",
            )?,
        )?);
    }
    EventLoop::new()?.run_app(&mut app)?;
    if let Some(error) = app.error {
        return Err(error.into());
    }
    Ok(())
}
fn main() {
    if let Err(error) = run() {
        eprintln!("Sandbox: {error}");
        std::process::exit(1);
    }
}
