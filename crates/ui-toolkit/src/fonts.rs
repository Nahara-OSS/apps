use std::{borrow::Cow, error::Error};

use gpui::App;

/// Get all toolkit fonts
pub fn get_toolkit_fonts() -> [Cow<'static, [u8]>; 1] {
    [
        //
        Cow::Borrowed(include_bytes!(concat!(env!("OUT_DIR"), "/fonts/inter.ttf")).as_slice()),
    ]
}

/// Load all toolkit fonts
pub fn load_toolkit_fonts(cx: &App) -> Result<(), Box<dyn Error>> {
    cx.text_system().add_fonts(get_toolkit_fonts().into())?;
    Ok(())
}
