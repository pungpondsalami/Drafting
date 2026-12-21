//! drafting-core — ส่วนของ Drafting ที่ไม่ขึ้นกับ UI toolkit
//! (geometry, คำสั่งแก้ไข, spatial index, DXF/layout, hatch, text)
//!
//! ห้าม import gtk/adw/cairo/pango หรือ Qt ใน crate นี้
//! เพื่อให้ frontend GTK และ QML ใช้ core ตัวเดียวกันได้

pub mod autosave;
pub mod blocks;
pub mod dxf_io;
pub mod engine;
pub mod geom;
pub mod hatch;
pub mod layout;
pub mod linestyle;
pub mod nurbs;
pub mod update;
pub mod print;
pub mod spatial;
pub mod text;
