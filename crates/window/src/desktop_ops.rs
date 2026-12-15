//! Small DesktopApp helpers kept in a child module for R1.
use winit::dpi::PhysicalSize;
use winit::event_loop::ActiveEventLoop;

use super::DesktopApp;

impl DesktopApp {
    pub(super) fn fail(&mut self, event_loop: &ActiveEventLoop, error: api::EngineError) {
        self.error = Some(error);
        event_loop.exit();
    }

    pub(super) fn resize_viewport(&mut self, size: PhysicalSize<u32>) {
        let width = size.width.max(1);
        let height = size.height.max(1);
        self.window_input
            .set_viewport(crate::desktop_size::fit_viewport(
                width,
                height,
                self.frame_size,
            ));
    }
}
