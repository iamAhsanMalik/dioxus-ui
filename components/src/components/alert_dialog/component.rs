use dioxus::prelude::*;
use dioxus_primitives::AlertDialog;

#[css_module("/src/components/alert_dialog/style.css")]
pub struct Styles;

#[component]
pub fn AlertDialog(props: AlertDialog::RootProps) -> Element {
    rsx! {
        AlertDialog::Root {
            class: Styles::dx_alert_dialog_backdrop,
            id: props.id,
            default_open: props.default_open,
            open: props.open,
            on_open_change: props.on_open_change,
            attributes: props.attributes,
            AlertDialog::Popup {
                class: Styles::dx_alert_dialog.to_string(),
                {props.children}
            }
        }
    }
}

#[component]
pub fn AlertDialogTitle(props: AlertDialog::TitleProps) -> Element {
    rsx! {
        AlertDialog::Title {
            class: Styles::dx_alert_dialog_title,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn AlertDialogDescription(props: AlertDialog::DescriptionProps) -> Element {
    rsx! {
        AlertDialog::Description {
            class: Styles::dx_alert_dialog_description,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn AlertDialogActions(props: AlertDialog::ActionsProps) -> Element {
    rsx! {
        AlertDialog::Actions { class: Styles::dx_alert_dialog_actions, attributes: props.attributes, {props.children} }
    }
}

#[component]
pub fn AlertDialogCancel(props: AlertDialog::CloseProps) -> Element {
    rsx! {
        AlertDialog::Close {
            on_click: props.on_click,
            class: Styles::dx_alert_dialog_cancel,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn AlertDialogAction(props: AlertDialog::ActionProps) -> Element {
    rsx! {
        AlertDialog::Action {
            class: Styles::dx_alert_dialog_action,
            on_click: props.on_click,
            attributes: props.attributes,
            {props.children}
        }
    }
}
