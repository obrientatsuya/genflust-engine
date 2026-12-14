//! Backend softbuffer + winit (feature `desktop`): apresenta o buffer RGBA e
//! traduz teclado/mouse/foco para o input por tick. A rasterização continua na
//! CPU; a janela só faz upload do framebuffer (ENGINE_VISION2 §2.3/§3.1).

use std::num::NonZeroU32;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use api::EngineError;
use input::InputState;
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalSize};
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

use crate::{FrameSource, Viewport, WindowInput};

/// Abre a janela e roda o loop até fechar. Erros de tick/present são
/// propagados e encerram o loop.
pub fn run(source: Box<dyn FrameSource>, title: &str) -> Result<(), EngineError> {
    let event_loop = EventLoop::new().map_err(|e| backend("criar event loop", e))?;
    let mut app = DesktopApp::new(source, title);
    event_loop
        .run_app(&mut app)
        .map_err(|e| backend("rodar event loop", e))?;
    match app.error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

struct DesktopApp {
    source: Box<dyn FrameSource>,
    input: Arc<Mutex<InputState>>,
    window_input: WindowInput,
    title: String,
    window: Option<Arc<Window>>,
    /// Mantém o contexto vivo enquanto a surface existir.
    _context: Option<softbuffer::Context<Arc<Window>>>,
    surface: Option<softbuffer::Surface<Arc<Window>, Arc<Window>>>,
    error: Option<EngineError>,
}

impl DesktopApp {
    fn new(source: Box<dyn FrameSource>, title: &str) -> Self {
        let input = source.input();
        Self {
            source,
            input,
            window_input: WindowInput::new(Viewport::fit(640, 360, 320, 180)),
            title: title.to_string(),
            window: None,
            _context: None,
            surface: None,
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

    fn redraw(&mut self) -> Result<(), EngineError> {
        let window = self
            .window
            .as_ref()
            .ok_or_else(|| backend("desenhar", "janela ausente"))?;
        let size = window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);
        self.resize_viewport(size);

        self.source.tick()?;
        let pixels = self.source.present(width, height)?;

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
        frame.copy_from_slice(&pixels);
        frame.present().map_err(|e| backend("apresentar", e))?;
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
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.redraw() {
                    self.fail(event_loop, e);
                }
            }
            WindowEvent::Resized(size) => {
                self.resize_viewport(size);
                if let Some(window) = &self.window {
                    window.request_redraw();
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
        if let Some(window) = &self.window {
            window.request_redraw();
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(
            Instant::now() + Duration::from_millis(16),
        ));
    }
}

fn key_name(key: &Key) -> Option<String> {
    match key {
        Key::Character(text) => Some(text.to_lowercase()),
        Key::Named(named) => Some(
            match named {
                NamedKey::ArrowLeft => "left",
                NamedKey::ArrowRight => "right",
                NamedKey::ArrowUp => "up",
                NamedKey::ArrowDown => "down",
                NamedKey::Space => "space",
                NamedKey::Enter => "enter",
                NamedKey::Escape => "escape",
                NamedKey::Tab => "tab",
                NamedKey::Backspace => "backspace",
                NamedKey::Delete => "delete",
                NamedKey::Shift => "shift",
                NamedKey::Control => "control",
                NamedKey::Alt => "alt",
                _ => return None,
            }
            .to_string(),
        ),
        _ => None,
    }
}

fn backend(context: &str, error: impl std::fmt::Display) -> EngineError {
    EngineError::new(
        "E105",
        format!("janela: {context}: {error}"),
        "verifique o backend de janela e as libs do sistema (feature desktop)",
    )
}

#[cfg(test)]
mod tests {
    use super::key_name;
    use winit::keyboard::{Key, NamedKey};

    #[test]
    fn maps_common_keys_to_canonical_names() {
        assert_eq!(key_name(&Key::Character("A".into())).as_deref(), Some("a"));
        assert_eq!(
            key_name(&Key::Named(NamedKey::ArrowLeft)).as_deref(),
            Some("left")
        );
        assert_eq!(
            key_name(&Key::Named(NamedKey::Space)).as_deref(),
            Some("space")
        );
        assert_eq!(
            key_name(&Key::Named(NamedKey::Escape)).as_deref(),
            Some("escape")
        );
        assert_eq!(key_name(&Key::Dead(None)), None);
    }
}
