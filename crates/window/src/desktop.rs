//! Backend softbuffer + winit (feature `desktop`): apresenta o buffer RGBA,
//! traduz teclado/mouse/foco e faz o pacing 60 Hz com catch-up limitado.
//! A rasterização continua na CPU; a janela só faz upload do framebuffer.

use std::num::NonZeroU32;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use api::EngineError;
use input::InputState;
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalSize};
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

use crate::backend;
use crate::keys::key_name;
use crate::pacing::{FrameStats, Pacer, WindowOptions};
use crate::{FrameSource, Viewport, WindowInput};

/// Abre a janela com as opções padrão e roda até fechar.
pub fn run(source: Box<dyn FrameSource>, title: &str) -> Result<(), EngineError> {
    run_with(source, title, WindowOptions::default())
}

/// Abre a janela e roda o loop com pacing/estatísticas configurados.
pub fn run_with(
    source: Box<dyn FrameSource>,
    title: &str,
    options: WindowOptions,
) -> Result<(), EngineError> {
    let event_loop = EventLoop::new().map_err(|e| backend("criar event loop", e))?;
    let mut app = DesktopApp::new(source, title, options);
    event_loop
        .run_app(&mut app)
        .map_err(|e| backend("rodar event loop", e))?;
    if options.stats {
        eprintln!("{}", app.stats.summary());
    }
    let finished = app.source.finish();
    match app.error.take() {
        Some(error) => Err(error),
        None => finished,
    }
}

struct DesktopApp {
    source: Box<dyn FrameSource>,
    input: Arc<Mutex<InputState>>,
    window_input: WindowInput,
    title: String,
    options: WindowOptions,
    window: Option<Arc<Window>>,
    /// Mantém o contexto vivo enquanto a surface existir.
    _context: Option<softbuffer::Context<Arc<Window>>>,
    surface: Option<softbuffer::Surface<Arc<Window>, Arc<Window>>>,
    pacer: Pacer,
    stats: FrameStats,
    last_frame: Instant,
    next_redraw: Instant,
    ticks_done: u64,
    done: bool,
    occluded: bool,
    needs_present: bool,
    error: Option<EngineError>,
}

impl DesktopApp {
    fn new(source: Box<dyn FrameSource>, title: &str, options: WindowOptions) -> Self {
        let input = source.input();
        let now = Instant::now();
        Self {
            source,
            input,
            window_input: WindowInput::new(Viewport::fit(640, 360, 320, 180)),
            title: title.to_string(),
            options,
            window: None,
            _context: None,
            surface: None,
            pacer: Pacer::from_options(options),
            stats: FrameStats::default(),
            last_frame: now,
            next_redraw: now,
            ticks_done: 0,
            done: false,
            occluded: false,
            needs_present: true,
            error: None,
        }
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, error: EngineError) {
        self.error = Some(error);
        event_loop.exit();
    }

    fn resize_viewport(&mut self, size: PhysicalSize<u32>) {
        let width = size.width.max(1);
        let height = size.height.max(1);
        self.window_input
            .set_viewport(Viewport::fit(width, height, 320, 180));
    }

    fn present(&mut self, width: u32, height: u32, pixels: &[u32]) -> Result<(), EngineError> {
        let surface = self
            .surface
            .as_mut()
            .ok_or_else(|| backend("desenhar", "surface ausente"))?;
        let width = NonZeroU32::new(width).ok_or_else(|| backend("desenhar", "largura zero"))?;
        let height = NonZeroU32::new(height).ok_or_else(|| backend("desenhar", "altura zero"))?;
        surface
            .resize(width, height)
            .map_err(|e| backend("redimensionar surface", e))?;
        let mut frame = surface
            .buffer_mut()
            .map_err(|e| backend("obter buffer", e))?;
        if frame.len() != pixels.len() {
            return Err(backend(
                "desenhar",
                format!("buffer {} != janela {}x{}", pixels.len(), width, height),
            ));
        }
        frame.copy_from_slice(pixels);
        frame.present().map_err(|e| backend("apresentar", e))
    }

