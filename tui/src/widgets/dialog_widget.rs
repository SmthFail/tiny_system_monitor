use crate::app_error::AppError;
use crate::buffer::Buffer;
use crate::widget::{ChildConstraints, Rect, Widget};
use crate::widgets::box_widget::BoxWidget;
use crate::widgets::text_widget::TextWidget;
pub struct DialogWidget {
    box_widget: BoxWidget,
    is_visible: bool,
}

use std::time::Instant;

impl DialogWidget {
    pub fn new(title: &str, message: &str) -> Self {
        let text_widget = TextWidget::new_static(message).max_lines(10);

        let box_widget = BoxWidget::new()
            .border(true)
            .name(String::from(title))
            .child(text_widget);

        Self {
            box_widget,
            is_visible: false,
        }
    }

    pub fn show(&mut self) {
        self.is_visible = true;
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
    }

    pub fn toggle(&mut self) {
        self.is_visible = !self.is_visible;
    }

    pub fn is_visible(&self) -> bool {
        self.is_visible
    }
}

impl Widget for DialogWidget {
    fn render(&mut self, buf: &mut Buffer, area: Rect) -> Result<(), AppError> {
        if !self.is_visible {
            return Ok(());
        }

        let dialog_width = std::cmp::min(25u16, area.width.saturating_sub(2));
        let dialog_height = std::cmp::min(5u16, area.height.saturating_sub(2));
        let x = area.x + (area.width - dialog_width) / 2;
        let y = area.y + (area.height - dialog_height) / 2;

        let dialog_area = Rect {
            x,
            y,
            width: dialog_width,
            height: dialog_height,
        };

        for y_pos in dialog_area.y..(dialog_area.y + dialog_area.height) {
            for x_pos in dialog_area.x..(dialog_area.x + dialog_area.width) {
                if x_pos < buf.width && y_pos < buf.height {
                    let cell = crate::buffer::Cell::new(' ').bg(Some(crate::buffer::Color::Black));
                    buf.set_cell(x_pos, y_pos, cell);
                }
            }
        }

        self.box_widget.render(buf, dialog_area)
    }

    fn get_constraints(&self) -> ChildConstraints {
        if self.is_visible {
            ChildConstraints {
                min_width: Some(20),
                max_width: Some(60),
                min_height: Some(5),
                max_height: Some(15),
            }
        } else {
            ChildConstraints {
                min_width: Some(0),
                max_width: Some(0),
                min_height: Some(0),
                max_height: Some(0),
            }
        }
    }

    fn update(&mut self, now: Instant) -> Result<(), AppError> {
        if self.is_visible {
            self.box_widget.update(now)
        } else {
            Ok(())
        }
    }
}
