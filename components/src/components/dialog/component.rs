use dioxus::prelude::*;
use dioxus_primitives::Dialog;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/dialog/style.css")]
pub struct Styles;

#[derive(Props, Clone, PartialEq)]
pub struct DialogProps {
    #[props(default)]
    pub id: ReadSignal<Option<String>>,

    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub is_modal: ReadSignal<bool>,

    #[props(default)]
    pub open: ReadSignal<Option<bool>>,

    #[props(default)]
    pub default_open: bool,

    #[props(default)]
    pub on_open_change: Callback<bool>,

    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    pub children: Element,
}

#[component]
pub fn Dialog(props: DialogProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_dialog,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Dialog::Root {
            modal: props.is_modal,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            Dialog::Backdrop {
                class: Styles::dx_dialog_backdrop,
                id: props.id,
                Dialog::Popup {
                    class: None,
                    attributes: merged,
                    {props.children}
                }
            }
        }
    }
}

#[component]
pub fn DialogTitle(props: Dialog::TitleProps) -> Element {
    let base = attributes!(h2 {
        class: Styles::dx_dialog_title,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Dialog::Title {
            id: props.id,
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn DialogDescription(props: Dialog::DescriptionProps) -> Element {
    let base = attributes!(p {
        class: Styles::dx_dialog_description,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Dialog::Description {
            id: props.id,
            attributes: merged,
            {props.children}
        }
    }
}
