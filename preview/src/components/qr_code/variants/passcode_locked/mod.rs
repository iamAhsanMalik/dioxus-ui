use dioxus::prelude::*;
use dioxus_components::qr_code::{QrCodeSize, QrCodeVariant, QrErrorCorrection, QrShape, QrStatus};
use dioxus_components::QrCode;

#[component]
pub fn Demo() -> Element {
    let mut status = use_signal(|| QrStatus::Locked);
    let mut feedback = use_signal(|| "Enter PIN 1234 to reveal the protected document QR.".to_string());

    rsx! {
        div { class: "flex w-full max-w-md flex-col items-center gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex w-full items-center justify-between",
                div { class: "flex flex-col",
                    span { class: "text-sm font-semibold text-foreground", "Passcode-Protected QR" }
                    span { class: "text-xs text-foreground-subtle", "Blurs the matrix until a valid PIN is entered." }
                }
                span { class: "rounded-full border border-border bg-surface px-2 py-0.5 font-mono text-xs text-foreground-subtle",
                    "{status().as_str()}"
                }
            }
            QrCode::Root {
                value: "https://docs.adoreka.io/secure/invoice-9041?pin=1234".to_string(),
                variant: QrCodeVariant::Card,
                size: QrCodeSize::Md,
                level: QrErrorCorrection::High,
                shape: QrShape::Square,
                status: status(),
                quiet_zone: 2u32,
                aria_label: "Passcode-protected document QR code".to_string(),
                on_unlock: move |pin: String| {
                    if pin.trim() == "1234" {
                        status.set(QrStatus::Active);
                        feedback.set("Unlocked — protected document QR is now scannable.".to_string());
                    } else {
                        feedback.set(format!("Invalid passcode \"{pin}\" — try 1234."));
                    }
                },
                QrCode::Frame {}
                QrCode::Overlay {
                    span { class: "text-xs font-extrabold tracking-tight", "DX" }
                }
                QrCode::StatusOverlay {
                    passcode_placeholder: "PIN (1234)".to_string(),
                    unlock_label: "Unlock".to_string(),
                }
                QrCode::Caption { "Invoice #9041 · Confidential" }
                QrCode::Actions {
                    button {
                        r#type: "button",
                        class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                        onclick: move |_| {
                            status.set(QrStatus::Locked);
                            feedback.set("QR re-locked — enter PIN 1234 to unlock.".to_string());
                        },
                        "Lock QR"
                    }
                    button {
                        r#type: "button",
                        class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                        onclick: move |_| {
                            status.set(QrStatus::Scanned);
                            feedback.set("Document verified as Scanned.".to_string());
                        },
                        "Mark Scanned"
                    }
                }
            }
            p { class: "text-xs text-foreground-subtle", "{feedback}" }
        }
    }
}