    fn redraw(&mut self) -> Result<(), EngineError> {
        if self.occluded {
            return Ok(());
        }
        let size = {
            let window = self
                .window
                .as_ref()
                .ok_or_else(|| backend("desenhar", "janela ausente"))?;
            window.inner_size()
        };
        let width = size.width.max(1);
        let height = size.height.max(1);
        self.resize_viewport(size);

        let now = Instant::now();
        let elapsed = now.saturating_duration_since(self.last_frame);
        self.last_frame = now;
        let ticks = self.pacer.advance(elapsed);
        self.stats.record_elapsed(elapsed);
        self.stats.record_dropped(self.pacer.dropped_last());
        if ticks == 0 && !self.needs_present {
            return Ok(());
        }

        for _ in 0..ticks {
            let start = Instant::now();
            self.source.tick()?;
            self.stats.record_tick(start.elapsed());
        }
        self.ticks_done += u64::from(ticks);
        if self
            .options
            .max_frames
            .is_some_and(|max| self.ticks_done >= max)
        {
            self.done = true;
        }

        let start = Instant::now();
        let pixels = self.source.present(width, height)?;
        self.present(width, height, &pixels)?;
        self.stats.record_present(start.elapsed());
        self.stats.record_frame();
        self.needs_present = false;
        Ok(())
    }
}
impl ApplicationHandler for DesktopApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title(self.title.clone())
            .with_inner_size(LogicalSize::new(640.0, 360.0))
            .with_min_inner_size(LogicalSize::new(320.0, 180.0));
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(e) => return self.fail(event_loop, backend("criar janela", e)),
        };
        let context = match softbuffer::Context::new(window.clone()) {
            Ok(context) => context,
            Err(e) => return self.fail(event_loop, backend("criar contexto", e)),
        };
        let surface = match softbuffer::Surface::new(&context, window.clone()) {
            Ok(surface) => surface,
            Err(e) => return self.fail(event_loop, backend("criar surface", e)),
        };
        self.resize_viewport(window.inner_size());
        let now = Instant::now();
        self.last_frame = now;
        self.next_redraw = now;
        self.needs_present = true;
        self.window = Some(window.clone());
        self._context = Some(context);
        self.surface = Some(surface);
        window.request_redraw();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.redraw() {
                    self.fail(event_loop, e);
                    return;
                }
                if self.done {
                    event_loop.exit();
                }
            }
            WindowEvent::Resized(size) => {
                self.resize_viewport(size);
                self.needs_present = true;
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::Occluded(occluded) => {
                self.occluded = occluded;
                self.pacer.reset();
                let now = Instant::now();
                self.last_frame = now;
                self.next_redraw = now;
                if occluded {
                    let mut input = self.input.lock().expect("poisoned");
                    input.release_all();
                } else {
                    self.needs_present = true;
                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                }
            }
            WindowEvent::Focused(focused) => {
                let mut input = self.input.lock().expect("poisoned");
                self.window_input.on_focus(focused, &mut input);
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.repeat {
                    return;
                }
                let Some(key) = key_name(&event.logical_key) else {
                    return;
                };
                let down = event.state == ElementState::Pressed;
                let mut input = self.input.lock().expect("poisoned");
                self.window_input.on_key(&key, down, &mut input);
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.window_input
                    .on_mouse_move(position.x as i32, position.y as i32);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.done {
            event_loop.exit();
            return;
        }
        if self.occluded {
            event_loop.set_control_flow(ControlFlow::Wait);
            return;
        }
        let now = Instant::now();
        if self.needs_present || now >= self.next_redraw {
            if let Some(window) = &self.window {
                window.request_redraw();
            }
            self.next_redraw = now + self.pacer.next_wait();
        }
        if self.options.vsync {
            event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_redraw));
        } else {
            event_loop.set_control_flow(ControlFlow::Poll);
        }
    }
}
