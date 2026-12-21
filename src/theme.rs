//! ธีมของแคนวาส (มืด/สว่าง) + ตัวสลับในเมนู ☰
//! ค่าเริ่มต้นเป็น "มืด" (เหมือนเดิม) บันทึกที่ <config>/drafting/theme
use adw::prelude::*;
use gtk::glib;
use std::cell::Cell;

/// สว่างอยู่ไหม (ผลจริงหลังรวม "ตามระบบ" แล้ว) — เรียกจาก main thread เท่านั้น
pub fn is_light() -> bool {
    LIGHT.with(|l| l.get())
}

thread_local! {
    static LIGHT: Cell<bool> = const { Cell::new(false) };
}

/// อ่านธีมจริงจาก adw::StyleManager มาเก็บ (เรียกตอนตั้งธีมและตอนธีมเปลี่ยนเท่านั้น)
fn refresh() {
    let light = !adw::StyleManager::default().is_dark();
    LIGHT.with(|l| l.set(light));
}

/// ใส่ลงใน scene_rev เพื่อให้ cache วาดใหม่เมื่อสลับธีม
pub fn rev_bit() -> u64 {
    if is_light() { 0x5EED_C0DE } else { 0 }
}

/// ใส่/เอา class `drafting-light` บนหน้าต่าง ให้ CSS ของแถบลอยเปลี่ยนตามธีม
pub fn sync_class(w: &gtk::Widget) {
    if is_light() {
        w.add_css_class("drafting-light");
    } else {
        w.remove_css_class("drafting-light");
    }
}

/// สีเส้น/ตัวอักษรเริ่มต้นของ preview (ขาวบนมืด, ดำบนสว่าง)
pub fn ink() -> f64 {
    if is_light() { 0.0 } else { 1.0 }
}

/// ปรับสีวัตถุให้อ่านออกบนพื้นสว่าง (แสดงผลอย่างเดียว ไม่แก้ค่าในไฟล์)
/// ขาว/เทาอ่อน → ดำ, สีสว่างอื่น (เหลือง ฟ้าอ่อน) → เข้มขึ้น
pub fn adapt(c: (f64, f64, f64), light: bool) -> (f64, f64, f64) {
    if !light {
        return c;
    }
    let (r, g, b) = c;
    if r.min(g).min(b) > 0.85 {
        return (0.0, 0.0, 0.0);
    }
    let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    if lum > 0.45 {
        let k = 0.45 / lum;
        (r * k, g * k, b * k)
    } else {
        c
    }
}

fn path() -> std::path::PathBuf {
    glib::user_config_dir().join("drafting").join("theme")
}

pub fn current() -> String {
    load()
}

/// เปลี่ยนธีมและบันทึก ("system" | "light" | "dark")
pub fn set(key: &str) {
    save(key);
    apply(key);
}

fn load() -> String {
    match std::fs::read_to_string(path()).map(|s| s.trim().to_string()).as_deref() {
        Ok("system") => "system".into(),
        Ok("light") => "light".into(),
        _ => "dark".into(),
    }
}

fn save(v: &str) {
    let p = path();
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(p, v);
}

fn apply(v: &str) {
    adw::StyleManager::default().set_color_scheme(match v {
        "light" => adw::ColorScheme::ForceLight,
        "system" => adw::ColorScheme::Default,
        _ => adw::ColorScheme::ForceDark,
    });
    refresh();
}

thread_local! {
    static INIT: Cell<bool> = const { Cell::new(false) };
}

/// เรียกตอน activate: ตั้งธีมที่บันทึกไว้ และให้แคนวาสวาดใหม่เมื่อธีมเปลี่ยน (รวมถึงเมื่อระบบเปลี่ยน)
pub fn init(app: &adw::Application) {
    if INIT.with(|i| i.replace(true)) {
        return;
    }
    apply(&load());
    let app = app.clone();
    adw::StyleManager::default().connect_dark_notify(move |_| {
        refresh();
        for w in app.windows() {
            if let Ok(w) = w.downcast::<crate::DraftingWindow>() {
                w.theme_changed();
            }
        }
    });
}

fn find_menu_button(w: &gtk::Widget) -> Option<gtk::MenuButton> {
    if let Ok(mb) = w.clone().downcast::<gtk::MenuButton>() {
        if mb.icon_name().as_deref() == Some("open-menu-symbolic") {
            return Some(mb);
        }
    }
    let mut c = w.first_child();
    while let Some(x) = c {
        if let Some(found) = find_menu_button(&x) {
            return Some(found);
        }
        c = x.next_sibling();
    }
    None
}

