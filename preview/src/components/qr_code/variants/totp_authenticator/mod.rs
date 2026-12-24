use dioxus::prelude::*;
use dioxus_components::qr_code::{
    QrCodeSize, QrCodeVariant, QrErrorCorrection, QrPayload, QrShape, QrTimerStyle,
};
use dioxus_components::QrCode;
use std::time::Duration;

#[component]
pub fn Demo() -> Element {
    let mut remaining = use_signal(|| 30u32);
    let mut rotation_count = use_signal(|| 1u32);

    // 30-second auto-rotating TOTP countdown
    use_future(move || async move {
        loop {
            dioxus_timers::sleep(Duration::from_secs(1)).await;
            let cur = remaining();
            if cur > 1 {
                remaining.set(cur - 1);
            } else {
                remaining.set(30);
                rotation_count.set(rotation_count() + 1);
            }
        }
    });

    let totp_uri = QrPayload::totp("Adoreka", "ahsan@adoreka.io", "JBSWY3DPEHPK3PXP");

    rsx! {
        div { class: "flex w-full max-w-md flex-col items-center gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex w-full items-center justify-between",
                div { class: "flex flex-col",
                    span { class: "text-sm font-semibold text-foreground", "2FA Authenticator Setup" }
                    span { class: "text-xs text-foreground-subtle", "Scan with any TOTP app or reveal the setup key." }
                }
                span { class: "rounded-full border border-border bg-surface px-2 py-0.5 font-mono text-xs text-foreground-subtle",
                    "Cycle #{rotation_count}"
                }
            }
            QrCode::Root {
                value: totp_uri,
                variant: QrCodeVariant::Card,
                size: QrCodeSize::Md,
                level: QrErrorCorrection::High,
                shape: QrShape::Rounded,
                expires_in_secs: Some(remaining()),
                total_secs: 30u32,
                quiet_zone: 2u32,
                aria_label: "2FA TOTP authenticator setup QR code".to_string(),
                QrCode::Frame {}
                QrCode::Overlay {
                    span { class: "text-xs font-extrabold tracking-tight", "2FA" }
                }
                QrCode::Timer {
                    style: QrTimerStyle::Ring,
                    unit: "sec".to_string(),
                    label: Some("Auto-rotates".to_string()),
                }
                QrCode::SecretKey {
                    secret: "JBSW Y3DP EHPK 3PXP".to_string(),
                    default_masked: true,
                }
            }
        }
    }
}
