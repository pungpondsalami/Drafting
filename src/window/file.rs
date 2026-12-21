//! เปิด/บันทึก DXF, autosave และกู้ไฟล์, ยืนยันก่อนปิด
use super::*;

impl DraftingWindow {
    /// เซฟสำรองแท็บที่มีงานค้าง (เขียนไฟล์แยก ไม่แตะไฟล์จริง) เรียกตามช่วงเวลาใน settings
    pub(super) fn autosave_tick(&self) {
        let imp = self.imp();
        let dir = autosave_dir();
        let pages: Vec<adw::TabPage> = imp.pages.borrow().keys().cloned().collect();
        for page in pages {
            let job = {
                let pages = imp.pages.borrow();
                let Some(d_ref) = pages.get(&page) else { continue };
                let d = d_ref.borrow();
                if !d.dirty {
                    None
                } else {
                    let key = (
                        d.history.len(),
                        d.undo_stack.len(),
                        d.id_counter,
                        d.sel_rev.wrapping_add(d.layout_rev.wrapping_mul(1_000_003)),
                    );
                    if imp.autosave_keys.borrow().get(&page) == Some(&key) {
                        None // ไม่มีอะไรเปลี่ยนตั้งแต่รอบที่แล้ว
                    } else {
                        match engine_to_dxf_bytes(&d) {
                            Ok(b) => Some((b, key, d.file_path.clone())),
                            Err(e) => {
                                eprintln!("Autosave failed: {}", e);
                                None
                            }
                        }
                    }
                }
            };
            let Some((bytes, key, orig)) = job else { continue };
            let id = {
                let mut ids = imp.autosave_ids.borrow_mut();
                let n = ids.len();
                ids.entry(page.clone()).or_insert_with(|| new_autosave_id(n)).clone()
            };
            let meta = format!(
                "{}\n{}\n",
                page.title(),
                orig.map(|p| p.to_string_lossy().to_string()).unwrap_or_default()
            );
            let res = std::fs::create_dir_all(&dir)
                .and_then(|_| write_atomic(&dir.join(format!("{id}.meta")), meta.as_bytes()))
                .and_then(|_| write_atomic(&dir.join(format!("{id}.dxf")), &bytes));
            match res {
                Ok(()) => {
                    imp.autosave_keys.borrow_mut().insert(page, key);
                }
                Err(e) => eprintln!("Autosave failed: {}", e),
            }
        }
    }

    pub(super) fn start_autosave(&self) {
        let elapsed = std::rc::Rc::new(std::cell::Cell::new(0u32));
        glib::timeout_add_seconds_local(
            AUTOSAVE_POLL,
            glib::clone!(
                #[weak(rename_to = obj)]
                self,
                #[upgrade_or]
                glib::ControlFlow::Break,
                move || {
                    let st = crate::settings::get();
                    if !st.autosave {
                        elapsed.set(0);
                    } else {
                        elapsed.set(elapsed.get() + AUTOSAVE_POLL);
                        if elapsed.get() >= st.autosave_secs {
                            elapsed.set(0);
                            obj.autosave_tick();
                        }
                    }
                    glib::ControlFlow::Continue
                }
            ),
        );
    }

    /// ลบไฟล์สำรองของแท็บนี้ (เซฟแล้ว หรือทิ้งงานแล้ว)
    pub(super) fn forget_autosave(&self, page: &adw::TabPage) {
        let imp = self.imp();
        imp.autosave_keys.borrow_mut().remove(page);
        if let Some(id) = imp.autosave_ids.borrow_mut().remove(page) {
            remove_backup(&id);
        }
    }

    pub(super) fn forget_all_autosave(&self) {
        let imp = self.imp();
        imp.autosave_keys.borrow_mut().clear();
        for (_, id) in imp.autosave_ids.borrow_mut().drain() {
            remove_backup(&id);
        }
    }

