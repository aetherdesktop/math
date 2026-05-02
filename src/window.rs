// SPDX-FileCopyrightText: 2026 AnmiTaliDev <anmitalidev@nuros.org>
// SPDX-License-Identifier: GPL-3.0-or-later

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::gio;
use gtk::CompositeTemplate;
use gtk4 as gtk;
use libadwaita as adw;
use std::cell::RefCell;

use crate::engine::history::HistoryManager;
use crate::engine::parser::Parser;
use crate::engine::OperationRegistry;
use crate::history_row::MathHistoryRow;

mod imp {
    use super::*;

    #[derive(Debug, Default, CompositeTemplate)]
    #[template(resource = "/org/aether/Math/ui/window.ui")]
    pub struct MathWindow {
        #[template_child]
        pub expression_label: TemplateChild<gtk::Label>,
        #[template_child]
        pub result_label: TemplateChild<gtk::Label>,
        #[template_child]
        pub history_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub history_revealer: TemplateChild<gtk::Revealer>,
        #[template_child]
        pub close_history_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub clear_history_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub history_list: TemplateChild<gtk::ListBox>,
        #[template_child]
        pub toast_overlay: TemplateChild<adw::ToastOverlay>,

        pub registry: OperationRegistry,
        pub history: RefCell<HistoryManager>,
        pub current_expression: RefCell<String>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for MathWindow {
        const NAME: &'static str = "MathWindow";
        type Type = super::MathWindow;
        type ParentType = adw::ApplicationWindow;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            klass.bind_template_callbacks();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for MathWindow {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();

            self.history_button.connect_clicked(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_| {
                    let is_visible = imp.history_revealer.reveals_child();
                    imp.history_revealer.set_reveal_child(!is_visible);
                }
            ));

            self.close_history_button.connect_clicked(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_| {
                    imp.history_revealer.set_reveal_child(false);
                }
            ));

            self.clear_history_button.connect_clicked(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_| {
                    let mut history = imp.history.borrow_mut();
                    if history.clear().is_ok() {
                        while let Some(child) = imp.history_list.first_child() {
                            imp.history_list.remove(&child);
                        }
                    }
                }
            ));

            self.history_list.connect_row_activated(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_, row| {
                    if let Some(history_row) = row.downcast_ref::<MathHistoryRow>() {
                        let expr = history_row.expression();
                        *imp.current_expression.borrow_mut() = expr.clone();
                        imp.expression_label.set_label(&expr);
                        imp.update_preview(&expr);
                        imp.history_revealer.set_reveal_child(false);
                    }
                }
            ));

            let key_controller = gtk::EventControllerKey::new();
            let obj_weak = obj.downgrade();
            key_controller.connect_key_pressed(move |_, key, _, modifier| {
                let Some(obj) = obj_weak.upgrade() else {
                    return glib::Propagation::Proceed;
                };

                let key_val = key.to_unicode();
                match key_val {
                    Some('0'..='9') | Some('.') | Some('+') | Some('-') | Some('(') | Some(')') => {
                        obj.append_char(key_val.unwrap().to_string());
                        glib::Propagation::Stop
                    }
                    Some('*') => {
                        obj.append_char("×".to_string());
                        glib::Propagation::Stop
                    }
                    Some('/') => {
                        obj.append_char("÷".to_string());
                        glib::Propagation::Stop
                    }
                    Some('c') | Some('C') => {
                        if modifier.contains(gtk::gdk::ModifierType::CONTROL_MASK) {
                            obj.copy_result();
                        } else {
                            obj.on_clear_clicked();
                        }
                        glib::Propagation::Stop
                    }
                    Some('h') | Some('H') => {
                        if modifier.contains(gtk::gdk::ModifierType::CONTROL_MASK) {
                            let is_visible = obj.imp().history_revealer.reveals_child();
                            obj.imp().history_revealer.set_reveal_child(!is_visible);
                            glib::Propagation::Stop
                        } else {
                            glib::Propagation::Proceed
                        }
                    }
                    Some('=') => {
                        obj.on_equal_clicked();
                        glib::Propagation::Stop
                    }
                    _ => match key {
                        gtk::gdk::Key::Return | gtk::gdk::Key::KP_Enter => {
                            obj.on_equal_clicked();
                            glib::Propagation::Stop
                        }
                        gtk::gdk::Key::Escape => {
                            obj.on_clear_clicked();
                            glib::Propagation::Stop
                        }
                        gtk::gdk::Key::BackSpace => {
                            obj.backspace();
                            glib::Propagation::Stop
                        }
                        _ => glib::Propagation::Proceed,
                    },
                }
            });
            obj.add_controller(key_controller);

            obj.load_history();
        }
    }

    impl WidgetImpl for MathWindow {}
    impl WindowImpl for MathWindow {}
    impl ApplicationWindowImpl for MathWindow {}
    impl AdwApplicationWindowImpl for MathWindow {}

    #[gtk::template_callbacks]
    impl MathWindow {
        #[template_callback]
        fn on_char_clicked(button: &gtk::Button) {
            let window = button
                .root()
                .and_then(|r| r.downcast::<super::MathWindow>().ok())
                .expect("Button must be in MathWindow");
            if let Some(label) = button.label() {
                window.append_char(label.to_string());
            }
        }

        #[template_callback]
        fn on_clear_clicked(button: &gtk::Button) {
            let window = button
                .root()
                .and_then(|r| r.downcast::<super::MathWindow>().ok())
                .expect("Button must be in MathWindow");
            window.on_clear_clicked();
        }

        #[template_callback]
        fn on_equal_clicked(button: &gtk::Button) {
            let window = button
                .root()
                .and_then(|r| r.downcast::<super::MathWindow>().ok())
                .expect("Button must be in MathWindow");
            window.on_equal_clicked();
        }

        #[template_callback]
        fn on_negate_clicked(button: &gtk::Button) {
            let window = button
                .root()
                .and_then(|r| r.downcast::<super::MathWindow>().ok())
                .expect("Button must be in MathWindow");
            window.toggle_sign();
        }

        pub fn update_preview(&self, expr: &str) {
            if expr.is_empty() {
                self.result_label.set_label("");
                return;
            }
            let parser = Parser::new(&self.registry);
            if let Ok(res) = parser.evaluate(expr) {
                self.result_label.set_label(&res.to_string());
            }
        }
    }
}

