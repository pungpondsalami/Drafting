//! หน้า Preferences (☰ → Preferences หรือ Ctrl+,) และการตรวจอัปเดตจาก GitHub Releases
//! การตรวจอัปเดตแค่ดูว่ามีเวอร์ชันใหม่ไหมแล้วแจ้งพร้อมลิงก์ ไม่ดาวน์โหลด/ติดตั้งให้
//! (Flatpak/Snap อัปเดตผ่านตัวจัดการแพ็กเกจของมันเอง)
use adw::prelude::*;
use gtk::{gio, glib};

use crate::config::VERSION;
use crate::settings::{self, AUTOSAVE_CHOICES};

const RELEASES_API: &str = "https://api.github.com/repos/pungpondsalami/Drafting/releases/latest";
const RELEASES_PAGE: &str = "https://github.com/pungpondsalami/Drafting/releases";
/// ตรวจอัตโนมัติตอนเปิดโปรแกรมอย่างมากวันละครั้ง
const CHECK_INTERVAL_SECS: i64 = 24 * 3600;

fn switch_row(title: &str, subtitle: &str, active: bool, on: impl Fn(bool) + 'static) -> adw::SwitchRow {
    let row = adw::SwitchRow::builder().title(title).active(active).build();
    if !subtitle.is_empty() {
        row.set_subtitle(subtitle);
    }
    row.connect_active_notify(move |r| on(r.is_active()));
    row
}

fn secs_label(s: u32) -> String {
    if s < 60 { format!("{s} seconds") } else if s == 60 { "1 minute".into() } else { format!("{} minutes", s / 60) }
}

pub fn present(parent: &gtk::Window) {
    let st = settings::get();
    let dialog = adw::PreferencesDialog::builder().title("Preferences").build();
    let page = adw::PreferencesPage::new();

    // ---------- Appearance ----------
    let g = adw::PreferencesGroup::builder().title("Appearance").build();
    let themes = ["system", "light", "dark"];
    let combo = adw::ComboRow::builder()
        .title("Theme")
        .model(&gtk::StringList::new(&["Follow system", "Light", "Dark"]))
        .build();
    let cur = crate::theme::current();
    combo.set_selected(themes.iter().position(|t| *t == cur).unwrap_or(2) as u32);
    combo.connect_selected_notify(move |c| {
        if let Some(t) = themes.get(c.selected() as usize) {
            crate::theme::set(t);
        }
    });
    g.add(&combo);
    g.add(&switch_row(
        "Layout backdrop",
        "Blurred drawing behind the sheet in Layout view",
        st.layout_backdrop,
        |v| {
            settings::update(|s| s.layout_backdrop = v);
        },
    ));
    page.add(&g);

    // ---------- Autosave ----------
    let g = adw::PreferencesGroup::builder()
        .title("Autosave")
        .description("Recovery copies are written separately; your files are not touched")
        .build();
    let interval = adw::ComboRow::builder().title("Interval").sensitive(st.autosave).build();
    let labels: Vec<String> = AUTOSAVE_CHOICES.iter().map(|s| secs_label(*s)).collect();
    let refs: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
    interval.set_model(Some(&gtk::StringList::new(&refs)));
    interval.set_selected(AUTOSAVE_CHOICES.iter().position(|s| *s == st.autosave_secs).unwrap_or(3) as u32);
    interval.connect_selected_notify(|c| {
        if let Some(v) = AUTOSAVE_CHOICES.get(c.selected() as usize) {
            let v = *v;
            settings::update(|s| s.autosave_secs = v);
        }
    });
    let iv = interval.clone();
    g.add(&switch_row("Enable autosave", "", st.autosave, move |v| {
        settings::update(|s| s.autosave = v);
        iv.set_sensitive(v);
    }));
    g.add(&interval);
    page.add(&g);

    // ---------- Snap defaults ----------
    let g = adw::PreferencesGroup::builder()
        .title("Snap on startup")
        .description("Applied the next time Drafting starts")
        .build();
    g.add(&switch_row("Snap enabled", "", st.snap_on, |v| {
        settings::update(|s| s.snap_on = v);
    }));
    type Setter = fn(&mut settings::Settings, bool);
    let modes: [(&str, bool, Setter); 8] = [
        ("Endpoint", st.snap_endpoint, |s, v| s.snap_endpoint = v),
        ("Midpoint", st.snap_midpoint, |s, v| s.snap_midpoint = v),
        ("Center", st.snap_center, |s, v| s.snap_center = v),
        ("Quadrant", st.snap_quadrant, |s, v| s.snap_quadrant = v),
        ("Intersection", st.snap_intersection, |s, v| s.snap_intersection = v),
        ("Perpendicular", st.snap_perp, |s, v| s.snap_perp = v),
        ("Tangent", st.snap_tangent, |s, v| s.snap_tangent = v),
        ("Nearest", st.snap_nearest, |s, v| s.snap_nearest = v),
    ];
    let exp = adw::ExpanderRow::builder().title("Object snap modes").build();
    for (name, on, set) in modes {
        exp.add_row(&switch_row(name, "", on, move |v| {
            settings::update(|s| set(s, v));
        }));
    }
    g.add(&exp);
    page.add(&g);

    // ---------- Updates ----------
    let g = adw::PreferencesGroup::builder()
        .title("Updates")
        .description(format!("Version {VERSION}. Installing updates is done by your package manager (Software, Bazaar, …)"))
        .build();
    g.add(&switch_row("Check on startup", "At most once a day, via GitHub Releases", st.check_updates, |v| {
        settings::update(|s| s.check_updates = v);
    }));
    let row = adw::ActionRow::builder().title("Check for updates").build();
    let btn = gtk::Button::builder().label("Check now").valign(gtk::Align::Center).build();
    row.add_suffix(&btn);
    row.set_activatable_widget(Some(&btn));
    let parent_w = parent.clone();
    btn.connect_clicked(glib::clone!(
        #[weak]
        row,
        move |b| {
            b.set_sensitive(false);
            row.set_subtitle("Checking…");
            let b = b.clone();
            let row = row.clone();
            let parent = parent_w.clone();
            glib::spawn_future_local(async move {
                let res = check().await;
                b.set_sensitive(true);
                row.set_subtitle("");
                report(&parent, res, true);
            });
        }
    ));
    g.add(&row);
    page.add(&g);

    dialog.add(&page);
    dialog.present(Some(parent));
}