/// ใส่ตัวสลับ 3 วง (ตามระบบ / สว่าง / มืด) บนสุดของเมนู ☰ (เมนูเดิม: About คงไว้)
pub fn attach_menu(root: &gtk::Widget) {
    let Some(mb) = find_menu_button(root) else { return };
    sync_class(root);

    if let Some(display) = gtk::gdk::Display::default() {
        let css = gtk::CssProvider::new();
        css.load_from_string(
            r#"
            button.drafting-theme {
                min-width: 44px; min-height: 44px; padding: 0;
                border-radius: 50%; border: 2px solid alpha(currentColor, 0.25);
                background-image: none;
            }
            button.drafting-theme.system {
                background-image: linear-gradient(135deg, #ffffff 50%, #242424 50%);
            }
            button.drafting-theme.light { background-color: #ffffff; }
            button.drafting-theme.dark  { background-color: #242424; }
            button.drafting-theme:checked { border-color: @accent_bg_color; }

            /* แถบลอยในโหมดสว่าง */
            window.drafting-light .drafting-floating {
                background-color: alpha(#ffffff, 0.94);
                color: #1c1c1c;
                border: 1px solid alpha(black, 0.12);
                box-shadow: 0 2px 10px alpha(black, 0.18);
                --popover-bg-color: #ffffff;
                --popover-fg-color: rgba(0, 0, 0, 0.8);
                --window-fg-color: rgba(0, 0, 0, 0.8);
                --view-fg-color: rgba(0, 0, 0, 0.8);
            }
            window.drafting-light .drafting-floating label { color: #1c1c1c; }
            window.drafting-light .drafting-floating separator { background: alpha(black, 0.15); }
            window.drafting-light .drafting-floating entry {
                background-color: alpha(black, 0.05);
                color: #1c1c1c;
                border: 1px solid alpha(black, 0.15);
            }
            window.drafting-light .drafting-floating button:not(.drafting-theme) { color: #1c1c1c; }
            window.drafting-light .drafting-floating button:not(.drafting-theme):hover { background-color: alpha(black, 0.08); }
            window.drafting-light .drafting-floating button:not(.drafting-theme):checked { background-color: alpha(black, 0.14); }
            window.drafting-light popover > arrow {
                background-color: #ffffff;
                background-image: none;
                border-color: alpha(black, 0.12);
            }
            window.drafting-light popover > contents {
                background-color: #ffffff;
                color: #1c1c1c;
            }
            window.drafting-light popover modelbutton,
            window.drafting-light popover modelbutton label { color: #1c1c1c; }
            window.drafting-light popover modelbutton:hover { background-color: alpha(black, 0.08); }
            window.drafting-light popover separator { background: alpha(black, 0.12); }
            window.drafting-light .drafting-floating button.suggested-action,
            window.drafting-light .drafting-floating button.suggested-action:checked,
            window.drafting-light .drafting-floating button.suggested-action:hover {
                background-color: @accent_bg_color;
                color: #ffffff;
            }
            window.drafting-light .drafting-floating button.suggested-action label,
            window.drafting-light .drafting-floating button.drafting-apply-array,
            window.drafting-light .drafting-floating button.drafting-apply-array label {
                color: #ffffff;
            }
            window.drafting-light .drafting-floating button.destructive-action,
            window.drafting-light .drafting-floating button.destructive-action label {
                color: #a51d2d;
            }
            window.drafting-light .drafting-floating button.destructive-action,
            window.drafting-light .drafting-floating button.destructive-action:checked {
                background-color: alpha(#e01b24, 0.16);
                background-image: none;
            }
            window.drafting-light .drafting-floating button.destructive-action:hover {
                background-color: alpha(#e01b24, 0.28);
            }
            "#,
        );
        gtk::style_context_add_provider_for_display(
            &display,
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_USER,
        );
    }

    let cur = load();
    let row = gtk::Box::builder()
        .spacing(14)
        .halign(gtk::Align::Center)
        .margin_top(8)
        .margin_bottom(8)
        .build();
    let mut first: Option<gtk::ToggleButton> = None;
    for (key, tip) in [("system", "Follow system"), ("light", "Light"), ("dark", "Dark")] {
        let b = gtk::ToggleButton::builder().tooltip_text(tip).build();
        b.add_css_class("drafting-theme");
        b.add_css_class(key);
        let head = first.clone();
        match head {
            Some(f) => b.set_group(Some(&f)),
            None => first = Some(b.clone()),
        }
        b.set_active(key == cur);
        b.connect_toggled(move |b| {
            if b.is_active() {
                save(key);
                apply(key);
            }
        });
        row.append(&b);
    }

    let item = gtk::gio::MenuItem::new(None, None);
    item.set_attribute_value("custom", Some(&"theme".to_variant()));
    let sec1 = gtk::gio::Menu::new();
    sec1.append_item(&item);
    let sec2 = gtk::gio::Menu::new();
    sec2.append(Some("_Preferences"), Some("app.preferences"));
    sec2.append(Some("_About Drafting"), Some("app.about"));
    let menu = gtk::gio::Menu::new();
    menu.append_section(None, &sec1);
    menu.append_section(None, &sec2);
    let pm = gtk::PopoverMenu::from_model(Some(&menu));
    pm.add_child(&row, "theme");
    mb.set_popover(Some(&pm));
}
