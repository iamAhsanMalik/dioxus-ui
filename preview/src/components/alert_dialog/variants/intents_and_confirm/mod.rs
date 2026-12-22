use dioxus::prelude::*;
use dioxus_components::alert_dialog::*;
use dioxus_components::button::{Button, ButtonVariant};

#[component]
pub fn Demo() -> Element {
    let mut open_confirm = use_signal(|| false);
    let mut open_warn = use_signal(|| false);
    let mut matched = use_signal(|| false);
    let mut loading = use_signal(|| false);

    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 0.65rem;",
            Button { variant: ButtonVariant::Destructive, onclick: move |_| open_confirm.set(true), "Destructive + Confirm Input" }
            Button { variant: ButtonVariant::Outline, onclick: move |_| open_warn.set(true), "Warning + Stacked Actions" }

            AlertDialog {
                open: open_confirm(),
                on_open_change: move |v| {
                    open_confirm.set(v);
                    if !v {
                        matched.set(false);
                        loading.set(false);
                    }
                },
                intent: AlertDialogIntent::Destructive,
                size: AlertDialogSize::Md,
                blur_backdrop: true,
                AlertDialogHeader {
                    AlertDialogTitle { "Delete production site?" }
                    AlertDialogDescription { "Type DELETE below to permanently remove ahsan.selfima.com and its edge cache." }
                }
                AlertDialogConfirmInput {
                    expected: "DELETE".to_string(),
                    label: Some("Confirmation phrase".to_string()),
                    placeholder: Some("Type DELETE".to_string()),
                    on_match_change: Some(Callback::new(move |ok| matched.set(ok))),
                }
                AlertDialogFooter {
                    AlertDialogActions { layout: AlertDialogActionsLayout::End,
                        AlertDialogCancel { "Cancel" }
                        AlertDialogAction {
                            disabled: !matched(),
                            loading: loading(),
                            loading_text: Some("Deleting...".to_string()),
                            on_click: Some(Callback::new(move |_| {
                                loading.set(true);
                                open_confirm.set(false);
                            })),
                            "Delete Permanently"
                        }
                    }
                }
            }

            AlertDialog {
                open: open_warn(),
                on_open_change: move |v| open_warn.set(v),
                intent: AlertDialogIntent::Warning,
                size: AlertDialogSize::Sm,
                AlertDialogHeader {
                    AlertDialogTitle { "Reset to Default Template?" }
                    AlertDialogDescription { "Custom layout overrides will be discarded." }
                }
                AlertDialogFooter {
                    AlertDialogActions { layout: AlertDialogActionsLayout::Stacked,
                        AlertDialogAction { on_click: Some(Callback::new(move |_| open_warn.set(false))), "Reset Template" }
                        AlertDialogCancel { "Keep Custom Design" }
                    }
                }
            }
        }
    }
}