    /// ตอนเปิดแอป: ถ้ามีไฟล์สำรองค้างจากครั้งก่อน (แอปปิดผิดปกติ) ถามว่าจะกู้คืนไหม
    pub(super) fn check_recovery(&self) {
        let dir = autosave_dir();
        let mut items: Vec<PathBuf> = std::fs::read_dir(&dir)
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .map(|e| e.path())
                    .filter(|p| p.extension().is_some_and(|x| x == "dxf"))
                    .collect()
            })
            .unwrap_or_default();
        items.sort();
        if items.is_empty() {
            return;
        }
        let n = items.len();
        let dialog = adw::AlertDialog::new(
            Some("Recover unsaved work?"),
            Some(&format!(
                "Drafting didn't close normally last time. {} drawing{} backed up automatically.",
                n,
                if n == 1 { " was" } else { "s were" }
            )),
        );
        dialog.add_responses(&[
            ("later", "_Ask Later"),
            ("discard", "_Discard"),
            ("recover", "_Recover"),
        ]);
        dialog.set_response_appearance("discard", adw::ResponseAppearance::Destructive);
        dialog.set_response_appearance("recover", adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some("recover"));
        dialog.set_close_response("later");
        dialog.connect_response(
            None,
            glib::clone!(
                #[weak(rename_to = obj)]
                self,
                move |_, response| match response {
                    "recover" => {
                        for p in &items {
                            let (title, orig) = read_backup_meta(p);
                            obj.open_path_as(p.clone(), Some((title, orig)));
                        }
                    }
                    "discard" => {
                        for p in &items {
                            if let Some(stem) = p.file_stem() {
                                remove_backup(&stem.to_string_lossy());
                            }
                        }
                    }
                    _ => {}
                }
            ),
        );
        dialog.present(Some(self));
    }

    // ---------------- Print ----------------

    pub fn save_action(&self) {
        if let Some(page) = self.imp().tab_view.selected_page() {
            self.save_page(&page, |_| {});
        }
    }

    pub fn save_as_action(&self) {
        if let Some(page) = self.imp().tab_view.selected_page() {
            self.save_page_as(&page, |_| {});
        }
    }

    pub fn save_page(&self, page: &adw::TabPage, on_done: impl Fn(bool) + 'static) {
        let path = self
            .imp()
            .pages
            .borrow()
            .get(page)
            .and_then(|d| d.borrow().file_path.clone());
        match path {
            Some(p) => self.write_page_guarded(page, p, std::rc::Rc::new(on_done)),
            None => self.save_page_as(page, on_done),
        }
    }

    pub fn save_page_as(&self, page: &adw::TabPage, on_done: impl Fn(bool) + 'static) {
        let (_, filters, dxf_filter) = dxf_filters();
        let current = self
            .imp()
            .pages
            .borrow()
            .get(page)
            .and_then(|d| d.borrow().file_path.clone());

        let dialog = gtk::FileDialog::builder()
            .title("Save Drawing")
            .accept_label("_Save")
            .filters(&filters)
            .default_filter(&dxf_filter)
            .build();
        match current {
            Some(p) => dialog.set_initial_file(Some(&gio::File::for_path(p))),
            None => dialog.set_initial_name(Some("drawing.dxf")),
        }

        dialog.save(
            Some(self),
            gio::Cancellable::NONE,
            glib::clone!(
                #[weak(rename_to = obj)]
                self,
                #[weak]
                page,
                move |res| match res {
                    Ok(file) => match file.path() {
                        Some(p) => obj.write_page_guarded(&page, p, std::rc::Rc::new(on_done)),
                        None => on_done(false),
                    },
                    Err(_) => on_done(false),
                }
            ),
        );
    }

    pub(super) fn write_page_guarded(
        &self,
        page: &adw::TabPage,
        path: PathBuf,
        on_done: std::rc::Rc<dyn Fn(bool)>,
    ) {
        let (skipped, same) = {
            let pages = self.imp().pages.borrow();
            match pages.get(page) {
                Some(d) => {
                    let d = d.borrow();
                    (d.skipped, d.file_path.as_deref() == Some(path.as_path()))
                }
                None => (0, false),
            }
        };

        if skipped == 0 || !same {
            on_done(self.write_page_to(page, path));
            return;
        }

        let dialog = adw::AlertDialog::new(
            Some("Overwrite and lose objects?"),
            Some(&format!(
                "{} objects in this file aren't supported yet and won't be saved. \
                 Saving over it will delete them from the file.\n\n\
                 Use Save As (Ctrl+Shift+S) to keep the original.",
                skipped
            )),
        );
        dialog.add_responses(&[
            ("cancel", "_Cancel"),
            ("saveas", "Save _As…"),
            ("overwrite", "_Overwrite"),
        ]);
        dialog.set_response_appearance("overwrite", adw::ResponseAppearance::Destructive);
        dialog.set_default_response(Some("saveas"));
        dialog.set_close_response("cancel");

        dialog.connect_response(
            None,
            glib::clone!(
                #[weak(rename_to = obj)]
                self,
                #[weak]
                page,
                move |_, response| match response {
                    "overwrite" => on_done(obj.write_page_to(&page, path.clone())),
                    "saveas" => {
                        let cb = on_done.clone();
                        obj.save_page_as(&page, move |ok| cb(ok));
                    }
                    _ => on_done(false),
                }
            ),
        );
        dialog.present(Some(self));
    }

    pub(super) fn write_page_to(&self, page: &adw::TabPage, mut path: PathBuf) -> bool {
        if path.extension().is_none() {
            path.set_extension("dxf");
        }
        let pages = self.imp().pages.borrow();
        let Some(d_ref) = pages.get(page) else { return false };

        let bytes = match engine_to_dxf_bytes(&d_ref.borrow()) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("Error generating DXF: {}", e);
                self.show_error("Can't save file", &format!("Could not generate the DXF.\n\n{e}"));
                return false;
            }
        };
        if let Err(e) = write_file_atomic(&path, &bytes) {
            eprintln!("Error writing {:?}: {}", path, e);
            self.show_error("Can't save file", &format!("{}\n\n{}", path.display(), e));
            return false;
        }

        let mut d = d_ref.borrow_mut();
        d.dirty = false;
        self.forget_autosave(page);
        if let Some(name) = path.file_name() {
            page.set_title(&name.to_string_lossy());
        }

        if d.file_path.as_deref() != Some(path.as_path()) {
            d.skipped = 0; // เซฟเป็นไฟล์ใหม่แล้ว ไม่ต้องเตือนซ้ำ
        }

        d.file_path = Some(path);
        true
    }

    pub fn show_open_dialog(&self) {
        let (_, filters, dxf_filter) = open_filters();
        let dialog = gtk::FileDialog::builder()
            .title("Open Drawing")
            .accept_label("_Open")
            .filters(&filters)
            .default_filter(&dxf_filter)
            .build();

        dialog.open(
            Some(self),
            gio::Cancellable::NONE,
            glib::clone!(
                #[weak(rename_to = obj)]
                self,
                move |res| {
                    if let Ok(file) = res {
                        if let Some(path) = file.path() {
                            obj.open_path(path);
                        }
                    }
                }
            ),
        );
    }

    pub fn open_path(&self, path: PathBuf) {
        self.open_path_as(path, None);
    }

    /// restore = Some((ชื่อแท็บ, path ไฟล์จริง)) เมื่อเปิดจากไฟล์สำรอง (แท็บจะถือว่ามีงานค้าง)
    pub(super) fn open_path_as(&self, path: PathBuf, restore: Option<(String, Option<PathBuf>)>) {
        let obj = self.clone();
        glib::spawn_future_local(async move {
            let title = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "Untitled".to_string());
            let title = restore.as_ref().map(|r| r.0.clone()).unwrap_or(title);

            let p = path.clone();
            let result = gio::spawn_blocking(move || {
                let is_dwg = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("dwg"));
                let doc = if is_dwg {
                    acadrust::DwgReader::from_file(&p).and_then(|mut r| r.read())
                } else {
                    acadrust::DxfReader::from_file(&p).and_then(|r| r.read())
                };
                doc.map(|d| dxf_to_elements(&d)).map_err(|e| e.to_string())
            })
            .await;

            let imported = match result {
                Ok(Ok(v)) => v,
                Ok(Err(e)) => {
                    eprintln!("Error opening {:?}: {}", path, e);
                    let extra = quarantine_backup(&path, restore.is_some());
                    obj.show_error("Can't open file", &format!("{}\n\n{}{}", title, e, extra));
                    return;
                }
                Err(_) => {
                    let extra = quarantine_backup(&path, restore.is_some());
                    obj.show_error(
                        "Can't open file",
                        &format!("{}\n\nThe DXF reader failed on this file.{}", title, extra),
                    );
                    return;
                }
            };
            let skipped = imported.skipped;

            obj.create_new_tab(&title);
            let Some(page) = obj.imp().tab_view.selected_page() else { return };
            {
                let pages = obj.imp().pages.borrow();
                let Some(d_ref) = pages.get(&page) else { return };
                let mut d = d_ref.borrow_mut();
                d.layers = imported.layers;
                d.current_layer = 0;
                for (data, layer, color, style) in imported.items {
                    d.push_imported(data, layer, color, style);
                }
                let is_dwg = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("dwg"));
                d.file_path = if is_dwg { None } else { Some(path.clone()) };
                d.dirty = false;
                d.skipped = skipped;
                d.layouts = imported.layouts;
                d.blocks = imported.blocks;
        if let Some(s) = imported.dim_style {
            d.dim_style = s;
        }
                if let Some((_, orig)) = &restore {
                    // กู้คืนแล้ว: ยังไม่เซฟลงไฟล์จริง → ถือว่ามีงานค้าง และใช้ไฟล์สำรองเดิมต่อ
                    d.file_path = orig.clone();
                    d.dirty = true;
                    if let Some(stem) = path.file_stem() {
                        obj.imp()
                            .autosave_ids
                            .borrow_mut()
                            .insert(page.clone(), stem.to_string_lossy().to_string());
                    }
                }
            }
            obj.refresh_layers();
            obj.open_layout_tabs(&page);

            if skipped > 0 {
                eprintln!("Skipped {} unsupported entities", skipped);
            }

            glib::timeout_add_local_once(
                std::time::Duration::from_millis(100),
                glib::clone!(
                    #[weak]
                    obj,
                    #[weak]
                    page,
                    move || {
                        let pages = obj.imp().pages.borrow();
                        if let Some(d_ref) = pages.get(&page) {
                            let (w, h) = (page.child().width() as f64, page.child().height() as f64);
                            d_ref.borrow_mut().zoom_to_fit(w, h);
                        }
                        page.child().queue_draw();
                    }
                ),
            );
        });
    }

    pub(super) fn confirm_close_page(&self, page: &adw::TabPage) {
        let dialog = adw::AlertDialog::new(
            Some("Save changes?"),
            Some(&format!("“{}” has unsaved changes.", page.title())),
        );
        dialog.add_responses(&[("cancel", "_Cancel"), ("discard", "_Discard"), ("save", "_Save")]);
        dialog.set_response_appearance("discard", adw::ResponseAppearance::Destructive);
        dialog.set_response_appearance("save", adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some("save"));
        dialog.set_close_response("cancel");

        dialog.connect_response(
            None,
            glib::clone!(
                #[weak(rename_to = obj)]
                self,
                #[weak]
                page,
                move |_, response| {
                    let view = obj.imp().tab_view.clone();
                    match response {
                        "save" => {
                            let (obj2, view2, page2) = (obj.clone(), view.clone(), page.clone());
                            obj.save_page(&page, move |ok| {
                                if ok {
                                    obj2.imp().pages.borrow_mut().remove(&page2);
                                }
                                view2.close_page_finish(&page2, ok);
                            });
                        }
                        "discard" => {
                            obj.forget_autosave(&page);
                            obj.imp().pages.borrow_mut().remove(&page);
                            view.close_page_finish(&page, true);
                        }
                        _ => view.close_page_finish(&page, false),
                    }
                }
            ),
        );
        dialog.present(Some(self));
    }

    pub(super) fn confirm_quit(&self) {
        let dialog = adw::AlertDialog::new(
            Some("Discard unsaved changes?"),
            Some("Some drawings have unsaved changes that will be lost."),
        );
        dialog.add_responses(&[("cancel", "_Cancel"), ("discard", "_Discard and Quit")]);
        dialog.set_response_appearance("discard", adw::ResponseAppearance::Destructive);
        dialog.set_close_response("cancel");
        dialog.connect_response(
            None,
            glib::clone!(
                #[weak(rename_to = obj)]
                self,
                move |_, response| {
                    if response == "discard" {
                        obj.forget_all_autosave();
                        obj.imp().force_close.set(true);
                        obj.close();
                    }
                }
            ),
        );
        dialog.present(Some(self));
    }
}

