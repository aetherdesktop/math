// SPDX-FileCopyrightText: 2026 AnmiTaliDev <anmitalidev@nuros.org>
// SPDX-License-Identifier: GPL-3.0-or-later

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::gio;
use gtk4 as gtk;
use libadwaita as adw;

use crate::config;
use crate::window::MathWindow;

mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct MathApplication;

    #[glib::object_subclass]
    impl ObjectSubclass for MathApplication {
        const NAME: &'static str = "MathApplication";
        type Type = super::MathApplication;
        type ParentType = adw::Application;
    }

    impl ObjectImpl for MathApplication {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();
            obj.setup_actions();
        }
    }

    impl ApplicationImpl for MathApplication {
        fn startup(&self) {
            self.parent_startup();
            let css_provider = gtk::CssProvider::new();
            css_provider.load_from_resource("/org/aether/Math/style.css");
            if let Some(display) = gtk::gdk::Display::default() {
                gtk::style_context_add_provider_for_display(
                    &display,
                    &css_provider,
                    600,
                );
            }
        }

        fn activate(&self) {
            let app = self.obj();
            if let Some(window) = app.active_window() {
                window.present();
                return;
            }
            let window = MathWindow::new(app.upcast_ref::<adw::Application>());
            window.present();
        }
    }

    impl GtkApplicationImpl for MathApplication {}
    impl AdwApplicationImpl for MathApplication {}
}

glib::wrapper! {
    pub struct MathApplication(ObjectSubclass<imp::MathApplication>)
        @extends gio::Application, gtk::Application, adw::Application,
        @implements gio::ActionGroup, gio::ActionMap;
}

impl MathApplication {
    pub fn new() -> Self {
        glib::Object::builder()
            .property("application-id", config::APP_ID)
            .property("resource-base-path", "/org/aether/Math")
            .property("flags", gio::ApplicationFlags::default())
            .build()
    }

    fn setup_actions(&self) {
        let about_action = gio::SimpleAction::new("about", None);
        about_action.connect_activate(glib::clone!(
            #[weak(rename_to = app)]
            self,
            move |_, _| {
                app.show_about();
            }
        ));
        self.add_action(&about_action);

        let quit_action = gio::SimpleAction::new("quit", None);
        quit_action.connect_activate(glib::clone!(
            #[weak(rename_to = app)]
            self,
            move |_, _| {
                app.quit();
            }
        ));
        self.add_action(&quit_action);
        self.set_accels_for_action("app.quit", &["<Control>q"]);
    }

    fn show_about(&self) {
        let window = self.active_window().unwrap();
        let about = adw::AboutWindow::builder()
            .transient_for(&window)
            .application_name(gettext(config::APP_NAME))
            .application_icon(config::APP_ID)
            .developer_name("AnmiTaliDev")
            .version(config::VERSION)
            .license_type(gtk::License::Gpl30)
            .website("https://github.com/aetherdesktop/math")
            .issue_url("https://github.com/aetherdesktop/math/issues")
            .build();
        about.present();
    }
}
