use dioxus::prelude::*;
use dioxus_components::QrCode;
use dioxus_components::qr_code::{QrErrorCorrection, QrShape};

#[component]
pub fn Demo() -> Element {
    let mut payload = use_signal(|| "https://dioxuslabs.com/components".to_string());
    let mut shape = use_signal(|| QrShape::Rounded);

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex flex-col gap-0.5",
                span { class: "text-sm font-semibold text-foreground", "Device Pairing QR" }
                span { class: "text-xs text-foreground-subtle",
                    "Edit the payload or switch module geometry in real time."
                }
            }
            div { class: "flex items-center justify-center rounded-lg border border-border bg-surface p-4",
                QrCode::Root {
                    value: payload(),
                    level: QrErrorCorrection::Medium,
                    shape: shape(),
                }
            }
            div { class: "flex flex-col gap-2",
                input {
                    r#type: "text",
                    class: "w-full rounded-md border border-border bg-surface px-3 py-1.5 text-sm text-foreground",
                    value: "{payload}",
                    oninput: move |evt| payload.set(evt.value()),
                    aria_label: "QR payload URL",
                }
                div { class: "flex gap-2",
                    for (label, target) in [
                        ("Square", QrShape::Square),
                        ("Rounded", QrShape::Rounded),
                        ("Dots", QrShape::Dots),
                    ] {
                        button {
                            r#type: "button",
                            class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                            aria_pressed: if shape() == target { "true" } else { "false" },
                            onclick: move |_| shape.set(target),
                            "{label}"
                        }
                    }
                }
            }
        }
    }
}
