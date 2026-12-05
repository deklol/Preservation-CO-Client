// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
use crate::weapon_effects::Blend;
use crate::{
    assets::{Assets, Result},
    character::Character,
    map::Map,
    movement::Pose,
};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};
use wgpu::util::DeviceExt;
use winit::window::Window;
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 3],
    uv: [f32; 2],
    opacity: f32,
}
struct Draw {
    texture: String,
    vertices: Vec<Vertex>,
    depth_test: bool,
    depth_group: u64,
    scissor: Option<[u32; 4]>,
    blend: Blend,
    sort_depth: f32,
}
#[derive(Clone, Copy)]
pub struct Scene<'a> {
    pub map: &'a Map,
    pub character: &'a Character,
    pub player: &'a Pose,
    pub npcs: &'a crate::npc::Scene,
}

struct Texture {
    bind: wgpu::BindGroup,
    size: [f32; 2],
}
pub struct Renderer {
    map_effects: Vec<crate::world_effects::Instance>,
    ground_items: Vec<(sandbox_net::ground::Item, String)>,
    hud: Option<(u64, [f32; 4])>,
    hud_foreground: bool,
    hud_item_use: Option<(usize, [f32; 4])>,
    hud_xp_bar: Option<([f32; 4], usize)>,
    portrait_rect: Option<[f32; 4]>,
    portrait_fit: Option<crate::paperdoll::Fit>,
    equipment_revision: Option<u64>,
    equipment_slots: Vec<([f32; 4], usize)>,
    equipment_started: Option<f32>,
    pub show_names: bool,
    pub hud_above_dialog: bool,
    stream: Option<crate::texture_stream::Stream>,
    warming: bool,
    warm_target: Option<wgpu::TextureView>,
    zoom: crate::scene_zoom::SceneZoom,
    zoom_anchor: [f32; 2],
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    layout: wgpu::BindGroupLayout,
    sprites: wgpu::RenderPipeline,
    actor: wgpu::RenderPipeline,
    additive: wgpu::RenderPipeline,
    color_additive: wgpu::RenderPipeline,
    depth: wgpu::TextureView,
    vertex_buffer: wgpu::Buffer,
    vertex_capacity: u64,
    textures: HashMap<String, Texture>,
    missing: HashSet<String>,
    minimap: Option<crate::minimap::Minimap>,
    minimap_map: Option<u32>,
    front_revision: Option<u64>,
    world_dialog_revision: Option<u64>,
    server_name: String,
    npc_labels: HashMap<u32, String>,
    actor_labels: HashMap<u32, String>,
    combat_labels: HashSet<String>,
}
impl Renderer {
    pub async fn new(window: Arc<Window>) -> Result<Self> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(window.clone())?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await?;
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("No surface format")?;
        config.present_mode = wgpu::PresentMode::AutoVsync;
        surface.configure(&device, &config);
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(include_str!("textured.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = |actor, blend: Blend| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: None,
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vertex_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: 24,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x2,2=>Float32],
                    })],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fragment_main"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: config.format,
                        blend: Some(match blend {
                            Blend::Alpha => wgpu::BlendState::ALPHA_BLENDING,
                            _ => wgpu::BlendState {
                                color: wgpu::BlendComponent {
                                    src_factor: if blend == Blend::ColorAdditive {
                                        wgpu::BlendFactor::Src
                                    } else {
                                        wgpu::BlendFactor::SrcAlpha
                                    },
                                    dst_factor: wgpu::BlendFactor::One,
                                    operation: wgpu::BlendOperation::Add,
                                },
                                alpha: wgpu::BlendComponent {
                                    src_factor: wgpu::BlendFactor::Zero,
                                    dst_factor: wgpu::BlendFactor::One,
                                    operation: wgpu::BlendOperation::Add,
                                },
                            },
                        }),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState {
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: Some(actor && blend == Blend::Alpha),
                    depth_compare: Some(if actor {
                        wgpu::CompareFunction::LessEqual
                    } else {
                        wgpu::CompareFunction::Always
                    }),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let sprites = pipeline(false, Blend::Alpha);
        let actor = pipeline(true, Blend::Alpha);
        let additive = pipeline(true, Blend::Additive);
        let color_additive = pipeline(true, Blend::ColorAdditive);
        let depth = depth(&device, &config);
        let vertex_capacity = 4096;
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("dynamic sprite vertex buffer"),
            size: vertex_capacity,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Ok(Self {
            map_effects: Vec::new(),
            hud: None,
            hud_foreground: false,
            hud_item_use: None,
            hud_xp_bar: None,
            portrait_rect: None,
            portrait_fit: None,
            equipment_revision: None,
            equipment_slots: Vec::new(),
            equipment_started: None,
            show_names: true,
            hud_above_dialog: false,
            stream: None,
            warming: false,
            warm_target: None,
            surface,
            device,
            queue,
            config,
            layout,
            sprites,
            actor,
            additive,
            color_additive,
            depth,
            vertex_buffer,
            vertex_capacity,
            textures: HashMap::new(),
            missing: HashSet::new(),
            minimap: None,
            minimap_map: None,
            front_revision: None,
            world_dialog_revision: None,
            server_name: "Local preview".into(),
            npc_labels: HashMap::new(),
            actor_labels: HashMap::new(),
            combat_labels: HashSet::new(),
            ground_items: Vec::new(),
            zoom: crate::scene_zoom::SceneZoom::default(),
            zoom_anchor: [size.width as f32 * 0.5, size.height as f32 * 0.5],
        })
    }
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.warm_target = None;
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        self.depth = depth(&self.device, &self.config);
    }
    pub fn set_server_name(&mut self, name: &str) -> Result<()> {
        self.set_world_info(&crate::world_info::line(name, None, None, None, None))
    }
    pub fn set_world_info(&mut self, line: &str) -> Result<()> {
        if self.server_name != line || !self.textures.contains_key("@build") {
            self.upload("@build", crate::labels::status_banner(line)?);
            self.server_name = line.to_owned();
        }
        Ok(())
    }
    fn texture(&mut self, assets: &mut Assets, path: &str) {
        if self.textures.contains_key(path) || self.missing.contains(path) {
            return;
        }
        if let Some(stream) = &mut self.stream {
            stream.request(path);
            return;
        }
        let image = match assets.image(path) {
            Ok(image) => image,
            Err(error) => {
                eprintln!("Skipped texture {path}: {error}");
                self.missing.insert(path.to_owned());
                return;
            }
        };
        self.upload(path, image);
    }
    pub fn prepare_texture(&mut self, path: &str, image: Option<image::RgbaImage>) {
        if self.textures.contains_key(path) {
            return;
        }
        if let Some(image) = image {
            self.upload(path, image);
        } else {
            self.missing.insert(path.to_owned());
        }
    }
    pub fn assets_ready(&self) -> bool {
        self.stream.as_ref().is_none_or(|stream| stream.idle())
    }
    pub fn prepared_paths(&self) -> HashSet<String> {
        self.textures
            .keys()
            .filter(|p| !p.starts_with('@'))
            .cloned()
            .collect()
    }
    pub fn set_map_effects(&mut self, effects: Vec<crate::world_effects::Instance>) {
        self.map_effects = effects;
    }
    pub fn set_hud(
        &mut self,
        layers: crate::world_ui::GpuLayers<'_>,
        rect: [f32; 4],
        portrait: Option<[f32; 4]>,
    ) {
        let crate::world_ui::GpuLayers {
            xp_bar,
            image,
            foreground,
            revision,
            equipment,
            item_use: (use_frames, activation),
        } = layers;
        if xp_bar.is_some() && !self.textures.contains_key("@xp-bar") {
            let palette = image::RgbaImage::from_fn(511, 1, |x, _| {
                image::Rgba(crate::xp_timer::palette(x as usize))
            });
            self.upload("@xp-bar", palette);
        }
        self.hud_xp_bar = xp_bar.map(|(r, index)| {
            (
                [
                    rect[0] + r[0] * rect[2] / image.width() as f32,
                    rect[1] + r[1] * rect[3] / image.height() as f32,
                    r[2] * rect[2] / image.width() as f32,
                    r[3] * rect[3] / image.height() as f32,
                ],
                index,
            )
        });
        if !self.textures.contains_key("@item-use/0") {
            for (frame, image) in use_frames.iter().enumerate() {
                self.upload(&format!("@item-use/{frame}"), image.clone());
            }
        }
        self.hud_item_use = activation.map(|(frame, r)| {
            (
                frame,
                [
                    rect[0] + r[0] * rect[2] / image.width() as f32,
                    rect[1] + r[1] * rect[3] / image.height() as f32,
                    r[2] * rect[2] / image.width() as f32,
                    r[3] * rect[3] / image.height() as f32,
                ],
            )
        });
        if let Some((slots, slot_revision)) = equipment {
            if self.equipment_revision != Some(slot_revision) {
                for (i, slot) in slots.iter().enumerate() {
                    for (frame, image) in slot.frames.iter().enumerate() {
                        self.upload(&format!("@equipment-slot/{i}/{frame}"), image.clone());
                    }
                }
                self.equipment_revision = Some(slot_revision);
                self.equipment_started = None;
            }
            self.equipment_slots = slots
                .iter()
                .map(|slot| {
                    (
                        [
                            rect[0]
                                + (slot.rect[0]
                                    + if slot.rect[0] >= 754.0 {
                                        image.width().saturating_sub(1024) as f32
                                    } else {
                                        0.0
                                    })
                                    * rect[2]
                                    / image.width() as f32,
                            rect[1] + slot.rect[1] * rect[3] / image.height() as f32,
                            slot.rect[2] * rect[2] / image.width() as f32,
                            slot.rect[3] * rect[3] / image.height() as f32,
                        ],
                        slot.frames.len(),
                    )
                })
                .collect();
        } else {
            self.equipment_slots.clear();
            self.equipment_started = None;
        }
        if self.hud.is_none_or(|(previous, _)| previous != revision) {
            self.upload("@hud", image.clone());
            if let Some(image) = foreground {
                self.upload("@hud-foreground", image.clone());
            }
        }
        self.hud_foreground = foreground.is_some();
        self.portrait_rect = portrait;
        self.hud = Some((revision, rect));
    }
    pub fn prepare_minimap(&mut self, map: u32, minimap: Option<crate::minimap::Minimap>) {
        if let Some(minimap) = &minimap {
            for (key, image) in &minimap.images {
                self.upload(key, image.clone());
            }
        }
        self.minimap_map = Some(map);
        self.minimap = minimap;
    }
    pub fn stop_streaming(&mut self) {
        self.stream = None;
    }
    pub fn poll_gpu(&self) -> Result<()> {
        self.device
            .poll(wgpu::PollType::Poll)
            .map_err(|error| format!("GPU warm-up poll failed: {error:?}"))?;
        Ok(())
    }
    pub fn gpu_fence(&self) -> std::sync::Arc<std::sync::atomic::AtomicBool> {
        let fence = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let callback = fence.clone();
        self.queue.on_submitted_work_done(move || {
            callback.store(true, std::sync::atomic::Ordering::Release)
        });
        fence
    }
    pub fn warm_scene(&mut self, assets: &mut Assets, scene: Scene<'_>, time: f32) -> Result<()> {
        if self.warm_target.is_none() {
            let texture = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("world-warmup"),
                size: wgpu::Extent3d {
                    width: self.config.width,
                    height: self.config.height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.config.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            self.warm_target = Some(texture.create_view(&Default::default()));
        }
        self.warming = true;
        let result = self.draw(assets, scene, time, None);
        self.warming = false;
        result.map(|_| ())
    }
    pub fn enable_streaming(&mut self, assets: Assets) -> std::io::Result<()> {
        self.stream = Some(crate::texture_stream::Stream::start(assets)?);
        Ok(())
    }
    fn upload(&mut self, path: &str, image: image::RgbaImage) {
        if image.width() > self.device.limits().max_texture_dimension_2d
            || image.height() > self.device.limits().max_texture_dimension_2d
        {
            self.missing.insert(path.to_owned());
            return;
        }
        let texture = self.device.create_texture_with_data(
            &self.queue,
            &wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width: image.width(),
                    height: image.height(),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            image.as_raw(),
        );
        let view = texture.create_view(&Default::default());
        let filter = if matches!(path, "@label" | "@build") {
            wgpu::FilterMode::Nearest
        } else {
            wgpu::FilterMode::Linear
        };
        let sampler = self.device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: filter,
            min_filter: filter,
            ..Default::default()
        });
        let bind = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        self.textures.insert(
            path.to_owned(),
            Texture {
                bind,
                size: [image.width() as f32, image.height() as f32],
            },
        );
    }
    pub fn camera(&self, map: &Map, position: [f32; 2]) -> [f32; 2] {
        let p = map.project(position);
        crate::map::camera_origin(
            p,
            map.extent,
            [self.config.width as f32, self.config.height as f32],
        )
    }
    pub fn scroll_zoom(&mut self, lines: f32) {
        self.zoom.scroll(lines);
    }
    pub fn zoom_factor(&self) -> f32 {
        self.zoom.factor()
    }
    pub fn unzoom_cursor(&self, position: [f32; 2]) -> [f32; 2] {
        self.zoom.unzoom_about(position, self.zoom_anchor)
    }
    pub fn minimap_contains(&self, position: [f32; 2]) -> bool {
        self.minimap.as_ref().is_some_and(|m| {
            m.contains(
                position,
                [self.config.width as f32, self.config.height as f32],
            )
        })
    }
    pub fn minimap_pointer(&mut self, position: [f32; 2], down: bool) -> bool {
        self.minimap.as_mut().is_some_and(|minimap| {
            minimap.pointer(
                position,
                down,
                [self.config.width as f32, self.config.height as f32],
            )
        })
    }
    pub fn draw(
        &mut self,
        assets: &mut Assets,
        scene: Scene<'_>,
        time: f32,
        overlay: Option<(&image::RgbaImage, u64, [f32; 4])>,
    ) -> Result<bool> {
        let started = std::time::Instant::now();
        for _ in 0..2 {
            let texture = self.stream.as_mut().and_then(|stream| stream.poll());
            let Some((path, image)) = texture else {
                break;
            };
            self.prepare_texture(&path, image);
            if started.elapsed() >= std::time::Duration::from_millis(2) {
                break;
            }
        }
        let Scene {
            map,
            character,
            player,
            ..
        } = scene;
        let stream_done = started.elapsed();
        let camera = self.camera(map, player.position);
        let viewport = [self.config.width as f32, self.config.height as f32];
        let mut draws = Vec::new();
        for sprite in &map.sprites {
            let p = [sprite.origin[0] - camera[0], sprite.origin[1] - camera[1]];
            let margin = if sprite.depth == f32::NEG_INFINITY {
                256.0
            } else {
                4096.0
            };
            if p[0] > viewport[0] || p[1] > viewport[1] || p[0] < -margin || p[1] < -margin {
                continue;
            }
            let path = &sprite.frames
                [(time * 1000.0 / sprite.interval as f32) as usize % sprite.frames.len()];
            self.texture(assets, path);
            let Some(texture) = self.textures.get(path) else {
                continue;
            };
            let size = texture.size;
            if p[0] + size[0] < 0.0 || p[1] + size[1] < 0.0 {
                continue;
            }
            draws.push(Draw {
                texture: path.clone(),
                vertices: quad(p, size, viewport),
                depth_test: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
                sort_depth: sprite.depth,
            });
        }
        for index in 0..self.map_effects.len() {
            let effect = &self.map_effects[index];
            let p = map.project(effect.position);
            let origin = [p[0] - camera[0], p[1] - camera[1]];
            if origin[0] < -1024.
                || origin[1] < -1024.
                || origin[0] > viewport[0] + 1024.
                || origin[1] > viewport[1] + 1024.
            {
                continue;
            }
            let position = effect.position;
            let batches = effect.model.sample(time);
            for batch in batches {
                self.texture(assets, &batch.texture);
                draws.push(Draw {
                    texture: batch.texture,
                    vertices: batch
                        .vertices
                        .into_iter()
                        .map(|(p, uv, opacity)| Vertex {
                            position: clip(
                                [origin[0] + p[0], origin[1] + p[1]],
                                (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                                viewport,
                            ),
                            uv,
                            opacity,
                        })
                        .collect(),
                    depth_test: true,
                    depth_group: (1_u64 << 32) + index as u64,
                    scissor: None,
                    blend: batch.blend,
                    sort_depth: position[0] + position[1],
                });
            }
        }
        let projected = map.project(player.position);
        let ground = [projected[0] - camera[0], projected[1] - camera[1]];
        self.zoom_anchor = ground;
        let terrain_done = started.elapsed();
        let origin = [ground[0], ground[1] - player.height];
        let actor_depth = player.position[0] + player.position[1];
        const SHADOW: &str = "data/pic/Shadow/simpleShadow.dds";
        if !self.textures.contains_key("@shadow") {
            let shadow = assets.image(SHADOW)?;
            let mut min = [shadow.width(), shadow.height()];
            let mut max = [0, 0];
            for (x, y, p) in shadow.enumerate_pixels() {
                if p[3] != 0 {
                    min[0] = min[0].min(x);
                    min[1] = min[1].min(y);
                    max[0] = max[0].max(x);
                    max[1] = max[1].max(y);
                }
            }
            if max[0] >= min[0] && max[1] >= min[1] {
                self.upload(
                    "@shadow",
                    image::imageops::crop_imm(
                        &shadow,
                        min[0],
                        min[1],
                        max[0] - min[0] + 1,
                        max[1] - min[1] + 1,
                    )
                    .to_image(),
                );
            }
        }
        if let Some(shadow) = self.textures.get("@shadow") {
            let size = [shadow.size[0] * 1.4, shadow.size[1] * 1.4];
            draws.push(Draw {
                texture: "@shadow".into(),
                vertices: quad(
                    [ground[0] - size[0] * 0.5, ground[1] - size[1] * 0.5],
                    size,
                    viewport,
                ),
                depth_test: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
                sort_depth: actor_depth - 0.01,
            });
        }
        let (mut action, mut action_progress) =
            player
                .action_elapsed
                .map_or((player.action, player.progress), |elapsed| {
                    player
                        .action
                        .presentation(elapsed, character.duration(player.action).as_secs_f32())
                });
        let mut attack_facing = player.facing;
        for (_, received, event) in scene.npcs.actors.events.iter().rev() {
            if let sandbox_net::combat::Event::Interaction(p) = event
                && p.target == scene.npcs.local_identity
                && p.kind == 14
                && character.health == 0
            {
                action = crate::action::Action::Dead;
                action_progress = Some(
                    (received.elapsed().as_secs_f32() / character.duration(action).as_secs_f32())
                        .min(1.),
                );
                break;
            }
            if let sandbox_net::combat::Event::AttackStarted(p) = event
                && p.actor == scene.npcs.local_identity
            {
                let elapsed = received.elapsed().as_secs_f32();
                let attack = crate::action::Action::Attack;
                let duration = sandbox_net::combat::attack_duration(
                    character.duration(attack),
                    scene.npcs.actors.local_flags,
                )
                .as_secs_f32();
                if elapsed < duration {
                    action = attack;
                    action_progress = Some(elapsed / duration);
                    if let Some(target) = scene.npcs.actors.records.get(&p.target) {
                        let direction = crate::motion_math::direction_towards(
                            player.position,
                            target.position.map(f32::from),
                        );
                        attack_facing = -(f32::from(direction) + 1.) * std::f32::consts::FRAC_PI_4;
                    }
                }
                break;
            }
        }
        if !matches!(
            action,
            crate::action::Action::Dead | crate::action::Action::Corpse
        ) && let Some((reaction, progress)) = scene.npcs.actors.reaction(
            scene.npcs.local_identity,
            player.position,
            character,
            std::time::Instant::now(),
        ) && !(reaction == crate::action::Action::Pickup
            && matches!(
                player.action,
                crate::action::Action::WalkLeft
                    | crate::action::Action::WalkRight
                    | crate::action::Action::RunLeft
                    | crate::action::Action::RunRight
                    | crate::action::Action::Jump
            ))
        {
            action = reaction;
            action_progress = Some(progress);
            attack_facing = player.facing;
        }
        let cool = character.cool_sample(player.action, player.action_elapsed, player.cool_echo);
        for (part, part_time) in character.parts.iter().map(|part| (part, time)).chain(
            cool.into_iter()
                .flat_map(|(effect, seconds)| effect.parts.iter().map(move |part| (part, seconds))),
        ) {
            if part.opacity(part_time) <= 0.0 {
                continue;
            }
            self.texture(assets, &part.texture);
            let vertices =
                character.vertices(part, part_time, action, attack_facing, action_progress);
            let triangles = part
                .mesh
                .opaque_indices
                .iter()
                .chain(&part.mesh.alpha_indices)
                .map(|i| {
                    let (p, uv) = vertices[*i as usize];
                    Vertex {
                        position: clip(
                            [origin[0] + p[0], origin[1] + p[1]],
                            (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                            viewport,
                        ),
                        uv,
                        opacity: part.opacity(part_time),
                    }
                })
                .collect();
            draws.push(Draw {
                texture: part.texture.clone(),
                vertices: triangles,
                depth_test: true,
                depth_group: 0,
                scissor: None,
                blend: part
                    .effect
                    .as_ref()
                    .map_or(Blend::Alpha, |effect| effect.blend),
                sort_depth: actor_depth,
            });
        }
        for (effect, effect_time) in character.particles.iter().map(|p| (p, time)).chain(
            cool.into_iter()
                .flat_map(|(c, seconds)| c.particles.iter().map(move |p| (p, seconds))),
        ) {
            let vertices = character.particle_vertices(
                effect,
                effect_time,
                action,
                attack_facing,
                action_progress,
            );
            if vertices.is_empty() {
                continue;
            }
            self.texture(assets, &effect.texture);
            draws.push(Draw {
                texture: effect.texture.clone(),
                vertices: vertices
                    .into_iter()
                    .map(|(p, uv, opacity)| Vertex {
                        position: clip(
                            [origin[0] + p[0], origin[1] + p[1]],
                            (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                            viewport,
                        ),
                        uv,
                        opacity,
                    })
                    .collect(),
                depth_test: true,
                depth_group: 0,
                scissor: None,
                blend: effect.timing.blend,
                sort_depth: actor_depth,
            });
        }
        if !self.textures.contains_key("@label") {
            self.upload("@label", crate::labels::image(character)?);
        }
        draws.push(Draw {
            texture: "@label".into(),
            vertices: quad(
                [(origin[0] - 128.0).round(), (origin[1] - 152.0).round()],
                [256.0, 40.0],
                viewport,
            ),
            depth_test: false,
            depth_group: 0,
            scissor: None,
            blend: Blend::Alpha,
            sort_depth: f32::INFINITY,
        });
        // Magnify only the scene around the player's ground position. HUD,
        // minimap, cursors and dialogs below remain in window coordinates.
        self.draw_ground(assets, scene, &mut draws);
        self.draw_npcs(assets, scene, time, &mut draws)?;
        self.draw_actors(assets, scene, time, &mut draws)?;
        self.draw_combat(assets, scene, &mut draws)?;
        if !self.show_names {
            draws.retain(|draw| {
                draw.texture != "@label"
                    && !draw.texture.starts_with("@npc-label/")
                    && !draw.texture.starts_with("@actor-label/")
            });
        }
        let actors_done = started.elapsed();
        let anchor = clip(ground, 0., viewport);
        for draw in &mut draws {
            for vertex in &mut draw.vertices {
                for (axis, origin) in anchor.iter().enumerate().take(2) {
                    vertex.position[axis] =
                        origin + (vertex.position[axis] - origin) * self.zoom.factor();
                }
            }
        }
        if !self.textures.contains_key("@build") {
            self.upload("@build", crate::labels::build_banner(&self.server_name)?);
        }
        draws.push(Draw {
            texture: "@build".into(),
            vertices: quad([4.0, 3.0], self.textures["@build"].size, viewport),
            depth_test: false,
            depth_group: 0,
            scissor: None,
            blend: Blend::Alpha,
            sort_depth: f32::INFINITY,
        });
        if self.minimap_map != Some(map.id) {
            self.minimap_map = Some(map.id);
            self.minimap = None;
            match crate::minimap::Minimap::load(assets, map.id) {
                Ok(Some(minimap)) => {
                    for (key, image) in &minimap.images {
                        self.upload(key, image.clone());
                    }
                    self.minimap = Some(minimap);
                }
                Ok(None) => {}
                Err(error) => eprintln!("Minimap unavailable: {error}"),
            }
        }
        if let Some(minimap) = &self.minimap {
            for item in minimap.quads(map, player.position, camera, viewport) {
                let mut vertices = quad(
                    [item.rect[0], item.rect[1]],
                    [item.rect[2], item.rect[3]],
                    viewport,
                );
                for vertex in &mut vertices {
                    vertex.uv = [
                        item.uv[0] + vertex.uv[0] * item.uv[2],
                        item.uv[1] + vertex.uv[1] * item.uv[3],
                    ];
                }
                draws.push(Draw {
                    texture: item.texture.into(),
                    vertices,
                    depth_test: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                    sort_depth: f32::INFINITY,
                });
            }
        }
        let mut ui = Vec::new();
        if let Some((_, rect)) = self.hud {
            ui.push(Draw {
                texture: "@hud".into(),
                vertices: quad([rect[0], rect[1]], [rect[2], rect[3]], viewport),
                depth_test: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
                sort_depth: f32::INFINITY,
            });
            if !self.equipment_slots.is_empty() {
                let started = *self.equipment_started.get_or_insert(time);
                for (i, (slot, count)) in self.equipment_slots.iter().enumerate() {
                    let frame = quality_frame(time - started, *count);
                    ui.push(Draw {
                        texture: format!("@equipment-slot/{i}/{frame}"),
                        vertices: quad([slot[0], slot[1]], [slot[2], slot[3]], viewport),
                        depth_test: false,
                        depth_group: 0,
                        scissor: None,
                        blend: Blend::Alpha,
                        sort_depth: f32::INFINITY,
                    });
                }
            }
            if let Some(portrait) = self.portrait_rect {
                self.draw_portrait(assets, character, time, portrait, &mut ui)?;
            }
            if let Some((frame, r)) = self.hud_item_use {
                ui.push(Draw {
                    texture: format!("@item-use/{frame}"),
                    vertices: quad([r[0], r[1]], [r[2], r[3]], viewport),
                    depth_test: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                    sort_depth: f32::INFINITY,
                });
            }
            if let Some((r, index)) = self.hud_xp_bar {
                let mut vertices = quad([r[0], r[1]], [r[2], r[3]], viewport);
                for vertex in &mut vertices {
                    vertex.uv = [(index as f32 + 0.5) / 511., 0.5];
                }
                ui.push(Draw {
                    texture: "@xp-bar".into(),
                    vertices,
                    depth_test: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                    sort_depth: f32::INFINITY,
                });
            }
            if self.hud_foreground {
                ui.push(Draw {
                    texture: "@hud-foreground".into(),
                    vertices: quad([rect[0], rect[1]], [rect[2], rect[3]], viewport),
                    depth_test: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                    sort_depth: f32::INFINITY,
                });
            }
        }
        if let Some((image, revision, rect)) = overlay {
            if self.world_dialog_revision != Some(revision) {
                self.upload("@world-dialog", image.clone());
                self.world_dialog_revision = Some(revision);
            }
            let dialog = Draw {
                texture: "@world-dialog".into(),
                vertices: quad([rect[0], rect[1]], [rect[2], rect[3]], viewport),
                depth_test: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
                sort_depth: f32::INFINITY,
            };
            if self.hud_above_dialog {
                ui.insert(0, dialog);
            } else {
                ui.push(dialog);
            }
        }
        draws.extend(ui);
        if self.stream.is_some() {
            let mut remaining = 8;
            for sprite in &map.sprites {
                let p = [sprite.origin[0] - camera[0], sprite.origin[1] - camera[1]];
                if p[0] < -1024.0
                    || p[1] < -1024.0
                    || p[0] > viewport[0] + 512.0
                    || p[1] > viewport[1] + 512.0
                {
                    continue;
                }
                let path = &sprite.frames
                    [(time * 1000.0 / sprite.interval as f32) as usize % sprite.frames.len()];
                if self.textures.contains_key(path) || self.missing.contains(path) {
                    continue;
                }
                self.texture(assets, path);
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
        }
        let content_done = started.elapsed();
        let result = self.present(draws);
        if started.elapsed() > std::time::Duration::from_millis(50) {
            eprintln!(
                "Slow scene draw (warming={}): stream={stream_done:?}, terrain={:?}, actors={:?}, HUD/prefetch={:?}, submit/present={:?}",
                self.warming,
                terrain_done - stream_done,
                actors_done - terrain_done,
                content_done - actors_done,
                started.elapsed() - content_done
            );
        }
        result
    }
    fn draw_portrait(
        &mut self,
        assets: &mut Assets,
        character: &Character,
        time: f32,
        rect: [f32; 4],
        draws: &mut Vec<Draw>,
    ) -> Result<()> {
        let viewport = [self.config.width as f32, self.config.height as f32];
        let Some(scissor) = scissor_rect(rect, [self.config.width, self.config.height]) else {
            return Ok(());
        };
        let fit = match self.portrait_fit {
            Some(fit) => fit,
            None => {
                let fit = crate::paperdoll::Fit::new(character)?;
                self.portrait_fit = Some(fit);
                fit
            }
        };
        for batch in crate::paperdoll::sample(character, fit, time) {
            self.texture(assets, &batch.texture);
            draws.push(Draw {
                texture: batch.texture,
                vertices: batch
                    .vertices
                    .into_iter()
                    .map(|(p, uv, opacity)| Vertex {
                        position: clip(
                            [
                                rect[0] + p[0] * rect[2] / crate::paperdoll::SIZE[0] as f32,
                                rect[1] + p[1] * rect[3] / crate::paperdoll::SIZE[1] as f32,
                            ],
                            (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                            viewport,
                        ),
                        uv,
                        opacity,
                    })
                    .collect(),
                depth_test: true,
                // Outside the complete u32 identity space used by world actors.
                depth_group: 1_u64 << 32,
                scissor: Some(scissor),
                blend: batch.blend,
                sort_depth: f32::INFINITY,
            });
        }
        Ok(())
    }
    pub fn npc_at(&self, scene: Scene<'_>, point: [f32; 2], time: f32) -> Option<u32> {
        let point = self.zoom.unzoom_about(point, self.zoom_anchor);
        let camera = self.camera(scene.map, scene.player.position);
        scene
            .npcs
            .records
            .values()
            .filter(|npc| npc.lookface % 10 <= 7)
            .filter_map(|npc| {
                let model = scene.npcs.models.get(&(npc.lookface / 10))?;
                let ground = scene.map.project([f32::from(npc.x), f32::from(npc.y)]);
                let mut bounds = [
                    f32::INFINITY,
                    f32::INFINITY,
                    f32::NEG_INFINITY,
                    f32::NEG_INFINITY,
                ];
                for part in &model.parts {
                    for (v, _) in model.vertices(part, time, npc.lookface % 10) {
                        bounds[0] = bounds[0].min(v[0]);
                        bounds[1] = bounds[1].min(v[1]);
                        bounds[2] = bounds[2].max(v[0]);
                        bounds[3] = bounds[3].max(v[1]);
                    }
                }
                let p = [
                    point[0] - ground[0] + camera[0],
                    point[1] - ground[1] + camera[1],
                ];
                (p[0] >= bounds[0] && p[0] <= bounds[2] && p[1] >= bounds[1] && p[1] <= bounds[3])
                    .then_some((u32::from(npc.x) + u32::from(npc.y), npc.identity))
            })
            .max()
            .map(|(_, id)| id)
    }
    pub fn reset_character(&mut self) {
        self.textures.remove("@label");
        self.portrait_fit = None;
    }
    pub fn set_ground(&mut self, items: Vec<(sandbox_net::ground::Item, String)>) {
        let keep: HashSet<_> = items.iter().map(|(_, p)| p.as_str()).collect();
        for (_, path) in &self.ground_items {
            if !keep.contains(path.as_str()) {
                self.textures.remove(path);
            }
        }
        self.ground_items = items;
    }
    pub fn ground_at(&self, scene: Scene<'_>, point: [f32; 2]) -> Option<u32> {
        let point = self.unzoom_cursor(point);
        let camera = self.camera(scene.map, scene.player.position);
        self.ground_items
            .iter()
            .filter_map(|(item, path)| {
                let texture = self.textures.get(path)?;
                let ground = scene.map.project([f32::from(item.x), f32::from(item.y)]);
                let r = [
                    ground[0] - camera[0] - texture.size[0] * 0.5,
                    ground[1] - camera[1] - texture.size[1] * 0.5,
                    texture.size[0],
                    texture.size[1],
                ];
                (point[0] >= r[0]
                    && point[0] < r[0] + r[2]
                    && point[1] >= r[1]
                    && point[1] < r[1] + r[3])
                    .then_some((u32::from(item.x) + u32::from(item.y), item.identity))
            })
            .max()
            .map(|(_, id)| id)
    }
    fn draw_ground(&mut self, assets: &mut Assets, scene: Scene<'_>, draws: &mut Vec<Draw>) {
        let camera = self.camera(scene.map, scene.player.position);
        let viewport = [self.config.width as f32, self.config.height as f32];
        let items = std::mem::take(&mut self.ground_items);
        for (item, path) in &items {
            if u32::from(item.x) >= scene.map.data.width
                || u32::from(item.y) >= scene.map.data.height
            {
                continue;
            }
            let p = scene.map.project([f32::from(item.x), f32::from(item.y)]);
            let p = [p[0] - camera[0], p[1] - camera[1]];
            if p[0] < -256.0
                || p[1] < -256.0
                || p[0] > viewport[0] + 256.0
                || p[1] > viewport[1] + 256.0
            {
                continue;
            }
            self.texture(assets, path);
            if let Some(texture) = self.textures.get(path) {
                draws.push(Draw {
                    texture: path.clone(),
                    vertices: quad(
                        // Native Conquer.exe 0x493a94 centers both bitmap axes.
                        [p[0] - texture.size[0] * 0.5, p[1] - texture.size[1] * 0.5],
                        texture.size,
                        viewport,
                    ),
                    depth_test: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                    sort_depth: f32::from(item.x) + f32::from(item.y) - 0.02,
                });
            }
        }
        self.ground_items = items;
    }
    pub fn actor_at(&self, scene: Scene<'_>, point: [f32; 2]) -> Option<u32> {
        let point = self.zoom.unzoom_about(point, self.zoom_anchor);
        let camera = self.camera(scene.map, scene.player.position);
        scene
            .npcs
            .actors
            .records
            .values()
            .filter_map(|actor| {
                if actor.motion == sandbox_net::actors::Motion::Dead
                    || actor.opacity(std::time::Instant::now()) <= 0.
                {
                    return None;
                }
                let model = scene.npcs.actors.model(actor)?;
                let pose = scene
                    .npcs
                    .actors
                    .pose(actor, model, std::time::Instant::now());
                let p = scene.map.project(pose.position);
                let ground = [p[0] - camera[0], p[1] - camera[1] - pose.height];
                let mut bounds = [
                    f32::INFINITY,
                    f32::INFINITY,
                    f32::NEG_INFINITY,
                    f32::NEG_INFINITY,
                ];
                for part in model.parts.iter().filter(|p| p.effect.is_none()) {
                    for (p, _) in model.vertices(part, 0., pose.action, pose.facing, pose.progress)
                    {
                        bounds[0] = bounds[0].min(p[0]);
                        bounds[1] = bounds[1].min(p[1]);
                        bounds[2] = bounds[2].max(p[0]);
                        bounds[3] = bounds[3].max(p[1]);
                    }
                }
                (point[0] >= ground[0] + bounds[0]
                    && point[0] <= ground[0] + bounds[2]
                    && point[1] >= ground[1] + bounds[1]
                    && point[1] <= ground[1] + bounds[3])
                    .then_some((actor.spawn.identity, pose.position[0] + pose.position[1]))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }
    fn draw_actors(
        &mut self,
        assets: &mut Assets,
        scene: Scene<'_>,
        time: f32,
        draws: &mut Vec<Draw>,
    ) -> Result<()> {
        let viewport = [self.config.width as f32, self.config.height as f32];
        let camera = self.camera(scene.map, scene.player.position);
        let stale: Vec<_> = self
            .actor_labels
            .keys()
            .filter(|id| !scene.npcs.actors.records.contains_key(id))
            .copied()
            .collect();
        for id in stale {
            self.actor_labels.remove(&id);
            self.textures.remove(&format!("@actor-label/{id}"));
        }
        let now = std::time::Instant::now();
        for actor in scene.npcs.actors.records.values() {
            let opacity = actor.opacity(now);
            if opacity <= 0. {
                continue;
            }
            let Some(model) = scene.npcs.actors.model(actor) else {
                continue;
            };
            let pose = scene.npcs.actors.pose(actor, model, now);
            let point = scene.map.project(pose.position);
            let ground = [point[0] - camera[0], point[1] - camera[1] - pose.height];
            if ground[0] < -512.
                || ground[1] < -512.
                || ground[0] > viewport[0] + 512.
                || ground[1] > viewport[1] + 512.
            {
                continue;
            }
            let depth = pose.position[0] + pose.position[1];
            if let Some(shadow) = self.textures.get("@shadow") {
                let size = shadow.size.map(|n| n * 1.4 * model.display_scale);
                let mut vertices = quad(
                    [
                        point[0] - camera[0] - size[0] * 0.5,
                        point[1] - camera[1] - size[1] * 0.5,
                    ],
                    size,
                    viewport,
                );
                for vertex in &mut vertices {
                    vertex.opacity = opacity;
                }
                draws.push(Draw {
                    texture: "@shadow".into(),
                    vertices,
                    depth_test: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                    sort_depth: depth - 0.01,
                });
            }
            let mut top = f32::INFINITY;
            for part in &model.parts {
                if part.opacity(time) <= 0. {
                    continue;
                }
                self.texture(assets, &part.texture);
                let vertices = model.vertices(part, time, pose.action, pose.facing, pose.progress);
                for (p, _) in &vertices {
                    top = top.min(p[1]);
                }
                draws.push(Draw {
                    texture: part.texture.clone(),
                    vertices: part
                        .mesh
                        .opaque_indices
                        .iter()
                        .chain(&part.mesh.alpha_indices)
                        .map(|i| {
                            let (p, uv) = vertices[*i as usize];
                            Vertex {
                                position: clip(
                                    [ground[0] + p[0], ground[1] + p[1]],
                                    (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                                    viewport,
                                ),
                                uv,
                                opacity: part.opacity(time) * opacity,
                            }
                        })
                        .collect(),
                    depth_test: true,
                    depth_group: u64::from(actor.spawn.identity),
                    scissor: None,
                    blend: part.effect.as_ref().map_or(Blend::Alpha, |e| e.blend),
                    sort_depth: depth,
                });
            }
            for effect in &model.particles {
                self.texture(assets, &effect.texture);
                let vertices = model
                    .particle_vertices(effect, time, pose.action, pose.facing, pose.progress)
                    .into_iter()
                    .map(|(p, uv, particle_opacity)| Vertex {
                        position: clip(
                            [ground[0] + p[0], ground[1] + p[1]],
                            (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                            viewport,
                        ),
                        uv,
                        opacity: particle_opacity * opacity,
                    })
                    .collect();
                draws.push(Draw {
                    texture: effect.texture.clone(),
                    vertices,
                    depth_test: true,
                    depth_group: u64::from(actor.spawn.identity),
                    scissor: None,
                    blend: effect.timing.blend,
                    sort_depth: depth,
                });
            }
            if !self.show_names || !top.is_finite() {
                continue;
            }
            let name = actor.spawn.name();
            let label = format!("@actor-label/{}", actor.spawn.identity);
            let health = if actor.motion == sandbox_net::actors::Motion::Dead {
                0
            } else {
                actor
                    .attributes
                    .get(&0)
                    .copied()
                    .unwrap_or(u64::from(actor.spawn.health))
            };
            let maximum = model.maximum_health;
            let label_key = format!("{name}:{health}:{maximum}");
            if self
                .actor_labels
                .get(&actor.spawn.identity)
                .is_none_or(|old| *old != label_key)
            {
                self.upload(&label, crate::labels::actor_name(name, health, maximum)?);
                self.actor_labels.insert(actor.spawn.identity, label_key);
            }
            draws.push(Draw {
                texture: label,
                vertices: quad(
                    [ground[0] - 128., ground[1] + top - 36.],
                    [256., 34.],
                    viewport,
                )
                .into_iter()
                .map(|mut vertex| {
                    vertex.opacity *= opacity;
                    vertex
                })
                .collect(),
                depth_test: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
                sort_depth: f32::INFINITY,
            });
        }
        Ok(())
    }
    fn draw_combat(
        &mut self,
        assets: &mut Assets,
        scene: Scene<'_>,
        draws: &mut Vec<Draw>,
    ) -> Result<()> {
        let viewport = [self.config.width as f32, self.config.height as f32];
        let camera = self.camera(scene.map, scene.player.position);
        let mut labels = HashSet::new();
        let mut numbers = Vec::new();
        for (_, received, event) in scene.npcs.actors.events.iter().rev() {
            let elapsed = received.elapsed().as_secs_f32();
            match event {
                sandbox_net::combat::Event::Interaction(p)
                    if elapsed < 1. && [2, 25].contains(&p.kind) =>
                {
                    numbers.push((p.target, p.value, elapsed))
                }
                sandbox_net::combat::Event::Spell(p) if elapsed < 1. => numbers.extend(
                    p.targets
                        .iter()
                        .take(16)
                        .map(|(id, value, _)| (*id, *value, elapsed)),
                ),
                _ => {}
            }
        }
        for (visual_index, visual) in scene.npcs.actors.visuals().into_iter().enumerate() {
            let actor_id = visual.actor;
            let elapsed = visual.started.elapsed().as_secs_f32() - visual.delay;
            let (position, height) = if let Some(position) = visual.fixed_position {
                (position, 0.)
            } else if actor_id == scene.npcs.local_identity {
                (scene.player.position, scene.player.height)
            } else {
                let Some(actor) = scene.npcs.actors.records.get(&actor_id) else {
                    continue;
                };
                let Some(model) = scene.npcs.actors.model(actor) else {
                    continue;
                };
                let pose = scene
                    .npcs
                    .actors
                    .pose(actor, model, std::time::Instant::now());
                (pose.position, pose.height)
            };
            let point = scene.map.project(position);
            let ground = [
                point[0] - camera[0] + visual.offset[0],
                point[1] - camera[1] - height + visual.offset[1],
            ];
            let Some(effect) = scene.npcs.actors.effects.get(&visual.name) else {
                continue;
            };
            let seconds = elapsed - effect.delay;
            if seconds < 0. || !visual.looping && seconds >= effect.duration {
                continue;
            }
            for batch in crate::world_effects::Model::sample_oriented(
                &effect.parts,
                &effect.particles,
                seconds,
                visual.looping,
                visual.rotation,
            ) {
                self.texture(assets, &batch.texture);
                draws.push(Draw {
                    texture: batch.texture,
                    vertices: batch
                        .vertices
                        .into_iter()
                        .map(|(p, uv, opacity)| Vertex {
                            position: clip(
                                [ground[0] + p[0], ground[1] + p[1]],
                                (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                                viewport,
                            ),
                            uv,
                            opacity,
                        })
                        .collect(),
                    depth_test: true,
                    depth_group: (1u64 << 48) | visual_index as u64,
                    scissor: None,
                    blend: batch.blend,
                    // Native role effects are their own drawing component;
                    // intervening actors must not cover a target's hit effect.
                    sort_depth: if visual.fixed_position.is_some() {
                        position[0] + position[1]
                    } else {
                        f32::INFINITY
                    },
                });
            }
        }
        for (target, value, elapsed) in numbers.into_iter().take(64) {
            let position = if target == scene.npcs.local_identity {
                scene.player.position
            } else {
                let Some(actor) = scene.npcs.actors.records.get(&target) else {
                    continue;
                };
                actor.position.map(f32::from)
            };
            let name = format!("@damage/{value}");
            if labels.insert(name.clone()) && !self.combat_labels.contains(&name) {
                let mut label = image::RgbaImage::new(128, 32);
                crate::labels::write_sized(
                    &mut label,
                    crate::labels::font()?.as_ref(),
                    &value.to_string(),
                    [2., 2.],
                    20.,
                    [255, 255, 255],
                );
                self.upload(&name, label);
            }
            let point = scene.map.project(position);
            draws.push(Draw {
                texture: name,
                vertices: quad(
                    [
                        point[0] - camera[0] - 16.,
                        point[1] - camera[1] - 80. - elapsed * 35.,
                    ],
                    [128., 32.],
                    viewport,
                ),
                depth_test: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
                sort_depth: f32::INFINITY,
            });
        }
        for name in self.combat_labels.difference(&labels) {
            self.textures.remove(name);
        }
        self.combat_labels = labels;
        Ok(())
    }
    fn draw_npcs(
        &mut self,
        assets: &mut Assets,
        scene: Scene<'_>,
        time: f32,
        draws: &mut Vec<Draw>,
    ) -> Result<()> {
        let camera = self.camera(scene.map, scene.player.position);
        let viewport = [self.config.width as f32, self.config.height as f32];
        let stale: Vec<_> = self
            .npc_labels
            .keys()
            .filter(|id| !scene.npcs.records.contains_key(id))
            .copied()
            .collect();
        for id in stale {
            self.npc_labels.remove(&id);
            self.textures.remove(&format!("@npc-label/{id}"));
        }
        for npc in scene.npcs.records.values() {
            if u32::from(npc.x) >= scene.map.data.width
                || u32::from(npc.y) >= scene.map.data.height
                || npc.lookface % 10 > 7
            {
                continue;
            }
            let Some(model) = scene.npcs.models.get(&(npc.lookface / 10)) else {
                continue;
            };
            let point = scene.map.project([f32::from(npc.x), f32::from(npc.y)]);
            let ground = [point[0] - camera[0], point[1] - camera[1]];
            if ground[0] < -512.0
                || ground[1] < -512.0
                || ground[0] > viewport[0] + 512.0
                || ground[1] > viewport[1] + 512.0
            {
                continue;
            }
            let depth = f32::from(npc.x) + f32::from(npc.y);
            if let Some(shadow) = self.textures.get("@shadow") {
                let size = [shadow.size[0] * 1.4, shadow.size[1] * 1.4];
                draws.push(Draw {
                    texture: "@shadow".into(),
                    vertices: quad(
                        [ground[0] - size[0] * 0.5, ground[1] - size[1] * 0.5],
                        size,
                        viewport,
                    ),
                    depth_test: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                    sort_depth: depth - 0.01,
                });
            }
            let mut top = f32::INFINITY;
            for part in &model.parts {
                self.texture(assets, &part.texture);
                let vertices = model.vertices(part, time, npc.lookface % 10);
                for (p, _) in &vertices {
                    top = top.min(p[1]);
                }
                draws.push(Draw {
                    texture: part.texture.clone(),
                    vertices: part
                        .mesh
                        .opaque_indices
                        .iter()
                        .chain(&part.mesh.alpha_indices)
                        .map(|index| {
                            let (p, uv) = vertices[*index as usize];
                            Vertex {
                                position: clip(
                                    [ground[0] + p[0], ground[1] + p[1]],
                                    (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                                    viewport,
                                ),
                                uv,
                                opacity: 1.0,
                            }
                        })
                        .collect(),
                    depth_test: true,
                    depth_group: npc.identity.into(),
                    scissor: None,
                    blend: Blend::Alpha,
                    sort_depth: depth,
                });
            }
            let name = npc
                .name
                .as_deref()
                .filter(|s| !s.is_empty())
                .unwrap_or(&model.name);
            let label = format!("@npc-label/{}", npc.identity);
            if self
                .npc_labels
                .get(&npc.identity)
                .is_none_or(|previous| previous != name)
            {
                self.upload(&label, crate::labels::npc_name(name)?);
                self.npc_labels.insert(npc.identity, name.to_owned());
            }
            if top.is_finite() {
                draws.push(Draw {
                    texture: label,
                    vertices: quad(
                        [ground[0] - 128.0, ground[1] + top - 18.0],
                        [256.0, 18.0],
                        viewport,
                    ),
                    depth_test: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                    sort_depth: f32::INFINITY,
                });
            }
        }
        Ok(())
    }
    pub fn draw_front(&mut self, image: &image::RgbaImage, revision: u64) -> Result<bool> {
        self.draw_front_scaled(image, revision, false)
    }
    pub fn draw_front_movie(&mut self, image: &image::RgbaImage, revision: u64) -> Result<bool> {
        self.draw_front_scaled(image, revision, true)
    }
    fn draw_front_scaled(
        &mut self,
        image: &image::RgbaImage,
        revision: u64,
        movie: bool,
    ) -> Result<bool> {
        if self.front_revision != Some(revision) {
            self.upload("@front", image.clone());
            self.front_revision = Some(revision);
        }
        let viewport = [self.config.width as f32, self.config.height as f32];
        let (origin, size) = if movie {
            let r = crate::frontend_layout::intro_movie_rect(viewport);
            ([r.0, r.1], [r.2, r.3])
        } else {
            ([0., 0.], viewport)
        };
        self.present(vec![Draw {
            texture: "@front".into(),
            vertices: quad(origin, size, viewport),
            depth_test: false,
            depth_group: 0,
            scissor: None,
            blend: Blend::Alpha,
            sort_depth: 0.0,
        }])
    }
    fn present(&mut self, mut draws: Vec<Draw>) -> Result<bool> {
        draws.sort_by(|a, b| a.sort_depth.total_cmp(&b.sort_depth));
        // All draw vertices share one growable GPU buffer. Creating one
        // buffer per draw every frame is disproportionately expensive on
        // WebGPU and also costs unnecessary native driver work.
        // Empty geometry is a no-op, but a zero-length WebGPU buffer binding
        // is invalid. Keep it out of both the packed upload and draw list.
        draws.retain(|draw| !draw.vertices.is_empty());
        let mut vertices = Vec::new();
        let mut ranges = Vec::with_capacity(draws.len());
        for draw in &draws {
            let start = vertices.len() as u32;
            vertices.extend_from_slice(&draw.vertices);
            ranges.push(start..vertices.len() as u32);
        }
        let vertex_bytes = bytemuck::cast_slice(&vertices);
        if vertex_bytes.len() as u64 > self.vertex_capacity {
            let required = vertex_bytes.len() as u64;
            let capacity = required
                .checked_next_power_of_two()
                .ok_or("Sprite vertex-buffer size overflow")?;
            if capacity > self.device.limits().max_buffer_size {
                return Err(format!(
                    "Sprite vertex buffer requires {required} bytes, device limit is {}",
                    self.device.limits().max_buffer_size
                )
                .into());
            }
            self.vertex_capacity = capacity;
            self.vertex_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("dynamic sprite vertex buffer (grown)"),
                size: self.vertex_capacity,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if !vertex_bytes.is_empty() {
            self.queue
                .write_buffer(&self.vertex_buffer, 0, vertex_bytes);
        }
        let frame = if self.warming {
            None
        } else {
            Some(match self.surface.get_current_texture() {
                wgpu::CurrentSurfaceTexture::Success(frame)
                | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
                wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => {
                    self.surface.configure(&self.device, &self.config);
                    return Ok(false);
                }
                wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                    return Ok(false);
                }
                wgpu::CurrentSurfaceTexture::Validation => {
                    return Err("Surface validation failed".into());
                }
            })
        };
        let view = if let Some(frame) = &frame {
            frame.texture.create_view(&Default::default())
        } else {
            self.warm_target
                .as_ref()
                .ok_or("Missing warm-up target")?
                .clone()
        };
        let mut encoder = self.device.create_command_encoder(&Default::default());
        // A mesh's local Z buffer belongs to its actor. Preserve the painter
        // order between actors/terrain without carrying one actor's local
        // depth values into another actor at a different map position.
        for (index, group) in depth_passes(
            draws
                .iter()
                .map(|draw| draw.depth_test.then_some(draw.depth_group)),
        )
        .into_iter()
        .enumerate()
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: if index == 0 {
                            wgpu::LoadOp::Clear(wgpu::Color::BLACK)
                        } else {
                            wgpu::LoadOp::Load
                        },
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            for (draw, vertex_range) in draws[group.clone()].iter().zip(&ranges[group]) {
                let Some(texture) = self.textures.get(&draw.texture) else {
                    continue;
                };
                pass.set_pipeline(match draw.blend {
                    Blend::Additive => &self.additive,
                    Blend::ColorAdditive => &self.color_additive,
                    Blend::Alpha if draw.depth_test => &self.actor,
                    _ => &self.sprites,
                });
                pass.set_bind_group(0, &texture.bind, &[]);
                let r = draw
                    .scissor
                    .unwrap_or([0, 0, self.config.width, self.config.height]);
                pass.set_scissor_rect(r[0], r[1], r[2], r[3]);
                pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
                pass.draw(vertex_range.clone(), 0..1);
            }
        }
        self.queue.submit([encoder.finish()]);
        if let Some(frame) = frame {
            self.queue.present(frame);
        }
        Ok(true)
    }
}
fn quality_frame(seconds: f32, count: usize) -> usize {
    // Native 0x465658: elapsed milliseconds / 100, then frame-count modulo.
    if count == 0 || !seconds.is_finite() || seconds < 0.0 {
        return 0;
    }
    (seconds * 10.0).floor() as usize % count
}
fn scissor_rect(rect: [f32; 4], viewport: [u32; 2]) -> Option<[u32; 4]> {
    if !rect.iter().all(|v| v.is_finite()) || rect[2] <= 0.0 || rect[3] <= 0.0 {
        return None;
    }
    let left = rect[0].floor().clamp(0.0, viewport[0] as f32) as u32;
    let top = rect[1].floor().clamp(0.0, viewport[1] as f32) as u32;
    let right = (rect[0] + rect[2]).ceil().clamp(0.0, viewport[0] as f32) as u32;
    let bottom = (rect[1] + rect[3]).ceil().clamp(0.0, viewport[1] as f32) as u32;
    (right > left && bottom > top).then_some([
        left,
        top,
        right.saturating_sub(left),
        bottom.saturating_sub(top),
    ])
}
fn depth_passes(groups: impl Iterator<Item = Option<u64>>) -> Vec<std::ops::Range<usize>> {
    let mut result = Vec::new();
    let mut start = 0;
    let mut length = 0;
    let mut current = None;
    for (index, group) in groups.enumerate() {
        if let Some(actor) = group {
            if current.is_some_and(|previous| previous != actor) {
                result.push(start..index);
                start = index;
            }
            current = Some(actor);
        }
        length = index + 1;
    }
    result.push(start..length);
    result
}
fn clip(p: [f32; 2], z: f32, viewport: [f32; 2]) -> [f32; 3] {
    [
        p[0] / viewport[0] * 2.0 - 1.0,
        1.0 - p[1] / viewport[1] * 2.0,
        z,
    ]
}
fn quad(p: [f32; 2], size: [f32; 2], viewport: [f32; 2]) -> Vec<Vertex> {
    let points = [
        ([p[0], p[1]], [0.0, 0.0]),
        ([p[0] + size[0], p[1]], [1.0, 0.0]),
        ([p[0] + size[0], p[1] + size[1]], [1.0, 1.0]),
        ([p[0], p[1] + size[1]], [0.0, 1.0]),
    ];
    [0, 1, 2, 0, 2, 3]
        .map(|i| Vertex {
            position: clip(points[i].0, 0.9, viewport),
            uv: points[i].1,
            opacity: 1.0,
        })
        .to_vec()
}
fn depth(device: &wgpu::Device, config: &wgpu::SurfaceConfiguration) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: config.width,
                height: config.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

#[cfg(test)]
mod tests {
    use super::quad;

    #[test]
    fn sprite_quad_keeps_its_winding_and_uvs() {
        let vertices = quad([0.0, 0.0], [100.0, 50.0], [200.0, 100.0]);
        assert_eq!(vertices.len(), 6);
        assert_eq!(
            vertices.iter().map(|v| v.position).collect::<Vec<_>>(),
            [
                [-1.0, 1.0, 0.9],
                [0.0, 1.0, 0.9],
                [0.0, 0.0, 0.9],
                [-1.0, 1.0, 0.9],
                [0.0, 0.0, 0.9],
                [-1.0, 0.0, 0.9],
            ]
        );
        assert_eq!(
            vertices.iter().map(|v| v.uv).collect::<Vec<_>>(),
            [
                [0.0, 0.0],
                [1.0, 0.0],
                [1.0, 1.0],
                [0.0, 0.0],
                [1.0, 1.0],
                [0.0, 1.0],
            ]
        );
    }
}
#[cfg(test)]
mod actor_depth_tests {
    use super::depth_passes;
    #[test]
    fn quality_animation_uses_elapsed_100ms_ticks_and_wraps_at_eight_frames() {
        for (seconds, frame) in [
            (0.0, 0),
            (0.099, 0),
            (0.1, 1),
            (0.799, 7),
            (0.8, 0),
            (1.0, 2),
        ] {
            assert_eq!(super::quality_frame(seconds, 8), frame);
        }
        assert_eq!(super::quality_frame(f32::NAN, 8), 0);
        assert_eq!(super::quality_frame(10.0, 0), 0);
        assert_eq!(super::quality_frame(-1.0, 8), 0);
    }
    #[test]
    fn portrait_depth_is_separate_from_every_native_entity_id() {
        assert_eq!(
            depth_passes(
                [
                    Some(u64::from(u32::MAX)),
                    None,
                    Some(1_u64 << 32),
                    Some(1_u64 << 32),
                    None
                ]
                .into_iter()
            ),
            vec![0..2, 2..5]
        );
    }
    #[test]
    fn portrait_scissor_cannot_spill_outside_the_panel_or_window() {
        assert_eq!(
            super::scissor_rect([45.0, 125.0, 140.0, 205.0], [1366, 768]),
            Some([45, 125, 140, 205])
        );
        assert_eq!(
            super::scissor_rect([-2.5, 3.5, 5.0, 6.0], [100, 100]),
            Some([0, 3, 3, 7])
        );
        for r in [
            [200.0, 0.0, 5.0, 5.0],
            [0.0, 0.0, 0.0, 5.0],
            [f32::NAN, 0.0, 5.0, 5.0],
        ] {
            assert_eq!(super::scissor_rect(r, [100, 100]), None);
        }
    }
    #[test]
    fn actor_depth_is_reset_without_disturbing_interleaved_painter_order() {
        assert_eq!(
            depth_passes(
                [
                    None,
                    Some(1),
                    Some(1),
                    None,
                    Some(2),
                    None,
                    Some(0),
                    Some(0)
                ]
                .into_iter()
            ),
            vec![0..4, 4..6, 6..8]
        );
        assert_eq!(depth_passes([None, None].into_iter()), vec![0..2]);
        assert_eq!(depth_passes(std::iter::empty()), vec![0..0]);
    }
}
