use crate::{
    app_error::AppError,
    buffer::{Buffer, Color},
    children,
    route::Route,
    widget::{Rect, Widget},
    widgets::{
        container_widget::{Alignment, Container, Layout},
        text_widget::TextWidget,
    },
};

use crate::engine::IntoNode;

/// Top-level widget: owns the route stack and status row.
/// Terminal ownership (stdout, buffers, raw mode, the event loop) lives in
/// `crate::session::Session`.
pub struct App {
    routes: Vec<Route>,
}

impl App {
    pub fn new(root: impl Widget + 'static) -> Self {
        let status_string = format!("q: exit, ver:{:?}", env!("CARGO_PKG_VERSION"));
        let status_row =
            TextWidget::new_static(&status_string).set_color(Some(Color::White), Some(Color::Blue));

        let main_root = Container::new()
            .layout(Layout::Vertical)
            .alignment(Alignment::Start)
            .children(children![root, status_row]);

        App {
            routes: vec![Route::new(vec![main_root.into_node()])],
        }
    }

    pub fn run(self) -> Result<(), AppError> {
        let mut session = crate::session::Session::new(self)?;
        session.run()
    }

    /// Paint the route stack, error row and status row into a
    /// caller-provided buffer of the given size.
    pub fn render(&mut self, buffer: &mut Buffer, size: (u16, u16)) -> Result<(), AppError> {
        let (buffer_width, buffer_height) = size;

        let area = Rect {
            x: 0,
            y: 0,
            width: buffer_width,
            height: buffer_height,
        };

        // Clear buffer to start fresh each frame
        // This ensures proper diff when routes are popped
        buffer.clear();

        // Render all routes (bottom to top)
        for route in &mut self.routes {
            route.render(buffer, area)?;
        }

        Ok(())
    }
}