glib::wrapper! {
    pub struct MathWindow(ObjectSubclass<imp::MathWindow>)
        @extends adw::ApplicationWindow, gtk::ApplicationWindow, gtk::Window, gtk::Widget,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

impl MathWindow {
    pub fn new(app: &adw::Application) -> Self {
        glib::Object::builder().property("application", app).build()
    }

    pub fn append_char(&self, c: String) {
        let imp = self.imp();
        let mut expr = imp.current_expression.borrow_mut();
        expr.push_str(&c);
        imp.expression_label.set_label(&expr);
        imp.update_preview(&expr);
    }

    pub fn backspace(&self) {
        let imp = self.imp();
        let mut expr = imp.current_expression.borrow_mut();
        if !expr.is_empty() {
            expr.pop();
            imp.expression_label.set_label(&expr);
            imp.update_preview(&expr);
        }
    }

    pub fn toggle_sign(&self) {
        let imp = self.imp();
        let new_expr = {
            let mut expr = imp.current_expression.borrow_mut();
            if expr.is_empty() {
                return;
            }
            if let Some(inner) = expr.strip_prefix("(0-(").and_then(|s| s.strip_suffix("))")) {
                *expr = inner.to_string();
            } else {
                *expr = format!("(0-({}))", &*expr);
            }
            expr.clone()
        };
        imp.expression_label.set_label(&new_expr);
        imp.update_preview(&new_expr);
    }

    pub fn on_clear_clicked(&self) {
        let imp = self.imp();
        let mut expr = imp.current_expression.borrow_mut();
        expr.clear();
        imp.expression_label.set_label("");
        imp.result_label.set_label("");
    }

    pub fn on_equal_clicked(&self) {
        let imp = self.imp();
        let expr = imp.current_expression.borrow().clone();
        if expr.is_empty() {
            return;
        }

        let parser = Parser::new(&imp.registry);
        match parser.evaluate(&expr) {
            Ok(res) => {
                let result_str = res.to_string();
                imp.result_label.set_label(&result_str);
                if let Ok(()) = imp
                    .history
                    .borrow_mut()
                    .add_entry(expr.clone(), result_str.clone())
                {
                    self.add_history_row(&expr, &result_str);
                }
                *imp.current_expression.borrow_mut() = result_str;
                imp.expression_label
                    .set_label(&imp.current_expression.borrow());
            }
            Err(e) => {
                let toast = adw::Toast::new(&format!("{}: {}", gettext("Error"), e));
                imp.toast_overlay.add_toast(toast);
            }
        }
    }

    pub fn copy_result(&self) {
        let imp = self.imp();
        let result = imp.result_label.label();
        if !result.is_empty() {
            let display = gtk::prelude::WidgetExt::display(self);
            let clipboard = display.clipboard();
            clipboard.set_text(&result);

            let toast = adw::Toast::new(&gettext("Result copied to clipboard"));
            imp.toast_overlay.add_toast(toast);
        }
    }

    fn load_history(&self) {
        let imp = self.imp();
        let history = imp.history.borrow();
        for entry in history.entries() {
            self.add_history_row(&entry.expression, &entry.result);
        }
    }

    fn add_history_row(&self, expression: &str, result: &str) {
        let imp = self.imp();
        let row = MathHistoryRow::new(expression, result);
        imp.history_list.prepend(&row);
    }
}
