use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::toast::{
    use_toast, ToastOptions, ToastPosition, ToastProgressKind, ToastProvider, ToastType,
    ToastUpdate, ToastVariant,
};
use std::time::Duration;

#[component]
pub fn Demo() -> Element {
    let mut position = use_signal(|| ToastPosition::BottomRight);

    rsx! {
        ToastProvider {
            position: position(),
            ToastTypesCard {
                position: position(),
                on_position_change: move |next| position.set(next),
            }
        }
    }
}

#[component]
fn ToastTypesCard(position: ToastPosition, on_position_change: Callback<ToastPosition>) -> Element {
    let toast_api = use_toast();
    let mut active_job_id = use_signal(|| None::<usize>);
    let mut last_event = use_signal(|| "No toast action triggered yet.".to_string());

    let pos_value = match position {
        ToastPosition::TopLeft => "top-left",
        ToastPosition::TopCenter => "top-center",
        ToastPosition::TopRight => "top-right",
        ToastPosition::BottomLeft => "bottom-left",
        ToastPosition::BottomCenter => "bottom-center",
        ToastPosition::BottomRight => "bottom-right",
    };

    rsx! {
        div {
            id: "w3-toast-container",
            class: "flex w-full max-w-lg flex-col gap-4 rounded-xl border border-border bg-surface p-5 shadow-sm",

            div { class: "flex flex-wrap items-center justify-between gap-3",
                div {
                    h3 { class: "m-0 text-sm font-semibold text-foreground", "Types, Actions & Durations" }
                    p { class: "m-0 mt-0.5 text-xs text-foreground-muted",
                        "Uses Wave 1 re-exports directly from dioxus_components::toast."
                    }
                }
                div { class: "flex items-center gap-2",
                    label {
                        r#for: "w3-toast-position-select",
                        class: "text-xs font-medium text-foreground-muted",
                        "Position"
                    }
                    select {
                        id: "w3-toast-position-select",
                        class: "rounded-md border border-border bg-surface-subtle px-2 py-1 text-xs text-foreground",
                        value: "{pos_value}",
                        onchange: move |evt| {
                            let next = match evt.value().as_str() {
                                "top-left" => ToastPosition::TopLeft,
                                "top-center" => ToastPosition::TopCenter,
                                "top-right" => ToastPosition::TopRight,
                                "bottom-left" => ToastPosition::BottomLeft,
                                "bottom-center" => ToastPosition::BottomCenter,
                                _ => ToastPosition::BottomRight,
                            };
                            on_position_change.call(next);
                        },
                        option { value: "top-left", "Top Left" }
                        option { value: "top-center", "Top Center" }
                        option { value: "top-right", "Top Right" }
                        option { value: "bottom-left", "Bottom Left" }
                        option { value: "bottom-center", "Bottom Center" }
                        option { value: "bottom-right", "Bottom Right" }
                    }
                }
            }

            div { class: "grid grid-cols-2 gap-2.5",
                Button {
                    id: "w3-toast-btn-success",
                    r#type: "button",
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| {
                        toast_api.show(
                            "Changes saved".to_string(),
                            ToastType::Success,
                            ToastOptions::new()
                                .description("Auto-dismisses in 4 seconds.")
                                .variant(ToastVariant::Soft)
                                .duration(Duration::from_secs(4))
                                .progress_kind(ToastProgressKind::Countdown)
                                .action(
                                    "Undo",
                                    Callback::new(move |_| {
                                        last_event.set("Undo action clicked on Success toast.".to_string());
                                    }),
                                ),
                        );
                        last_event.set("Shown Success toast (4s countdown).".to_string());
                    },
                    "Success + Undo"
                }
                Button {
                    id: "w3-toast-btn-info",
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    onclick: move |_| {
                        toast_api.show(
                            "Update available".to_string(),
                            ToastType::Info,
                            ToastOptions::new()
                                .description("Version 0.9.0 includes performance improvements.")
                                .variant(ToastVariant::Outline)
                                .duration(Duration::from_secs(10))
                                .action(
                                    "Reload",
                                    Callback::new(move |_| {
                                        last_event.set("Reload action clicked on Info toast.".to_string());
                                    }),
                                )
                                .secondary_action(
                                    "Details",
                                    Callback::new(move |_| {
                                        last_event.set("Details action clicked on Info toast.".to_string());
                                    }),
                                ),
                        );
                        last_event.set("Shown Info toast (10s, two actions).".to_string());
                    },
                    "Info + 2 Actions"
                }
                Button {
                    id: "w3-toast-btn-warning",
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    onclick: move |_| {
                        toast_api.show(
                            "Storage almost full".to_string(),
                            ToastType::Warning,
                            ToastOptions::new()
                                .description("92% of workspace quota used.")
                                .variant(ToastVariant::Solid)
                                .duration(Duration::from_secs(8)),
                        );
                        last_event.set("Shown Warning toast (solid variant).".to_string());
                    },
                    "Warning (Solid)"
                }
                Button {
                    id: "w3-toast-btn-error",
                    r#type: "button",
                    variant: ButtonVariant::Destructive,
                    onclick: move |_| {
                        toast_api.show(
                            "Sync failed".to_string(),
                            ToastType::Error,
                            ToastOptions::new()
                                .description("Network timeout while uploading artifact.")
                                .permanent(true)
                                .action(
                                    "Retry",
                                    Callback::new(move |_| {
                                        last_event.set("Retry action clicked on Error toast.".to_string());
                                    }),
                                ),
                        );
                        last_event.set("Shown permanent Error toast.".to_string());
                    },
                    "Error (Permanent)"
                }
                Button {
                    id: "w3-toast-btn-loading",
                    r#type: "button",
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| {
                        let id = toast_api.show(
                            "Building bundle...".to_string(),
                            ToastType::Loading,
                            ToastOptions::new()
                                .description("Compiling assets (65%).")
                                .progress(65.0)
                                .progress_kind(ToastProgressKind::Circular)
                                .show_progress_label(true),
                        );
                        active_job_id.set(Some(id));
                        last_event.set("Started Loading toast with circular progress.".to_string());
                    },
                    "Loading (Circular)"
                }
                Button {
                    id: "w3-toast-btn-complete",
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    disabled: active_job_id().is_none(),
                    onclick: move |_| {
                        if let Some(id) = active_job_id() {
                            toast_api.update(
                                id,
                                ToastUpdate::new()
                                    .title("Bundle ready")
                                    .description(Some("Finished in 1.8s."))
                                    .toast_type(ToastType::Success)
                                    .permanent(false)
                                    .duration(Some(Duration::from_secs(4)))
                                    .progress(Some(100.0))
                                    .spinner(false),
                            );
                            active_job_id.set(None);
                            last_event.set("Updated Loading toast to Success in-place.".to_string());
                        }
                    },
                    "Complete Job"
                }
            }

            div { class: "flex items-center justify-between gap-2 border-t border-border pt-3 text-xs text-foreground-muted",
                span {
                    id: "w3-toast-status",
                    role: "status",
                    "{last_event()}"
                }
                button {
                    id: "w3-toast-dismiss-all",
                    r#type: "button",
                    class: "shrink-0 rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                    onclick: move |_| {
                        toast_api.dismiss_all();
                        active_job_id.set(None);
                        last_event.set("Dismissed all active toasts.".to_string());
                    },
                    "Clear All"
                }
            }
        }
    }
}
