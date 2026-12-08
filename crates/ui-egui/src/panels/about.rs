//! Help ▸ About Studio Ultra: the Ryvont logo, the app's name, version, a one-line description and
//! the copyright, in one small dialog with a Close button.

use craft::ui::contract::{Bind, Gap, Show as _, ShowContainer as _};
use craft::ui::dialog::Prompt;
use craft::ui::display::{Picture, PictureSize, Shade, Text};
use craft::ui::layout_components::Stack;
use craft::ui::list::ThumbSize;
use craft::ui::patterns::form_dialogs::AboutImage;
use craft::ui::sections::{DialogRole, FooterButton};
use craft::ui::style::TypeRole;

use crate::StudioUltraApp;

/// The Ryvont logo, with a dark R on a light interface and a light R on a dark one: the one source
/// of it, for the About dialog and the Import screen.
pub(crate) fn wordmark() -> AboutImage {
    AboutImage::svg("Ryvont", include_bytes!("../../../../docs/brand/ryvont-logo.svg"))
        .dark(include_bytes!("../../../../docs/brand/ryvont-logo-white.svg"))
}

/// Draws the dialog while it is open; true while it stays open (Close, Enter, Escape and the close
/// box close it).
pub(crate) fn show(app: &mut StudioUltraApp, ui: &mut egui::Ui) -> bool {
    let mark = wordmark();
    let logo = if app.ui.dark { mark.dark.unwrap_or(mark.svg) } else { mark.svg };
    let version = format!("{} {}", tl!("Version"), crate::os_window::display_version());
    let mut open = true;
    let prompt = Prompt::new(tl!("About Studio Ultra"), tl!("Professional video editing, color and sound."))
        .automation_key("about")
        .opened(Bind::bound(&mut open))
        .extras(move |ui| {
            Stack::new().gap(Gap::PageTitle).show(ui, |ui, _| {
                Picture::svg("Ryvont", logo).extent(PictureSize::Thumb(ThumbSize::Large)).show(ui);
                Text::new("Studio Ultra").role(TypeRole::PageTitle).show(ui);
                Text::new(version.clone()).show(ui);
                Text::new("© 2026 Ryvont").shade(Shade::Muted).show(ui);
            });
        })
        .answers([FooterButton::new(tl!("Close"), DialogRole::Cancel).key("close")]);
    let shown = craft::ui::runtime::env::with_env(ui, crate::panels::dialogs::small_window, |ui| prompt.show(ui));
    !(shown.picked.is_some() || shown.closed.is_some() || !open)
}
