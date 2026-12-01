// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
mod account_history;
mod action;
mod assets;
mod audio;
mod character;
mod cursors;
mod frontend;
mod frontend_audio;
mod frontend_layout;
mod frontend_view;
mod labels;
mod map;
mod minimap;
mod motion_math;
mod movement;
mod renderer;
mod scene_zoom;
mod simulation_clock;
mod validation;
mod weapon_effects;
mod world_dialog;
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
struct App {
    front: frontend::Frontend,
    front_view: frontend_view::View,
    world_dialog: world_dialog::View,
    front_started: Instant,
    ui_pressed: Option<frontend::Action>,
    profile_path: PathBuf,
    cursors: Option<cursors::Cursors>,
    asset_root: PathBuf,
    character_job:
        Option<std::thread::JoinHandle<std::result::Result<character::Character, String>>>,
    world_ready: bool,
    initial_spawn: [i32; 2],
    assets: Assets,
    map: map::Map,
    character: character::Character,
    player: movement::Player,
    audio: Option<audio::MovementAudio>,
    frontend_audio: frontend_audio::FrontendAudio,
    window: Option<Arc<Window>>,
    renderer: Option<renderer::Renderer>,
    cursor: [f32; 2],
    last: Instant,
    clock: simulation_clock::SimulationClock,
    previous_pose: movement::Pose,
    focused: bool,
    fps_limit: Option<u32>,
    next_redraw: Instant,
    frame_stats_since: Instant,
    frame_stats_count: u32,
    error: Option<String>,
    modifiers: winit::keyboard::ModifiersState,
    held: bool,
    queued_jump: Option<[i32; 2]>,
}
impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let result = (|| -> Result<_> {
            let window = Arc::new(
                event_loop.create_window(
                    Window::default_attributes()
                        .with_title("dek — offline Twin City sandbox | FPS: -- | Frame: -- ms")
                        .with_inner_size(winit::dpi::PhysicalSize::new(1366, 768)),
                )?,
            );
            let renderer = pollster::block_on(renderer::Renderer::new(window.clone()))?;
            window.set_ime_allowed(true);
            self.front_view.set_viewport([
                window.inner_size().width as f32,
                window.inner_size().height as f32,
            ]);
            let cursors = cursors::Cursors::load(&mut self.assets, event_loop)?;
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
                self.front_view
                    .set_viewport([size.width as f32, size.height as f32]);
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size.width, size.height)
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = [position.x as f32, position.y as f32];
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
                self.front.hover = None;
                self.front.pressed = None;
                self.front.revision += 1;
            }
            WindowEvent::Ime(Ime::Commit(text)) if self.front.page != frontend::Page::World => {
                self.frontend_audio
                    .typing(self.audio.as_ref().and_then(|a| a.mixer()), self.front.page);
                self.front.insert(&text)
            }
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers = modifiers.state(),
            WindowEvent::Focused(focused) => {
                self.focused = focused;
                self.last = Instant::now();
                self.next_redraw = self.last;
                self.clock.reset();
                self.previous_pose = self.player.pose();
                if !focused {
                    self.ui_pressed = None;
                    self.held = false;
                    self.queued_jump = None;
                    self.player.stop();
                }
            }
            WindowEvent::MouseWheel { delta, .. }
                if self.focused
                    && self.front.page == frontend::Page::World
                    && !self.front.has_modal() =>
            {
                let lines = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(position) => position.y as f32 / 120.0,
                };
                if let Some(renderer) = &mut self.renderer {
                    renderer.scroll_zoom(lines);
                }
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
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
                if self.renderer.as_mut().is_some_and(|renderer| {
                    renderer.minimap_pointer(self.cursor, state == ElementState::Pressed)
                }) {
                    self.held = false;
                    return;
                }
                self.held = state == ElementState::Pressed;
                if self.held {
                    self.move_cursor();
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                if self.front.page != frontend::Page::World
                    || self.front.has_modal()
                    || event.physical_key == PhysicalKey::Code(KeyCode::Escape)
                {
                    self.front_key(&event, event_loop);
                    return;
                }
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::F2) if !event.repeat => {
                        self.front.return_login();
                        self.held = false;
                        self.queued_jump = None;
                        self.player.stop();
                    }
                    PhysicalKey::Code(KeyCode::Space) => {
                        self.held = false;
                        self.queued_jump = None;
                        self.player.stop();
                    }
                    PhysicalKey::Code(KeyCode::Slash) if !event.repeat => {
                        self.player.running = !self.player.running
                    }
                    PhysicalKey::Code(KeyCode::F6) if !event.repeat => {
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
                if !self.focused || now < self.next_redraw {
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
                let steps = self.clock.advance(elapsed);
                for _ in 0..steps {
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
                let pose = movement::Pose::interpolate(
                    self.previous_pose,
                    self.player.pose(),
                    self.clock.alpha(),
                );
                let server = self.front.server_label();
                let overlay = self.world_dialog.render(&self.front);
                if let Some(renderer) = &mut self.renderer {
                    let result = renderer.set_server_name(server).and_then(|()| {
                        renderer.draw(
                            &mut self.assets,
                            &self.map,
                            &self.character,
                            &pose,
                            self.clock.presentation_seconds(),
                            overlay,
                        )
                    });
                    match result {
                        Ok(true) => self.frame_stats_count += 1,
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
                        let frame_time = if frames > 0.0 {
                            format!("{:.2} ms", seconds * 1000.0 / frames)
                        } else {
                            "-- ms".to_owned()
                        };
                        window.set_title(&format!(
                            "Conquer 5065 | [{server}] | {} | {} | Zoom: {:.0}% | FPS: {:.1} | Frame: {frame_time} | Cap: {}",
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
        self.frontend_audio
            .update(self.audio.as_ref().and_then(|a| a.mixer()), &self.front);
        if let (Some(cursors), Some(window)) = (&mut self.cursors, &self.window) {
            let ui = self.front.page != frontend::Page::World || self.front.has_modal();
            let text = ui && matches!(self.front.hover, Some(frontend::Action::Focus(_)));
            let button = ui && self.front.hover.is_some() && !text;
            cursors.update(window, self.front_started.elapsed(), button, text);
        }
        if !self.focused {
            event_loop.set_control_flow(ControlFlow::Wait);
            return;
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
                if let Some(input) = self.front.input() {
                    match event.physical_key {
                        PhysicalKey::Code(KeyCode::Backspace) => input.backspace(),
                        PhysicalKey::Code(KeyCode::Delete) => input.delete(),
                        PhysicalKey::Code(KeyCode::ArrowLeft) => input.left(),
                        PhysicalKey::Code(KeyCode::ArrowRight) => input.right(),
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
        let (image, revision) = self.front_view.render(&self.front, now);
        if let Some(renderer) = &mut self.renderer {
            match renderer.draw_front(image, revision) {
                Ok(true) => self.frame_stats_count += 1,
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
                    "Conquer 5065 — Local preview | {phase} | FPS: {:.1} | Frame: {:.2} ms",
                    frames / elapsed.as_secs_f64(),
                    elapsed.as_secs_f64() * 1000.0 / frames.max(1.0)
                ));
            }
            self.frame_stats_since = Instant::now();
            self.frame_stats_count = 0;
        }
    }
    fn move_cursor(&mut self) {
        if let Some(renderer) = &self.renderer {
            let camera = renderer.camera(&self.map, self.player.position);
            let cursor = renderer.unzoom_cursor(self.cursor);
            let target = self
                .map
                .unproject([cursor[0] + camera[0], cursor[1] + camera[1]])
                .map(|v| v.round() as i32);
            if self.modifiers.control_key() {
                self.player.stop();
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
    let mut scene = false;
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
            "--scene" => scene = true,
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
                    "You must supply your own Conquer Online 5065 installation.\nconquer-sandbox --assets <installation> [--map 1002] [--spawn X Y] [--body 1..4] [--scene] [--ui-assets <directory>] [--preview-screens <new-directory>] [--check-assets]\nStarts at local preview login. No server connection. --scene opens Twin City directly. F2 returns to login. No bundled assets."
                );
                return Ok(());
            }
            _ => return Err("Unknown argument; use --help".into()),
        }
    }
    let root = root
        .ok_or("You must supply your own 5065 installation: --assets <directory>")?
        .canonicalize()?;
    let ui_root = ui_root.unwrap_or_else(|| root.parent().unwrap_or(&root).join("ui/5065"));
    let mut assets = Assets::open(&root)?;
    if check_creation {
        for profession in [100, 10, 40, 20] {
            for body in 1..=4 {
                let character = character::Character::load_preview(&mut assets, body, profession)?;
                validation::weapon_hands(&character)?;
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
    let mut catalog = sandbox_data::servers::ServerCatalog::parse(&assets.read("Server.dat")?)?;
    let mut front_view = frontend_view::View::new(&ui_root, &mut assets)?;
    for group in &mut catalog.groups {
        if let Some(name) = front_view.labels.get(&group.movie) {
            group.name = name.clone();
        }
    }
    let mut front = frontend::Frontend::new(catalog, scene);
    let profile_path = ui_root.join("account-history.json");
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
        world_dialog: world_dialog::View::load(&mut assets)?,
        front,
        front_view,
        front_started: Instant::now(),
        ui_pressed: None,
        profile_path,
        cursors: None,
        asset_root: root,
        character_job: None,
        world_ready: false,
        initial_spawn,
        assets,
        map,
        character,
        player,
        audio,
        frontend_audio,
        window: None,
        renderer: None,
        cursor: [0.0; 2],
        last: Instant::now(),
        clock: Default::default(),
        previous_pose,
        focused: true,
        fps_limit: None,
        next_redraw: Instant::now(),
        frame_stats_since: Instant::now(),
        frame_stats_count: 0,
        error: None,
        modifiers: Default::default(),
        held: false,
        queued_jump: None,
    };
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
