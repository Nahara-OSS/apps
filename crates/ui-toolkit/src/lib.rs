//! Nahara's UI Toolkit
//!
//! Collection of GPUI elements and utilities for building desktop applications that matches with Nahara's UI design
//! system.

use std::error::Error;

use gpui::{App, TextRenderingMode};

pub mod fonts;
pub mod theme;

/// Initialize GPUI application context with Nahara's UI Toolkit defaults
///
/// The function do the following things:
///
/// - Load default fonts (Inter + Noto Sans CJK)
/// - Set text rendering mode to grayscale
pub fn init(cx: &mut App) -> Result<(), Box<dyn Error>> {
    fonts::load_toolkit_fonts(cx)?;
    cx.set_text_rendering_mode(TextRenderingMode::Grayscale);
    Ok(())
}
