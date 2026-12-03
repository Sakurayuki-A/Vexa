use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use vexa_core::{
    Color, Constraints, ImeEvent, Key, Modifiers, MouseButton, Point, Size, TextureId, UiEvent,
    UiTree,
};
use vexa_icons::IconLibrary;
use vexa_image::ImageLibrary;
use vexa_wgpu::Renderer;
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalSize};
use winit::event::{ElementState, Ime, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key as WinitKey, ModifiersState, NamedKey};
use winit::window::{Window, WindowId};

pub struct Options
{
    pub title: String,
    pub size: (f32, f32),
    pub background: Color,
    pub icon_library: Option<Rc<RefCell<IconLibrary>>>,
    pub image_library: Option<Rc<RefCell<ImageLibrary>>>,
}

impl Default for Options
{
    fn default() -> Self
    {
        Self {
            title: "Vexa".to_string(),
            size: (1280.0, 720.0),
            background: Color::hex_rgb(0x101216),
            icon_library: None,
            image_library: None,
        }
    }
}

struct Host
{
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
    scale: f32,
    text_version: u64,
    icon_library: Option<Rc<RefCell<IconLibrary>>>,
    icon_version: u64,
    image_library: Option<Rc<RefCell<ImageLibrary>>>,
    image_version: u64,
    last_tick: Instant,
    animating: bool,
}

impl Host
{
    fn new(
        window: Arc<Window>,
        icon_library: Option<Rc<RefCell<IconLibrary>>>,
        image_library: Option<Rc<RefCell<ImageLibrary>>>,
    ) -> Self
    {
        let instance = wgpu::Instance::new(&instance_descriptor());
        let surface = instance
            .create_surface(window.clone())
            .expect("failed to create surface");
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .expect("failed to request adapter");
        let (device, queue) = pollster::block_on(
            adapter.request_device(&wgpu::DeviceDescriptor::default()),
        )
        .expect("failed to request device");

        let capabilities = surface.get_capabilities(&adapter);
        let format = capabilities
            .formats
            .iter()
            .copied()
            .find(|format| format.is_srgb())
            .unwrap_or(capabilities.formats[0]);
        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: capabilities.alpha_modes[0],
            view_formats: Vec::new(),
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);
        let renderer = Renderer::new(&device, &queue, format);

        window.set_ime_allowed(true);

