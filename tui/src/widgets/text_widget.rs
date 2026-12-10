use crate::app_error::AppError;
use crate::buffer::{Buffer, Cell, Color};
use crate::cell_types::CellString;
use crate::widget::{ChildConstraints, Rect, Widget};
use std::time::Instant;

// Helper function to wrap text to fit within specified width
fn wrap_text(text: &str, max_width: usize, max_lines: usize) -> Vec<String> {
    let mut lines = Vec::new();

    // If max_width is too small to be useful, return the text as a single line
    if max_width < 3 {
        return vec![text.to_string()];
    }

    // First, split by actual newlines in the text
    for paragraph in text.split('\n') {
        // Then wrap each paragraph by max_width
        let wrapped_paragraph_lines = wrap_line(paragraph, max_width);
        lines.extend(wrapped_paragraph_lines);

        // If we've hit the maximum number of lines, return early
        if lines.len() >= max_lines {
            break;
        }
    }

    // Only keep up to max_lines
    if lines.len() > max_lines {
        lines.truncate(max_lines);
    }

    lines
}

// Helper function to wrap a single line of text by max_width
fn wrap_line(text: &str, max_width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let words: Vec<&str> = text.split_whitespace().collect();

    if words.is_empty() {
        if !text.is_empty() {
            // If text contains only whitespace or special characters, handle it appropriately
            return vec![text.to_string()];
        } else {
            // Empty text
            return vec![String::new()];
        }
    }

    let mut current_line = String::new();

    for word in words {
        // Create a test line to see if the word fits
        let test_line = if current_line.is_empty() {
            word.to_string()
        } else {
            format!("{} {}", current_line, word)
        };

        if test_line.len() <= max_width {
            // Word fits in the current line
            current_line = test_line;
        } else {
            // Word doesn't fit, so we need to start a new line

            // If we have content in current line, add it first
            if !current_line.is_empty() {
                lines.push(current_line);
            }

            // Now handle the word that didn't fit - might need to break it
            if word.len() > max_width {
                // Word is longer than max_width, break it into chunks
                let word_chars: Vec<char> = word.chars().collect();
                let chunks: Vec<String> = word_chars
                    .chunks(max_width.saturating_sub(1))
                    .map(|chunk| chunk.iter().collect())
                    .collect();

                // Add all but the last chunk as full lines
                for chunk in chunks.iter().take(chunks.len() - 1) {
                    lines.push(chunk.clone());
                }

                // The last chunk becomes the new current line
                current_line = chunks.last().unwrap_or(&String::new()).clone();
            } else {
                // Word is short enough to be its own line
                current_line = word.to_string();
            }
        }
    }

    // Add the last line if it's not empty
    if !current_line.is_empty() {
        lines.push(current_line);
    }

    // If the text was empty, add an empty line
    if lines.is_empty() && !text.is_empty() {
        lines.push(text.to_string());
    }

    lines
}

pub enum TextSource {
    Static(String),
    Editable(CellString),
}

pub struct TextWidget {
    pub text: TextSource,
    pub fg: Option<Color>,
    pub bg: Option<Color>,
    max_lines: Option<u16>,
}

impl TextWidget {
    pub fn new_static(text: &str) -> Self {
        Self {
            text: TextSource::Static(text.to_owned()),
            fg: None,
            bg: None,
            max_lines: None,
        }
    }

    pub fn new_editable(text: CellString) -> Self {
        Self {
            text: TextSource::Editable(text),
            fg: None,
            bg: None,
            max_lines: None,
        }
    }

    pub fn set_color(mut self, fg: Option<Color>, bg: Option<Color>) -> Self {
        self.fg = fg;
        self.bg = bg;
        self
    }

    pub fn max_lines(mut self, max_lines: u16) -> Self {
        self.max_lines = Some(max_lines);
        self
    }
}

impl Widget for TextWidget {
    fn render(&mut self, buff: &mut Buffer, area: Rect) -> Result<(), AppError> {
        let max_width = area.width as usize;
        let max_height = area.height as usize;

        if max_width < 3 {
            return Err(AppError::warning("Overflowed!"));
        }

        let text_content = match &self.text {
            TextSource::Static(s) => s.clone(),
            TextSource::Editable(s) => s.get_str(),
        };

        let max_lines = self.max_lines.unwrap_or(1) as usize;
        let effective_max_lines = std::cmp::min(max_lines, max_height);

        let text_lines = wrap_text(&text_content, max_width, effective_max_lines);

        let has_overflow = text_lines.len() > effective_max_lines;

        for (line_idx, line) in text_lines.iter().take(effective_max_lines).enumerate() {
            let y = area.y + line_idx as u16;

            if y >= buff.height {
                break;
            }

            let line_chars: Vec<char> = line.chars().collect();
            let mut truncated_line = line_chars;

            let is_last_shown_line = line_idx == effective_max_lines - 1;

            if truncated_line.len() > max_width {
                if is_last_shown_line && has_overflow {
                    if max_width >= 3 {
                        truncated_line.truncate(max_width - 3);
                        truncated_line.extend_from_slice(&['.', '.', '.']);
                    } else {
                        truncated_line.truncate(max_width);
                    }
                } else if truncated_line.len() > max_width {
                    if max_width >= 1 {
                        truncated_line.truncate(max_width - 1);
                        truncated_line.push('…');
                    } else {
                        truncated_line.truncate(max_width);
                    }
                }
            }

            for (char_idx, ch) in truncated_line.iter().enumerate() {
                let x = area.x + char_idx as u16;
                if x < buff.width {
                    let cell = Cell::new(*ch).fg(self.fg.clone()).bg(self.bg.clone());
                    buff.set_cell(x, y, cell);
                }
            }

            for char_idx in truncated_line.len()..max_width {
                let x = area.x + char_idx as u16;
                if x < buff.width {
                    let cell = Cell::new(' ').bg(self.bg.clone());
                    buff.set_cell(x, y, cell);
                }
            }
        }

        Ok(())
    }

    fn get_constraints(&self) -> ChildConstraints {
        let has_multiline = self.max_lines.is_some() && self.max_lines.unwrap() > 1;

        let mut constraints = ChildConstraints {
            min_width: Some(1),
            max_width: None,
            min_height: Some(1),
            max_height: if has_multiline {
                self.max_lines
            } else {
                Some(1)
            },
        };

        if let Some(max_lines) = self.max_lines {
            constraints.max_height = Some(max_lines);
        }

        constraints
    }

    fn update(&mut self, _now: Instant) -> Result<(), AppError> {
        Ok(())
    }
}
