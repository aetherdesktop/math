// SPDX-FileCopyrightText: 2026 AnmiTaliDev <anmitalidev@nuros.org>
// SPDX-License-Identifier: GPL-3.0-or-later

mod app;
mod config;
mod engine;
mod error;
mod history_row;
mod window;

use adw::prelude::*;
use gtk::gio;
use gtk4 as gtk;
use libadwaita as adw;
use std::fs;

fn main() -> glib::ExitCode {
    gio::resources_register_include!("math.gresource").expect("Failed to register resources.");

    setup_i18n();

    let app = app::MathApplication::new();
    app.run()
}

fn setup_i18n() {
    let locale_dir = glib::user_data_dir().join("locale");

    if let Ok(langs) = gio::resources_enumerate_children(
        "/org/aether/Math/locale",
        gio::ResourceLookupFlags::NONE,
    ) {
        for lang in langs {
            let lang = lang.trim_end_matches('/');
            let resource_path = format!("/org/aether/Math/locale/{lang}/LC_MESSAGES/math.mo");
            if let Ok(data) = gio::resources_lookup_data(
                &resource_path,
                gio::ResourceLookupFlags::NONE,
            ) {
                let mo_dir = locale_dir.join(lang).join("LC_MESSAGES");
                fs::create_dir_all(&mo_dir).ok();
                fs::write(mo_dir.join("math.mo"), data).ok();
            }
        }
    }

    gettextrs::setlocale(gettextrs::LocaleCategory::LcAll, "");
    gettextrs::bindtextdomain("math", locale_dir.to_str().unwrap()).ok();
    gettextrs::bindtextdomain("math", "/usr/share/locale").ok();
    gettextrs::textdomain("math").ok();
}
