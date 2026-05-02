/// SPDX-FileCopyrightText: 2026 AnmiTaliDev <anmitalidev@nuros.org>
/// SPDX-License-Identifier: GPL-3.0-or-later
use glib::subclass::prelude::*;
use gtk::subclass::prelude::*;
use gtk::CompositeTemplate;
use gtk4 as gtk;

mod imp {
    use super::*;

    #[derive(Debug, Default, CompositeTemplate)]
    #[template(resource = "/org/aether/Math/ui/history-entry.ui")]
    pub struct MathHistoryRow {
        #[template_child]
        pub expression_label: TemplateChild<gtk::Label>,
        #[template_child]
        pub result_label: TemplateChild<gtk::Label>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for MathHistoryRow {
        const NAME: &'static str = "MathHistoryRow";
        type Type = super::MathHistoryRow;
        type ParentType = gtk::ListBoxRow;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for MathHistoryRow {}
    impl WidgetImpl for MathHistoryRow {}
    impl ListBoxRowImpl for MathHistoryRow {}
}

glib::wrapper! {
    pub struct MathHistoryRow(ObjectSubclass<imp::MathHistoryRow>)
        @extends gtk::ListBoxRow, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl MathHistoryRow {
    pub fn new(expression: &str, result: &str) -> Self {
        let obj: Self = glib::Object::builder().build();
        obj.imp().expression_label.set_label(expression);
        obj.imp().result_label.set_label(result);
        obj
    }

    pub fn expression(&self) -> String {
        self.imp().expression_label.label().to_string()
    }
}