enum Outcome {
    Newer { tag: String, url: String },
    UpToDate,
}

/// ถามข้อมูล release ล่าสุดจาก GitHub (บล็อกในเธรดแยก)
async fn check() -> Result<Outcome, String> {
    let res = gio::spawn_blocking(|| -> Result<String, String> {
        let r = ureq::get(RELEASES_API)
            .set("User-Agent", concat!("Drafting/", env!("CARGO_PKG_VERSION")))
            .set("Accept", "application/vnd.github+json")
            .timeout(std::time::Duration::from_secs(8))
            .call();
        match r {
            Ok(r) => r.into_string().map_err(|e| e.to_string()),
            Err(ureq::Error::Status(404, _)) => Err("No releases published yet".into()),
            Err(ureq::Error::Status(c, _)) => Err(format!("GitHub returned HTTP {c}")),
            Err(e) => Err(format!("Could not reach GitHub ({e})")),
        }
    })
    .await
    .map_err(|_| "Update check failed".to_string())??;
    let rel = drafting_core::update::parse_release(&res).ok_or("Unexpected reply from GitHub")?;
    if drafting_core::update::is_newer(VERSION, &rel.tag) {
        let url = if rel.url.starts_with("https://github.com/") { rel.url } else { RELEASES_PAGE.into() };
        Ok(Outcome::Newer { tag: rel.tag, url })
    } else {
        Ok(Outcome::UpToDate)
    }
}

/// manual = ผู้ใช้กดตรวจเอง (แจ้งทุกผลลัพธ์); ตรวจอัตโนมัติแจ้งเฉพาะเมื่อมีเวอร์ชันใหม่
fn report(parent: &gtk::Window, res: Result<Outcome, String>, manual: bool) {
    let dlg = adw::AlertDialog::builder().build();
    match res {
        Ok(Outcome::Newer { tag, url }) => {
            dlg.set_heading(Some("Update available"));
            dlg.set_body(&format!("Drafting {tag} is available (you have {VERSION}). Update through the app store or package manager you installed from, or download it from GitHub."));
            dlg.add_response("close", "Later");
            dlg.add_response("open", "Open release page");
            dlg.set_response_appearance("open", adw::ResponseAppearance::Suggested);
            dlg.connect_response(None, move |_, r| {
                if r == "open" {
                    gtk::UriLauncher::new(&url).launch(gtk::Window::NONE, gio::Cancellable::NONE, |_| {});
                }
            });
        }
        Ok(Outcome::UpToDate) if manual => {
            dlg.set_heading(Some("You're up to date"));
            dlg.set_body(&format!("Drafting {VERSION} is the latest release."));
            dlg.add_response("close", "OK");
        }
        Err(e) if manual => {
            dlg.set_heading(Some("Couldn't check for updates"));
            dlg.set_body(&e);
            dlg.add_response("close", "OK");
        }
        _ => return,
    }
    dlg.present(Some(parent));
}

/// เรียกตอนเปิดหน้าต่าง: ตรวจเงียบ ๆ ถ้าเปิดไว้และเกินหนึ่งวันแล้ว
pub fn startup_update_check(parent: &gtk::Window) {
    let st = settings::get();
    let now = glib::real_time() / 1_000_000;
    if !st.check_updates || now - st.last_update_check < CHECK_INTERVAL_SECS {
        return;
    }
    let parent = parent.clone();
    glib::spawn_future_local(async move {
        let res = check().await;
        if res.is_ok() {
            settings::update(|s| s.last_update_check = now);
        }
        report(&parent, res, false);
    });
}