/// timer ตรวจทุก 5 วินาที; ช่วงเวลาจริง/เปิดปิดอ่านจาก settings (เปลี่ยนแล้วมีผลทันที)
const AUTOSAVE_POLL: u32 = 5;

pub(super) fn autosave_dir() -> PathBuf {
    glib::user_data_dir().join("drafting").join("autosave")
}

pub(super) fn remove_backup(id: &str) {
    drafting_core::autosave::remove_backup(&autosave_dir(), id)
}

pub(super) fn dxf_filters() -> (gtk::FileFilter, gio::ListStore, gtk::FileFilter) {
    let f = gtk::FileFilter::new();
    f.set_name(Some("DXF Drawing (*.dxf)"));
    f.add_pattern("*.dxf");
    f.add_pattern("*.DXF");
    let list = gio::ListStore::new::<gtk::FileFilter>();
    list.append(&f);
    (f.clone(), list, f)
}

/// filter ของ dialog เปิดไฟล์: DXF และ DWG (เซฟยังเป็น DXF อย่างเดียว)
pub(super) fn open_filters() -> (gtk::FileFilter, gio::ListStore, gtk::FileFilter) {
    let all = gtk::FileFilter::new();
    all.set_name(Some("DXF and DWG drawings"));
    for p in ["*.dxf", "*.DXF", "*.dwg", "*.DWG"] {
        all.add_pattern(p);
    }
    let (dxf, _, _) = dxf_filters();
    let dwg = gtk::FileFilter::new();
    dwg.set_name(Some("DWG Drawing (*.dwg)"));
    dwg.add_pattern("*.dwg");
    dwg.add_pattern("*.DWG");
    let list = gio::ListStore::new::<gtk::FileFilter>();
    list.append(&all);
    list.append(&dxf);
    list.append(&dwg);
    (all.clone(), list, all)
}

