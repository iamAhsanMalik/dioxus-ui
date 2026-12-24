use dioxus::prelude::*;
use dioxus_components::qr_code::{
    QrCodeSize, QrCodeVariant, QrErrorCorrection, QrPayload, QrShape, QrStatus, QrTimerStyle,
};
use dioxus_components::QrCode;
use std::time::Duration;

#[component]
pub fn Demo() -> Element {
    let mut token = use_signal(|| "6204981204451908".to_string());
    let mut status = use_signal(|| QrStatus::Active);
    let mut remaining = use_signal(|| Some(58u32));
    let mut total_secs = use_signal(|| 60u32);
    let mut activity = use_signal(|| "Dynamic payment token active — auto-expires at 0s.".to_string());

    let receive_acct = use_signal(|| "164012998412".to_string());

    // Live 1-second countdown for the dynamic payment token
    use_future(move || async move {
        loop {
            dioxus_timers::sleep(Duration::from_secs(1)).await;
            if status() == QrStatus::Active {
                if let Some(secs) = remaining() {
                    if secs > 1 {
                        remaining.set(Some(secs - 1));
                    } else if secs == 1 {
                        remaining.set(Some(0));
                        status.set(QrStatus::Expired);
                        activity.set("Token expired — click Refresh QR for a new code.".to_string());
                    }
                }
            }
        }
    });

    let mut regenerate = move |secs: u32| {
        let suffix: u64 = 10_000_000 + fastrand::u64(..89_999_999);
        let next = format!("62049812{suffix}");
        token.set(next.clone());
        total_secs.set(secs);
        remaining.set(Some(secs));
        status.set(QrStatus::Active);
        activity.set(format!("Issued fresh {secs}s token ({next})."));
    };

    let pay_payload = QrPayload::payment("duitnow", "pay", Some("RM45.00"), Some(&token()));
    let receive_payload =
        QrPayload::payment("duitnow", "receive", None, Some(&receive_acct()));

    rsx! {
        div { class: "flex w-full max-w-3xl flex-col gap-4",
            div { class: "grid gap-4 md:grid-cols-2",
                // Dynamic Pay Card (QR + Code128 Barcode + FloatingBadge Timer)
                div { class: "flex flex-col items-center gap-3 rounded-xl border border-border bg-surface-subtle p-5",
                    div { class: "flex w-full items-center justify-between",
                        span { class: "text-sm font-semibold text-foreground", "Scan to Pay" }
                        span { class: "rounded-full border border-border bg-surface px-2 py-0.5 text-xs font-medium text-foreground-subtle",
                            "Dynamic Token"
                        }
                    }
                    QrCode::Root {
                        value: pay_payload,
                        variant: QrCodeVariant::Card,
                        size: QrCodeSize::Md,
                        level: QrErrorCorrection::High,
                        shape: QrShape::Square,
                        status: status(),
                        expires_in_secs: remaining(),
                        total_secs: total_secs(),
                        quiet_zone: 2u32,
                        aria_label: "Dynamic payment QR code".to_string(),
                        on_refresh: move |_| regenerate(60),
                        QrCode::Frame {}
                        QrCode::Overlay {
                            span { class: "text-xs font-extrabold tracking-tight", "DX" }
                        }
                        QrCode::StatusOverlay { refresh_label: "Refresh QR".to_string() }
                        QrCode::Timer {
                            style: QrTimerStyle::FloatingBadge,
                            unit: "sec".to_string(),
                        }
                        QrCode::Barcode {
                            value: Some(ReadSignal::from(token)),
                            height: 48,
                            show_value: true,
                            aria_label: "Payment Code128 barcode".to_string(),
                        }
                    }
                    div { class: "flex flex-wrap justify-center gap-2",
                        button {
                            r#type: "button",
                            class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                            onclick: move |_| regenerate(60),
                            "Start 60s Timer"
                        }
                        button {
                            r#type: "button",
                            class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                            onclick: move |_| regenerate(10),
                            "Quick 10s Expiry"
                        }
                        button {
                            r#type: "button",
                            class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                            onclick: move |_| {
                                status.set(QrStatus::Scanned);
                                activity.set("Payment QR marked as Scanned & Verified.".to_string());
                            },
                            "Simulate Scan"
                        }
                    }
                }

                // Static Receive Card (Static QR + Code128 Barcode, No Timer)
                div { class: "flex flex-col items-center gap-3 rounded-xl border border-border bg-surface-subtle p-5",
                    div { class: "flex w-full items-center justify-between",
                        span { class: "text-sm font-semibold text-foreground", "Scan to Receive" }
                        span { class: "rounded-full border border-border bg-surface px-2 py-0.5 text-xs font-medium text-foreground-subtle",
                            "Static Account"
                        }
                    }
                    QrCode::Root {
                        value: receive_payload,
                        variant: QrCodeVariant::Card,
                        size: QrCodeSize::Md,
                        level: QrErrorCorrection::High,
                        shape: QrShape::Rounded,
                        quiet_zone: 2u32,
                        aria_label: "Static receive QR code".to_string(),
                        QrCode::Frame {}
                        QrCode::Overlay {
                            span { class: "text-xs font-extrabold tracking-tight", "DX" }
                        }
                        QrCode::Caption { "DuitNow Account · No Expiry" }
                        QrCode::Barcode {
                            value: Some(ReadSignal::from(receive_acct)),
                            height: 48,
                            show_value: true,
                            aria_label: "Receive account Code128 barcode".to_string(),
                        }
                    }
                }
            }
            p { class: "text-xs text-foreground-subtle", "{activity}" }
        }
    }
}
