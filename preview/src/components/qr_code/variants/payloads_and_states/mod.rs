use dioxus::prelude::*;
use dioxus_components::qr_code::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PayloadPreset {
    Wifi,
    VCard,
    Mailto,
    Payment,
    Totp,
}

impl PayloadPreset {
    fn label(self) -> &'static str {
        match self {
            Self::Wifi => "Wi-Fi",
            Self::VCard => "vCard",
            Self::Mailto => "Mailto",
            Self::Payment => "Payment",
            Self::Totp => "2FA TOTP",
        }
    }

    fn value(self) -> String {
        match self {
            Self::Wifi => QrPayload::wifi("Dioxus-Studio-5G", "pure-rust-2026", "WPA"),
            Self::VCard => QrPayload::vcard("Ahsan Malik", "+60123456789", "ahsan@dioxuslabs.com"),
            Self::Mailto => QrPayload::mailto("hello@dioxuslabs.com", "dioxus-ui feedback"),
            Self::Payment => QrPayload::payment(
                "dioxuspay",
                "merchant-042",
                Some("49.00"),
                Some("INV-2026-089"),
            ),
            Self::Totp => {
                QrPayload::totp("Dioxus Cloud", "ahsan@dioxuslabs.com", "JBSWY3DPEHPK3PXP")
            }
        }
    }

    fn caption(self) -> &'static str {
        match self {
            Self::Wifi => "Scan to join Dioxus-Studio-5G",
            Self::VCard => "Add contact card to device",
            Self::Mailto => "Open pre-filled email draft",
            Self::Payment => "Pay MYR 49.00 · Ref INV-2026-089",
            Self::Totp => "Pair authenticator app (TOTP)",
        }
    }
}

const BTN_STYLE: &str = "padding: 0.3rem 0.65rem; border-radius: 0.375rem; border: 1px solid #cbd5e1; background: #ffffff; color: #0f172a; font-size: 0.75rem; font-weight: 500; cursor: pointer;";
const BTN_ACTIVE_STYLE: &str = "padding: 0.3rem 0.65rem; border-radius: 0.375rem; border: 1px solid #0f172a; background: #0f172a; color: #ffffff; font-size: 0.75rem; font-weight: 600; cursor: pointer;";