        Self {
            window,
            surface,
            device,
            queue,
            config,
            renderer,
            scale: 1.0,
            text_version: u64::MAX,
            icon_library,
            icon_version: u64::MAX,
            image_library,
            image_version: u64::MAX,
            last_tick: Instant::now(),
            animating: false,
        }
    }

    fn resize(&mut self, size: PhysicalSize<u32>)
    {
        if size.width == 0 || size.height == 0
        {
            return;
        }
        self.config.width = size.width;
        self.config.height = size.height;
        self.surface.configure(&self.device, &self.config);
    }

    fn set_scale(&mut self, scale: f32)
    {
        self.scale = scale.max(0.1);
        let size = self.window.inner_size();
        self.resize(size);
    }

    fn sync_text_atlas(&mut self)
    {
        let system = vexa_text::global()
            .lock()
            .expect("text system poisoned");
        let version = system.atlas().version;
        if version == self.text_version
        {
            return;
        }
        let atlas = system.atlas();
        self.renderer.register_texture(
            &self.device,
            &self.queue,
            TextureId::GLYPH_ATLAS,
            atlas.width,
            atlas.height,
            &atlas.pixels,
        );
        self.text_version = version;
    }

    fn sync_icon_atlas(&mut self)
    {
        let Some(library) = &self.icon_library
        else
        {
            return;
        };
        let library = library.borrow();
        if library.version() == self.icon_version
        {
            return;
        }
        let atlas = library.atlas();
        self.renderer.register_texture(
            &self.device,
            &self.queue,
            TextureId::ICON_ATLAS,
            atlas.width,
            atlas.height,
            &atlas.pixels,
        );
        self.icon_version = library.version();
    }

    fn sync_images(&mut self)
    {
        let Some(library) = &self.image_library
        else
        {
            return;
        };
        let mut library = library.borrow_mut();
        if library.version() == self.image_version
        {
            return;
        }
        for image in library.drain_pending()
        {
            self.renderer.register_texture(
                &self.device,
                &self.queue,
                image.texture,
                image.width,
                image.height,
                &image.rgba,
            );
        }
        self.image_version = library.version();
    }

    fn render(&mut self, tree: &mut UiTree, background: Color)
    {
        let now = Instant::now();
        let dt = (now - self.last_tick).as_secs_f32().min(0.05);
        self.last_tick = now;
        self.animating = tree.tick(dt);
        tree.poll();
        let logical = Size::new(
            self.config.width as f32 / self.scale,
            self.config.height as f32 / self.scale,
        );
        if tree.needs_layout()
        {
            tree.layout(Constraints::tight(logical));
        }
        self.sync_text_atlas();
        self.sync_icon_atlas();
        self.sync_images();
        let layered = tree.paint_layered();

        let frame = match self.surface.get_current_texture()
        {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
            Err(error) => {
                log::warn!("surface error: {error}");
                return;
            }
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("vexa-encoder"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("vexa-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: background.r as f64,
                            g: background.g as f64,
                            b: background.b as f64,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            let screen = Size::new(self.config.width as f32, self.config.height as f32);
            if let Some(blur) = layered.blur
            {
                self.renderer.render_layered(
                    &self.device,
                    &self.queue,
                    &mut pass,
                    screen,
                    self.scale,
                    &layered.base,
                    blur.rect,
                    blur.strength,
                    blur.corner_radius,
                    &layered.overlay,
                );
            }
            else
            {
                self.renderer.render(
                    &self.device,
                    &self.queue,
                    &mut pass,
                    screen,
                    self.scale,
                    &layered.base,
                );
            }
        }
        self.queue.submit(Some(encoder.finish()));
        frame.present();
    }
}

struct App
{
    tree: Option<UiTree>,
    options: Options,
    host: Option<Host>,
    modifiers: Modifiers,
    cursor: Point,
    frames: u32,
    frame_limit: Option<u32>,
}

impl App
{
    fn new(tree: UiTree, options: Options) -> Self
    {
        let frame_limit = std::env::var("NV_GLAYER_FRAMES")
            .ok()
            .and_then(|value| value.parse().ok());
        Self {
            tree: Some(tree),
            options,
            host: None,
            modifiers: Modifiers::default(),
            cursor: Point::ZERO,
            frames: 0,
            frame_limit,
        }
    }

    fn host(&self) -> Option<&Host>
    {
        self.host.as_ref()
    }

    fn tree(&mut self) -> Option<&mut UiTree>
    {
        self.tree.as_mut()
    }

    fn dispatch(&mut self, event: UiEvent)
    {
        if let Some(tree) = self.tree()
        {
            tree.dispatch(&event);
        }
    }
}

impl ApplicationHandler for App
{
    fn resumed(&mut self, event_loop: &ActiveEventLoop)
    {
        if self.host.is_some()
        {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title(&self.options.title)
            .with_inner_size(LogicalSize::new(self.options.size.0, self.options.size.1));
        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .expect("failed to create window"),
        );
        let mut host = Host::new(
            window,
            self.options.icon_library.clone(),
            self.options.image_library.clone(),
        );
        host.set_scale(host.window.scale_factor() as f32);
        self.host = Some(host);
        if let Some(tree) = self.tree()
        {
            tree.mark_layout();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    )
    {
        match event
        {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(host) = &mut self.host
                {
                    host.resize(size);
                    host.window.request_redraw();
                }
                if let Some(tree) = self.tree()
                {
                    tree.mark_layout();
                }
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                if let Some(host) = &mut self.host
                {
                    host.set_scale(scale_factor as f32);
                    host.window.request_redraw();
                }
                if let Some(tree) = self.tree()
                {
                    tree.mark_layout();
                }
            }
            WindowEvent::RedrawRequested => {
                if let (Some(host), Some(tree)) = (&mut self.host, self.tree.as_mut())
                {
                    host.render(tree, self.options.background);
                }
                self.frames += 1;
                if let Some(limit) = self.frame_limit
                {
                    if self.frames >= limit
                    {
                        event_loop.exit();
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let scale = self.host().map(|host| host.scale).unwrap_or(1.0);
                self.cursor =
                    Point::new(position.x as f32 / scale, position.y as f32 / scale);
                self.dispatch(UiEvent::MouseMove { pos: self.cursor });
            }
            WindowEvent::CursorLeft { .. } => {
                self.dispatch(UiEvent::MouseLeave);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let button = map_button(button);
                let event = match state
                {
                    ElementState::Pressed => UiEvent::MouseDown {
                        pos: self.cursor,
                        button,
                    },
                    ElementState::Released => UiEvent::MouseUp {
                        pos: self.cursor,
                        button,
                    },
                };
                self.dispatch(event);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let delta = match delta
                {
                    MouseScrollDelta::LineDelta(x, y) => Point::new(x * 48.0, y * 48.0),
                    MouseScrollDelta::PixelDelta(position) => {
                        Point::new(position.x as f32, position.y as f32)
                    }
                };
                self.dispatch(UiEvent::Wheel { delta });
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                self.modifiers = map_modifiers(modifiers.state());
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let key = match map_key(&event.logical_key)
                {
                    Some(key) => key,
                    None => return,
                };
                match event.state
                {
                    ElementState::Pressed => {
                        self.dispatch(UiEvent::KeyDown {
                            key,
                            modifiers: self.modifiers,
                            repeat: event.repeat,
                        });
                        if !self.modifiers.ctrl && !self.modifiers.alt && !self.modifiers.logo
                        {
                            if let Some(text) = event.text
                            {
                                if !text.is_empty()
                                {
                                    self.dispatch(UiEvent::Text(text.to_string()));
                                }
                            }
                        }
                    }
                    ElementState::Released => {
                        self.dispatch(UiEvent::KeyUp {
                            key,
                            modifiers: self.modifiers,
                        });
                    }
                }
            }
            WindowEvent::Ime(ime) => {
                let event = match ime
                {
                    Ime::Enabled => ImeEvent::Enabled,
                    Ime::Preedit(text, cursor) => ImeEvent::Preedit(text, cursor),
                    Ime::Commit(text) => ImeEvent::Commit(text),
                    Ime::Disabled => ImeEvent::Disabled,
                };
                self.dispatch(UiEvent::Ime(event));
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop)
    {
        let Some(host) = &self.host
        else
        {
            return;
        };
        let animating = self
            .host
            .as_ref()
            .map(|host| host.animating)
            .unwrap_or(false);
        let request = animating
            || self
                .tree
                .as_ref()
                .map(|tree| tree.needs_layout() || tree.needs_paint())
                .unwrap_or(false);
        let testing = self
            .frame_limit
            .map(|limit| self.frames < limit)
            .unwrap_or(false);
        if request || testing
        {
            host.window.request_redraw();
        }
    }
}

fn instance_descriptor() -> wgpu::InstanceDescriptor
{
    let mut descriptor = wgpu::InstanceDescriptor::from_env_or_default();
    #[cfg(target_os = "windows")]
    if std::env::var_os("WGPU_BACKEND").is_none()
    {
        descriptor.backends = wgpu::Backends::DX12;
    }
    descriptor
}

pub fn run(tree: UiTree, options: Options) -> Result<(), Box<dyn std::error::Error>>
{
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = App::new(tree, options);
    event_loop.run_app(&mut app)?;
    Ok(())
}

fn map_modifiers(state: ModifiersState) -> Modifiers
{
    Modifiers {
        shift: state.shift_key(),
        ctrl: state.control_key(),
        alt: state.alt_key(),
        logo: state.super_key(),
    }
}

fn map_button(button: winit::event::MouseButton) -> MouseButton
{
    match button
    {
        winit::event::MouseButton::Left => MouseButton::Left,
        winit::event::MouseButton::Right => MouseButton::Right,
        winit::event::MouseButton::Middle => MouseButton::Middle,
        winit::event::MouseButton::Back => MouseButton::Back,
        winit::event::MouseButton::Forward => MouseButton::Forward,
        winit::event::MouseButton::Other(value) => MouseButton::Other(value as u8),
    }
}

fn map_key(key: &WinitKey) -> Option<Key>
{
    match key
    {
        WinitKey::Named(named) => match named
        {
            NamedKey::Tab => Some(Key::Tab),
            NamedKey::Enter => Some(Key::Enter),
            NamedKey::Escape => Some(Key::Escape),
            NamedKey::Backspace => Some(Key::Backspace),
            NamedKey::Delete => Some(Key::Delete),
            NamedKey::ArrowLeft => Some(Key::ArrowLeft),
            NamedKey::ArrowRight => Some(Key::ArrowRight),
            NamedKey::ArrowUp => Some(Key::ArrowUp),
            NamedKey::ArrowDown => Some(Key::ArrowDown),
            NamedKey::Home => Some(Key::Home),
            NamedKey::End => Some(Key::End),
            NamedKey::PageUp => Some(Key::PageUp),
            NamedKey::PageDown => Some(Key::PageDown),
            NamedKey::Space => Some(Key::Space),
            NamedKey::F1 => Some(Key::Function(1)),
            NamedKey::F2 => Some(Key::Function(2)),
            NamedKey::F3 => Some(Key::Function(3)),
            NamedKey::F4 => Some(Key::Function(4)),
            NamedKey::F5 => Some(Key::Function(5)),
            _ => Some(Key::Other),
        },
        WinitKey::Character(text) => text.chars().next().map(Key::Character),
        _ => None,
    }
}