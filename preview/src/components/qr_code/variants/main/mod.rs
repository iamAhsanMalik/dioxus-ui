use dioxus::prelude::*;
use dioxus_components::qr_code::{
    QrCodeSize, QrCodeVariant, QrErrorCorrection, QrPayload, QrShape, QrStatus, QrTimerStyle,
};
use dioxus_components::QrCode;
use std::time::Duration;

#[derive(Copy, Clone, PartialEq, Eq)]
enum QrScenario {
    PayDynamic,
    ReceiveStatic,
    Totp2fa,
    PasscodeGate,
    ScanUrl,
    WifiShare,
}

#[component]
pub fn Demo() -> Element {
    let mut scenario = use_signal(|| QrScenario::PayDynamic);
    let mut payload = use_signal(|| {
        QrPayload::payment("duitnow", "pay", Some("RM45.00"), Some("6204981204451908"))
    });
    let mut barcode_token = use_signal(|| "6204981204451908".to_string());
    let mut shape = use_signal(|| QrShape::Rounded);
    let mut level = use_signal(|| QrErrorCorrection::High);
    let mut size = use_signal(|| QrCodeSize::Md);
    let mut status = use_signal(|| QrStatus::Active);
    let mut timer_style = use_signal(|| QrTimerStyle::FloatingBadge);
    let mut remaining = use_signal(|| Some(58u32));
    let mut total_secs = use_signal(|| 60u32);
    let mut fg_color = use_signal(|| "#0f172a".to_string());
    let mut show_logo = use_signal(|| true);
    let mut show_barcode = use_signal(|| true);
    let mut show_secret = use_signal(|| false);
    let mut activity = use_signal(|| {
        "Dynamic payment QR active — 60s countdown + Code128 barcode.".to_string()
    });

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
                        activity.set("QR expired — click Refresh QR to issue a new token.".to_string());
                    }
                }
            }
        }
    });

    let mut apply_scenario = move |next: QrScenario| {
        scenario.set(next);
        match next {
            QrScenario::PayDynamic => {
                let suffix: u64 = 10_000_000 + fastrand::u64(..89_999_999);
                let tok = format!("62049812{suffix}");
                payload.set(QrPayload::payment("duitnow", "pay", Some("RM45.00"), Some(&tok)));
                barcode_token.set(tok);
                status.set(QrStatus::Active);
                timer_style.set(QrTimerStyle::FloatingBadge);
                total_secs.set(60);
                remaining.set(Some(60));
                show_logo.set(true);
                show_barcode.set(true);
                show_secret.set(false);
                activity.set("Dynamic payment QR active — 60s countdown + Code128 barcode.".to_string());
            }
            QrScenario::ReceiveStatic => {
                payload.set(QrPayload::payment("duitnow", "receive", None, Some("164012998412")));
                barcode_token.set("164012998412".to_string());
                status.set(QrStatus::Active);
                remaining.set(None);
                show_logo.set(true);
                show_barcode.set(true);
                show_secret.set(false);
                activity.set("Static receive QR — never expires, ready for print or counter display.".to_string());
            }
            QrScenario::Totp2fa => {
                payload.set(QrPayload::totp(
                    "DioxusCloud",
                    "ahsan@dioxus.dev",
                    "JBSWY3DPEHPK3PXP",
                ));
                status.set(QrStatus::Active);
                timer_style.set(QrTimerStyle::Ring);
                total_secs.set(30);
                remaining.set(Some(30));
                show_logo.set(true);
                show_barcode.set(false);
                show_secret.set(true);
                activity.set("2FA Authenticator TOTP — 30s ring countdown + maskable setup key.".to_string());
            }
            QrScenario::PasscodeGate => {
                payload.set("https://dioxuslabs.com/vault/session-9482".to_string());
                status.set(QrStatus::Locked);
                remaining.set(None);
                show_logo.set(true);
                show_barcode.set(false);
                show_secret.set(false);
                activity.set("Passcode gate active — enter 1234 to unlock the blurred QR.".to_string());
            }
            QrScenario::ScanUrl => {
                payload.set("https://dioxuslabs.com/components".to_string());
                status.set(QrStatus::Active);
                timer_style.set(QrTimerStyle::Inline);
                total_secs.set(45);
                remaining.set(Some(45));
                show_logo.set(true);
                show_barcode.set(false);
                show_secret.set(false);
                activity.set("Scan to view URL — edit payload live in the input field.".to_string());
            }
            QrScenario::WifiShare => {
                payload.set(QrPayload::wifi("Dioxus-Studio-5G", "dioxus-2026", "WPA"));
                status.set(QrStatus::Active);
                remaining.set(None);
                show_logo.set(false);
                show_barcode.set(false);
                show_secret.set(false);
                activity.set("Guest Wi-Fi QR — point any phone camera to join automatically.".to_string());
            }
        }
    };

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.3rem 0.65rem; border-radius: 9999px; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.72rem; font-weight: 600; cursor: pointer; white-space: nowrap;"
        } else {
            "padding: 0.3rem 0.65rem; border-radius: 9999px; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.72rem; font-weight: 500; cursor: pointer; white-space: nowrap;"
        }
    };

    let scenarios = [
        ("Pay · 60s + Barcode", QrScenario::PayDynamic),
        ("Receive · Static", QrScenario::ReceiveStatic),
        ("2FA / TOTP (30s)", QrScenario::Totp2fa),
        ("Passcode Gate", QrScenario::PasscodeGate),
        ("Scan to View URL", QrScenario::ScanUrl),
        ("Wi-Fi Share", QrScenario::WifiShare),
    ];

    let overlay_label = if scenario() == QrScenario::Totp2fa {
        "2FA"
    } else {
        "DX"
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface-subtle p-5",
            style: "max-width: 56rem; display: flex; flex-direction: column; gap: 1.25rem;",

            // Header + Scenario Presets
            div { style: "display: flex; flex-direction: column; gap: 0.65rem;",
                div { style: "display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: 0.5rem;",
                    div { style: "display: flex; flex-direction: column; gap: 0.15rem;",
                        span { class: "text-sm font-semibold text-foreground", "Device Pairing QR" }
                        span { class: "text-xs text-foreground-subtle",
                            "Interactive QR studio — live payload, payment barcode, countdown timers, passcode lock, and styling."
                        }
                    }
                    span {
                        class: "font-mono text-xs text-foreground-muted",
                        style: "padding: 0.15rem 0.55rem; border-radius: 9999px; border: 1px solid var(--border, #334155);",
                        if show_barcode() { "QR + Code128" } else { "QR Matrix" }
                    }
                }
                div { style: "display: flex; flex-wrap: wrap; gap: 0.4rem;",
                    for (label_text, target) in scenarios {
                        button {
                            r#type: "button",
                            style: pill_style(scenario() == target),
                            aria_pressed: if scenario() == target { "true" } else { "false" },
                            onclick: move |_| apply_scenario(target),
                            "{label_text}"
                        }
                    }
                }
            }

            // Main 2-column Studio (Stage + Controls)
            div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(17.5rem, 1fr)); gap: 1.25rem; align-items: start;",

                // Left: Pure White Scannable QR Card Stage
                div {
                    class: "rounded-xl border border-border bg-surface",
                    style: "display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 1rem; padding: 1.75rem 1.25rem; min-height: 22rem;",
                    div {
                        style: "display: inline-flex; flex-direction: column; align-items: center; background: #ffffff; color: #0f172a; border-radius: 1rem; padding: 1.25rem; box-shadow: 0 14px 36px rgb(0 0 0 / 20%);",
                        QrCode::Root {
                            value: payload(),
                            variant: QrCodeVariant::Minimal,
                            size: size(),
                            level: level(),
                            shape: shape(),
                            status: status(),
                            expires_in_secs: remaining(),
                            total_secs: total_secs(),
                            quiet_zone: 2u32,
                            fg_color: fg_color(),
                            bg_color: "#ffffff".to_string(),
                            aria_label: "Interactive QR code preview".to_string(),
                            on_refresh: move |_| {
                                let current = scenario();
                                apply_scenario(current);
                            },
                            on_unlock: move |code: String| {
                                if code.trim() == "1234" {
                                    status.set(QrStatus::Active);
                                    activity.set("Passcode verified (1234) — QR unlocked.".to_string());
                                } else {
                                    activity.set("Invalid passcode — try 1234.".to_string());
                                }
                            },
                            QrCode::Frame {}
                            if show_logo() {
                                QrCode::Overlay {
                                    style: "background: #facc15; color: #0f172a; border: 2.5px solid #ffffff; border-radius: 9999px; width: 2.35rem; height: 2.35rem; min-width: 2.35rem; min-height: 2.35rem; padding: 0; font-weight: 800; letter-spacing: -0.02em;",
                                    "{overlay_label}"
                                }
                            }
                            QrCode::StatusOverlay {
                                refresh_label: "Refresh QR".to_string(),
                                passcode_placeholder: "1234".to_string(),
                                unlock_label: "Unlock".to_string(),
                            }
                            if remaining().is_some() {
                                QrCode::Timer {
                                    style: timer_style(),
                                    unit: "sec".to_string(),
                                }
                            }
                            if show_barcode() {
                                QrCode::Barcode {
                                    value: Some(ReadSignal::from(barcode_token)),
                                    height: 44,
                                    show_value: true,
                                    aria_label: "Code128 payment barcode".to_string(),
                                }
                            }
                            if show_secret() {
                                QrCode::SecretKey {
                                    secret: "JBSW-Y3DP-EHPK-3PXP".to_string(),
                                    default_masked: true,
                                }
                            }
                        }
                    }

                    // Quick Lifecycle Actions
                    div { style: "display: flex; flex-wrap: wrap; justify-content: center; gap: 0.4rem;",
                        button {
                            r#type: "button",
                            style: pill_style(false),
                            onclick: move |_| {
                                let current = scenario();
                                apply_scenario(current);
                            },
                            "Refresh"
                        }
                        button {
                            r#type: "button",
                            style: pill_style(status() == QrStatus::Scanned),
                            onclick: move |_| {
                                status.set(QrStatus::Scanned);
                                activity.set("Marked as Scanned & Verified.".to_string());
                            },
                            "Simulate Scan"
                        }
                        button {
                            r#type: "button",
                            style: pill_style(status() == QrStatus::Locked),
                            onclick: move |_| {
                                if status() == QrStatus::Locked {
                                    status.set(QrStatus::Active);
                                    activity.set("QR unlocked.".to_string());
                                } else {
                                    status.set(QrStatus::Locked);
                                    activity.set("QR locked — enter 1234 to reveal.".to_string());
                                }
                            },
                            if status() == QrStatus::Locked { "Unlock" } else { "Lock (1234)" }
                        }
                    }
                }

                // Right: Live Controls Inspector
                div {
                    class: "rounded-xl border border-border bg-surface p-4",
                    style: "display: flex; flex-direction: column; gap: 0.9rem;",

                    // Payload Input (Playwright anchor: aria_label = "QR payload URL")
                    div { style: "display: flex; flex-direction: column; gap: 0.3rem;",
                        label { class: "text-xs font-semibold text-foreground", "Live Payload" }
                        input {
                            r#type: "text",
                            class: "w-full rounded-md border border-border bg-surface-subtle px-3 py-1.5 font-mono text-xs text-foreground",
                            value: "{payload}",
                            oninput: move |evt| payload.set(evt.value()),
                            aria_label: "QR payload URL",
                        }
                    }

                    // Module Shape
                    div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                        span { class: "text-xs font-semibold text-foreground", "Module Shape" }
                        div { style: "display: flex; flex-wrap: wrap; gap: 0.35rem;",
                            for (label_text, target) in [
                                ("Square", QrShape::Square),
                                ("Rounded", QrShape::Rounded),
                                ("Dots", QrShape::Dots),
                            ] {
                                button {
                                    r#type: "button",
                                    style: pill_style(shape() == target),
                                    aria_pressed: if shape() == target { "true" } else { "false" },
                                    onclick: move |_| shape.set(target),
                                    "{label_text}"
                                }
                            }
                        }
                    }

                    // Timer Style & Lifecycle Status
                    div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                        span { class: "text-xs font-semibold text-foreground", "Timer Style" }
                        div { style: "display: flex; flex-wrap: wrap; gap: 0.35rem;",
                            for (label_text, target) in [
                                ("Floating Badge", QrTimerStyle::FloatingBadge),
                                ("Ring", QrTimerStyle::Ring),
                                ("Inline", QrTimerStyle::Inline),
                            ] {
                                button {
                                    r#type: "button",
                                    style: pill_style(timer_style() == target),
                                    onclick: move |_| {
                                        timer_style.set(target);
                                        if remaining().is_none() {
                                            total_secs.set(60);
                                            remaining.set(Some(60));
                                        }
                                    },
                                    "{label_text}"
                                }
                            }
                        }
                    }

                    // Error Correction & Size
                    div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 0.75rem;",
                        div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                            span { class: "text-xs font-semibold text-foreground", "Error Correction" }
                            div { style: "display: flex; flex-wrap: wrap; gap: 0.3rem;",
                                for (label_text, target) in [
                                    ("L", QrErrorCorrection::Low),
                                    ("M", QrErrorCorrection::Medium),
                                    ("Q", QrErrorCorrection::Quartile),
                                    ("H", QrErrorCorrection::High),
                                ] {
                                    button {
                                        r#type: "button",
                                        style: pill_style(level() == target),
                                        onclick: move |_| level.set(target),
                                        "{label_text}"
                                    }
                                }
                            }
                        }
                        div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                            span { class: "text-xs font-semibold text-foreground", "Size" }
                            div { style: "display: flex; flex-wrap: wrap; gap: 0.3rem;",
                                for (label_text, target) in [
                                    ("Sm", QrCodeSize::Sm),
                                    ("Md", QrCodeSize::Md),
                                    ("Lg", QrCodeSize::Lg),
                                ] {
                                    button {
                                        r#type: "button",
                                        style: pill_style(size() == target),
                                        onclick: move |_| size.set(target),
                                        "{label_text}"
                                    }
                                }
                            }
                        }
                    }

                    // Foreground Color & Add-ons
                    div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem; padding-top: 0.35rem; border-top: 1px solid var(--border, #334155);",
                        div { style: "display: flex; align-items: center; gap: 0.4rem;",
                            span { class: "text-xs font-semibold text-foreground", "Ink" }
                            for (name, hex) in [
                                ("Slate", "#0f172a"),
                                ("Indigo", "#3730a3"),
                                ("Emerald", "#065f46"),
                                ("Violet", "#6d28d9"),
                            ] {
                                button {
                                    r#type: "button",
                                    title: "{name}",
                                    aria_label: "Set QR color to {name}",
                                    style: if fg_color() == hex {
                                        format!("width: 1.25rem; height: 1.25rem; border-radius: 9999px; background: {hex}; border: 2px solid #facc15; cursor: pointer;")
                                    } else {
                                        format!("width: 1.25rem; height: 1.25rem; border-radius: 9999px; background: {hex}; border: 2px solid #ffffff; cursor: pointer;")
                                    },
                                    onclick: move |_| fg_color.set(hex.to_string()),
                                }
                            }
                        }
                        div { style: "display: flex; flex-wrap: wrap; gap: 0.65rem;",
                            label {
                                class: "text-xs text-foreground",
                                style: "display: inline-flex; align-items: center; gap: 0.35rem; cursor: pointer;",
                                input {
                                    r#type: "checkbox",
                                    checked: show_logo(),
                                    onchange: move |evt| show_logo.set(evt.checked()),
                                }
                                "Center Logo"
                            }
                            label {
                                class: "text-xs text-foreground",
                                style: "display: inline-flex; align-items: center; gap: 0.35rem; cursor: pointer;",
                                input {
                                    r#type: "checkbox",
                                    checked: show_barcode(),
                                    onchange: move |evt| show_barcode.set(evt.checked()),
                                }
                                "Barcode"
                            }
                        }
                    }

                    // Fixed-height status line (zero CLS)
                    p {
                        class: "m-0 text-xs text-foreground-muted",
                        style: "min-height: 1.25rem; line-height: 1.25rem;",
                        "{activity}"
                    }
                }
            }
        }
    }
}
