//! FileSprint: the app's icons, with their line drawn thicker (`rf_core::iconlook::bolder`). The icons are the UI library's
//! own set, handed on as they are but for that one width: every icon of the app is bolder, in the toolbar, the menus and the
//! lists alike. (The Windows File Explorer look draws its icons from Windows' icon font, which has one weight: those stay.)

use std::borrow::Cow;

use gpui_kit::{AssetSource, Result, SharedString};

pub struct Icons;

impl AssetSource for Icons {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let found = gpui_kit::assets::AllAssets.load(path)?;
        Ok(found.map(|bytes| match rf_core::iconlook::bolder(&bytes) {
            Some(bold) if path.starts_with("icons/") => Cow::Owned(bold),
            _ => bytes,
        }))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        gpui_kit::assets::AllAssets.list(path)
    }
}