#[component]
pub fn Demo() -> Element {
    let mut preset = use_signal(|| PayloadPreset::Wifi);
    let mut status = use_signal(|| QrStatus::Active);
    let mut variant = use_signal(|| QrCodeVariant::Card);
    let mut size = use_signal(|| QrCodeSize::Md);
    let mut shape = use_signal(|| QrShape::Rounded);
    let mut level = use_signal(|| QrErrorCorrection::High);
    let mut timer_style = use_signal(|| QrTimerStyle::Ring);
    let mut show_overlay = use_signal(|| true);
    let mut expires_in = use_signal(|| Some(45u32));
    let mut quiet_zone = use_signal(|| 4u32);
    let mut fg_color = use_signal(|| "#0f172a".to_string());
    let mut event_log =
        use_signal(|| "Ready — adjust controls to inspect live states.".to_string());
    let barcode_override = use_signal(|| "6204981204451908".to_string());

    let current_payload = preset().value();

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.25rem; width: 100%; max-width: 48rem;",
            div { style: "display: flex; flex-wrap: wrap; gap: 1.25rem; align-items: flex-start;",
                div { style: "display: flex; flex-direction: column; align-items: center; gap: 0.75rem; min-width: 17rem;",
                    QrCode {
                        value: current_payload.clone(),
                        variant: variant(),
                        size: size(),
                        level: level(),
                        shape: shape(),
                        status: status(),
                        expires_in_secs: expires_in(),
                        total_secs: 60,
                        quiet_zone: quiet_zone(),
                        fg_color: fg_color(),
                        bg_color: "#ffffff".to_string(),
                        aria_label: format!("{} QR code", preset().label()),
                        on_refresh: move |_| {
                            status.set(QrStatus::Active);
                            expires_in.set(Some(60));
                            event_log.set("on_refresh triggered — reset to Active (60s).".to_string());
                        },
                        on_expire: move |_| {
                            status.set(QrStatus::Expired);
                            event_log.set("on_expire triggered.".to_string());
                        },
                        on_unlock: move |pin: String| {
                            if pin == "1234" {
                                status.set(QrStatus::Active);
                                event_log.set("Unlocked with passcode 1234.".to_string());
                            } else {
                                event_log.set(format!("Unlock attempt rejected (try 1234, got '{pin}')."));
                            }
                        },
                        QrCodeFrame {}
                        if show_overlay() {
                            QrCodeOverlay {
                                span { style: "font-size: 0.7rem; font-weight: 700; letter-spacing: 0.04em; color: #0f172a;",
                                    "DX"
                                }
                            }
                        }
                        QrCodeStatusOverlay { refresh_label: "Regenerate QR" }
                        QrCodeTimer {
                            style: timer_style(),
                            prefix: "Expires in".to_string(),
                            unit: "sec".to_string(),
                            expired_label: "Expired".to_string(),
                            label: Some("Auto-rotates".to_string()),
                            radius: Some("12px".to_string()),
                        }
                        QrCodeCaption { "{preset().caption()}" }
                        if preset() == PayloadPreset::Payment {
                            QrCodeBarcode {
                                value: Some(ReadSignal::from(barcode_override)),
                                height: 48,
                                show_value: true,
                                aria_label: "Payment reference barcode".to_string(),
                            }
                        }
                        if preset() == PayloadPreset::Totp {
                            QrCodeSecretKey {
                                secret: "JBSW Y3DP EHPK 3PXP".to_string(),
                                default_masked: true,
                            }
                        }
                        QrCodeActions {
                            button {
                                r#type: "button",
                                style: BTN_STYLE,
                                onclick: move |_| {
                                    status.set(QrStatus::Scanned);
                                    event_log.set("Marked as Scanned.".to_string());
                                },
                                "Simulate Scan"
                            }
                            button {
                                r#type: "button",
                                style: BTN_STYLE,
                                onclick: move |_| {
                                    status.set(QrStatus::Active);
                                    expires_in.set(Some(60));
                                    event_log.set("Refreshed token.".to_string());
                                },
                                "Refresh"
                            }
                        }
                    }
                }

                div { style: "flex: 1; min-width: 16rem; display: flex; flex-direction: column; gap: 0.85rem; padding: 1rem; border-radius: 0.75rem; border: 1px solid #e2e8f0; background: #f8fafc;",
                    div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                        span { style: "font-size: 0.72rem; font-weight: 600; color: #475569; text-transform: uppercase;", "Payload (QrPayload)" }
                        div { style: "display: flex; flex-wrap: wrap; gap: 0.35rem;",
                            for p in [
                                PayloadPreset::Wifi,
                                PayloadPreset::VCard,
                                PayloadPreset::Mailto,
                                PayloadPreset::Payment,
                                PayloadPreset::Totp,
                            ] {
                                button {
                                    r#type: "button",
                                    style: if preset() == p { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                                    onclick: move |_| preset.set(p),
                                    "{p.label()}"
                                }
                            }
                        }
                    }

                    div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                        span { style: "font-size: 0.72rem; font-weight: 600; color: #475569; text-transform: uppercase;", "Status (QrStatus)" }
                        div { style: "display: flex; flex-wrap: wrap; gap: 0.35rem;",
                            for (lbl, st) in [
                                ("Active", QrStatus::Active),
                                ("Loading", QrStatus::Loading),
                                ("Expired", QrStatus::Expired),
                                ("Scanned", QrStatus::Scanned),
                                ("Locked (1234)", QrStatus::Locked),
                            ] {
                                button {
                                    r#type: "button",
                                    style: if status() == st { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                                    onclick: move |_| {
                                        status.set(st);
                                        if st == QrStatus::Expired {
                                            expires_in.set(Some(0));
                                        } else if expires_in() == Some(0) {
                                            expires_in.set(Some(45));
                                        }
                                    },
                                    "{lbl}"
                                }
                            }
                        }
                    }

                    div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                        span { style: "font-size: 0.72rem; font-weight: 600; color: #475569; text-transform: uppercase;", "Surface Variant" }
                        div { style: "display: flex; flex-wrap: wrap; gap: 0.35rem;",
                            for (lbl, v) in [
                                ("Default", QrCodeVariant::Default),
                                ("Card", QrCodeVariant::Card),
                                ("Bordered", QrCodeVariant::Bordered),
                                ("Minimal", QrCodeVariant::Minimal),
                            ] {
                                button {
                                    r#type: "button",
                                    style: if variant() == v { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                                    onclick: move |_| variant.set(v),
                                    "{lbl}"
                                }
                            }
                        }
                    }

                    div { style: "display: flex; flex-wrap: wrap; gap: 1rem;",
                        div { style: "display: flex; flex-direction: column; gap: 0.3rem;",
                            span { style: "font-size: 0.72rem; font-weight: 600; color: #475569; text-transform: uppercase;", "Size" }
                            div { style: "display: flex; gap: 0.3rem;",
                                for (lbl, sz) in [("Sm", QrCodeSize::Sm), ("Md", QrCodeSize::Md), ("Lg", QrCodeSize::Lg)] {
                                    button {
                                        r#type: "button",
                                        style: if size() == sz { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                                        onclick: move |_| size.set(sz),
                                        "{lbl}"
                                    }
                                }
                            }
                        }
                        div { style: "display: flex; flex-direction: column; gap: 0.3rem;",
                            span { style: "font-size: 0.72rem; font-weight: 600; color: #475569; text-transform: uppercase;", "Shape" }
                            div { style: "display: flex; gap: 0.3rem;",
                                for (lbl, sh) in [("Square", QrShape::Square), ("Rounded", QrShape::Rounded), ("Dots", QrShape::Dots)] {
                                    button {
                                        r#type: "button",
                                        style: if shape() == sh { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                                        onclick: move |_| shape.set(sh),
                                        "{lbl}"
                                    }
                                }
                            }
                        }
                    }

                    div { style: "display: flex; flex-wrap: wrap; gap: 1rem;",
                        div { style: "display: flex; flex-direction: column; gap: 0.3rem;",
                            span { style: "font-size: 0.72rem; font-weight: 600; color: #475569; text-transform: uppercase;", "Error Correction" }
                            div { style: "display: flex; gap: 0.3rem;",
                                for (lbl, lvl) in [
                                    ("L", QrErrorCorrection::Low),
                                    ("M", QrErrorCorrection::Medium),
                                    ("Q", QrErrorCorrection::Quartile),
                                    ("H", QrErrorCorrection::High),
                                ] {
                                    button {
                                        r#type: "button",
                                        style: if level() == lvl { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                                        onclick: move |_| level.set(lvl),
                                        "{lbl}"
                                    }
                                }
                            }
                        }
                        div { style: "display: flex; flex-direction: column; gap: 0.3rem;",
                            span { style: "font-size: 0.72rem; font-weight: 600; color: #475569; text-transform: uppercase;", "Timer Style" }
                            div { style: "display: flex; gap: 0.3rem;",
                                for (lbl, ts) in [
                                    ("Inline", QrTimerStyle::Inline),
                                    ("Badge", QrTimerStyle::FloatingBadge),
                                    ("Ring", QrTimerStyle::Ring),
                                ] {
                                    button {
                                        r#type: "button",
                                        style: if timer_style() == ts { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                                        onclick: move |_| timer_style.set(ts),
                                        "{lbl}"
                                    }
                                }
                            }
                        }
                    }

                    div { style: "display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center;",
                        button {
                            r#type: "button",
                            style: if show_overlay() { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                            onclick: move |_| show_overlay.toggle(),
                            if show_overlay() { "Hide Overlay" } else { "Show Overlay" }
                        }
                        button {
                            r#type: "button",
                            style: BTN_STYLE,
                            onclick: move |_| quiet_zone.set(if quiet_zone() == 4 { 2 } else { 4 }),
                            "Quiet Zone: {quiet_zone()}"
                        }
                        for (lbl, col) in [("Slate", "#0f172a"), ("Indigo", "#3730a3"), ("Emerald", "#047857")] {
                            button {
                                r#type: "button",
                                style: if fg_color() == col { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                                onclick: move |_| fg_color.set(col.to_string()),
                                "{lbl}"
                            }
                        }
                    }

                    div { style: "padding: 0.55rem 0.7rem; border-radius: 0.5rem; border: 1px solid #e2e8f0; background: #ffffff; font-family: ui-monospace, monospace; font-size: 0.7rem; color: #334155; word-break: break-all;",
                        "{current_payload}"
                    }
                    span { style: "font-size: 0.72rem; color: #64748b;", "{event_log}" }
                }
            }
        }
    }
}
