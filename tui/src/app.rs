use crate::{
    app_error::AppError,
    buffer::{Buffer, Color},
    route::Route,
    widget::{Rect, Widget},
    widgets::text_widget::TextWidget,
};

use crate::engine::IntoNode;


/// Top-level widget: owns the route stack and the error/status rows.
/// Terminal ownership (stdout, buffers, raw mode, the event loop) lives in
/// `crate::session::Session`.
pub struct App {
    status_row: Box<TextWidget>,
    routes: Vec<Route>,
}

impl App {
    pub fn new(root: impl IntoNode) -> Self {
        let version = "dev";
        let status_string = format!("q: exit, ver:{:?}", version);
        let status_row =
            TextWidget::new_static(&status_string).set_color(Some(Color::White), Some(Color::Blue));

        App {
            status_row: Box::new(status_row),
            routes: vec![Route::new(vec![root.into_node()])],
        }
    }

    pub fn run(self) -> Result<(), AppError> {
        let mut session = crate::session::Session::new(self)?;
        session.run()
    }

    pub fn update(&mut self) -> Result<(), AppError> {
        self.status_row.update()?;
        Ok(())
    }

    /// Paint the route stack, error row and status row into a
    /// caller-provided buffer of the given size.
    pub fn render(&mut self, buffer: &mut Buffer, size: (u16, u16)) -> Result<(), AppError> {
        let (buffer_width, buffer_height) = size;

        let body_height = buffer_height.saturating_sub(1);


        let area = Rect {
            x: 0,
            y: 0,
            width: buffer_width,
            height: body_height,
        };

        // Clear buffer to start fresh each frame
        // This ensures proper diff when routes are popped
        buffer.clear();

        // Render all routes (bottom to top)
        for route in &mut self.routes {
            route.render(buffer, area)?;
        }

        // status row
        let status_y = buffer_height - 1;
        self.status_row.render(
            buffer,
            Rect {
                x: 0,
                y: status_y,
                width: buffer_width,
                height: 1,
            },
        )?;

        Ok(())
    }
}