/// เขียนไปไฟล์ชั่วคราวข้างๆ แล้ว rename ทับ: ไฟล์เดิมไม่เสียถ้าดิสก์เต็มหรือดับกลางทาง
/// ถ้าสร้างไฟล์ข้างๆ ไม่ได้ (เช่น ไฟล์จาก portal ของ Flatpak) → เขียนตรงเหมือนเดิม
fn write_file_atomic(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".drafting-tmp");
    let tmp = path.with_file_name(name);
    let attempt = (|| {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, path)
    })();
    if attempt.is_ok() {
        return Ok(());
    }
    let _ = std::fs::remove_file(&tmp);
    std::fs::write(path, bytes)
}


/// ไฟล์สำรองที่เปิดไม่ได้: ย้ายเป็น .dxf.bad (เก็บไว้ ไม่ลบ) ไม่ให้ถามกู้คืนซ้ำทุกครั้งที่เปิดแอป
fn quarantine_backup(path: &std::path::Path, is_backup: bool) -> String {
    if !is_backup {
        return String::new();
    }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".bad");
    let bad = path.with_file_name(name);
    match std::fs::rename(path, &bad) {
        Ok(()) => format!("\n\nThe damaged backup was kept as:\n{}", bad.display()),
        Err(_) => String::new(),
    }
}
