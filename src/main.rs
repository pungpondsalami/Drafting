/* main.rs
 *
 * Copyright 2026 Supakit Suptorranee
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

mod application;
mod config;
mod window;
mod renderer;
mod preferences;
mod settings;
mod theme;

// core แยกเป็น crate drafting-core แล้ว; re-export ไว้ให้ `crate::engine` ฯลฯ ยังใช้ได้เหมือนเดิม
pub use drafting_core::{blocks, engine, hatch, layout, linestyle, spatial, text};

use self::application::DraftingApplication;
use self::window::DraftingWindow;

use gtk::{gio, glib};
use gtk::prelude::*;

fn main() -> glib::ExitCode {

    #[cfg(windows)]
    {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()));

        if let Some(dir) = exe_dir {
            let fonts_conf = dir.join("fonts.conf");
            if fonts_conf.exists() {
                unsafe {
                    std::env::set_var("FONTCONFIG_FILE", fonts_conf);
                }
            }
        }
    }

    // Load resources
    let res_bytes = include_bytes!(concat!(env!("OUT_DIR"), "/drafting.gresource"));
    let resource = gio::Resource::from_data(&glib::Bytes::from(&res_bytes[..]))
        .expect("Failed to load gresource from data");
    gio::resources_register(&resource);
    // Create a new GtkApplication. The application manages our main loop,
    // application windows, integration with the window manager/compositor, and
    // desktop features such as file opening and single-instance applications.

    // Run the application. This function will block until the application
    // exits. Upon return, we have our exit code to return to the shell. (This
    // is the code you see when you do `echo $?` after running a command in a
    // terminal.
    glib::set_application_name("Drafting");
    let app = DraftingApplication::new("com.pungpondsalami.drafting", &gio::ApplicationFlags::empty());
    app.run()
}

