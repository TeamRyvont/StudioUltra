//! Headless UI test that Studio Ultra shows no community or third-party links: none in the Help
//! menu, none in the header, none in About and none on the Home (Import) screen.
//!
//! Set `STUDIOULTRA_UI_SNAPSHOT_DIR=<dir>` to also render the window offscreen with wgpu and write
//! `links-*.png` there; without it no GPU is needed.

use crate::support::{Drive, Launch, builder, demo_session, driver, save_snapshot, with_snapshots};
use serde_json::json;

driver!(Driver);

impl Driver {
    fn demo() -> Self {
        Self::open(demo_session(), with_snapshots(builder()))
    }
    fn snapshot(&mut self, name: &str) {
        save_snapshot(self, 2, &format!("links-{name}.png"));
    }
}

#[test]
fn no_community_links_anywhere() {
    let mut d = Driver::demo();
    let menu = d.ok("ui.menu.list", json!({}));
    let rows = menu.as_array().expect("the menu rows");
    for id in ["help.discord", "help.website", "help.appPage", "help.github", "help.reportIssue"] {
        assert!(rows.iter().all(|row| row["id"] != id), "the Help menu has no {id}");
    }
    assert!(d.ids("header.discord").is_empty(), "the header has no Discord button");
    d.snapshot("header");
    d.ok("engine.execute", json!({"command": "app.about", "params": {}}));
    d.frames(3);
    {
        use egui_kittest::kittest::Queryable as _;
        assert!(d.harness.query_by_label("Studio Ultra").is_some(), "About names Studio Ultra");
        for label in ["Join the Ryvont Discord", "Source code on GitHub", "Report an issue", "FilmCraft"] {
            assert!(d.harness.query_by_label_contains(label).is_none(), "About shows no {label}");
        }
    }
    d.snapshot("about");
    d.ok("ui.key", json!({"key": "Escape"}));
    d.frames(3);
    assert!(d.harness.state().dialog.is_none(), "Escape closes About");
    d.ok("engine.execute", json!({"command": "mode.import", "params": {}}));
    d.frames(3);
    assert!(d.ids("import.link.").is_empty(), "the Home screen has no community links");
    d.snapshot("home");
}
