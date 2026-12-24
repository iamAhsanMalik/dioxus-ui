use dioxus::prelude::*;
use dioxus_components::qr_code::{
    render_qr_svg, QrCodeSize, QrCodeVariant, QrErrorCorrection, QrPayload, QrShape,
};
use dioxus_components::QrCode;

fn svg_data_uri(svg: &str) -> String {
    let mut encoded = String::with_capacity(svg.len() + 64);
    encoded.push_str("data:image/svg+xml;charset=utf-8,");
    for ch in svg.chars() {
        match ch {
            '#' => encoded.push_str("%23"),
            '<' => encoded.push_str("%3C"),
            '>' => encoded.push_str("%3E"),
            '"' => encoded.push_str("%22"),
            ' ' => encoded.push_str("%20"),
            '\n' => encoded.push_str("%0A"),
            _ => encoded.push(ch),
        }
    }
    encoded
}

#[component]
pub fn Demo() -> Element {
    let mut copied_label = use_signal(|| Option::<String>::None);

    let url_payload = "https://github.com/iamAhsanMalik/dioxus-ui".to_string();
    let wifi_payload = QrPayload::wifi("Adoreka-Studio-5G", "rust2026", "WPA");
    let vcard_payload = QrPayload::vcard("Ahsan Malik", "+60123456789", "ahsan@adoreka.io");

    let url_svg_href = svg_data_uri(&render_qr_svg(
        &url_payload,
        QrErrorCorrection::High,
        256,
        2,
        QrShape::Rounded,
        "#0f172a",
        "#ffffff",
    ));
    let wifi_svg_href = svg_data_uri(&render_qr_svg(
        &wifi_payload,
        QrErrorCorrection::High,
        256,
        2,
        QrShape::Dots,
        "#0f172a",
        "#ffffff",
    ));

    rsx! {
        div { class: "flex w-full max-w-4xl flex-col gap-3",
            div { class: "grid gap-4 md:grid-cols-3",
                // Scan to View URL
                div { class: "flex flex-col items-center gap-3 rounded-xl border border-border bg-surface-subtle p-4",
                    span { class: "text-sm font-semibold text-foreground", "Scan to View URL" }
                    QrCode::Root {
                        value: url_payload.clone(),
                        variant: QrCodeVariant::Card,
                        size: QrCodeSize::Sm,
                        level: QrErrorCorrection::High,
                        shape: QrShape::Rounded,
                        quiet_zone: 2u32,
                        aria_label: "GitHub repository URL QR code".to_string(),
                        QrCode::Frame {}
                        QrCode::Caption { "github.com/iamAhsanMalik/dioxus-ui" }
                        QrCode::Actions {
                            button {
                                r#type: "button",
                                class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                                onclick: move |_| copied_label.set(Some("Copied URL payload".to_string())),
                                "Copy Payload"
                            }
                            a {
                                class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                                href: "{url_svg_href}",
                                download: "dioxus-ui-url-qr.svg",
                                "Download SVG"
                            }
                        }
                    }
                }

                // Wi-Fi Share
                div { class: "flex flex-col items-center gap-3 rounded-xl border border-border bg-surface-subtle p-4",
                    span { class: "text-sm font-semibold text-foreground", "Wi-Fi Share" }
                    QrCode::Root {
                        value: wifi_payload,
                        variant: QrCodeVariant::Bordered,
                        size: QrCodeSize::Sm,
                        level: QrErrorCorrection::High,
                        shape: QrShape::Dots,
                        quiet_zone: 2u32,
                        aria_label: "Wi-Fi network QR code".to_string(),
                        QrCode::Frame {}
                        QrCode::Caption { "Adoreka-Studio-5G · WPA" }
                        QrCode::Actions {
                            button {
                                r#type: "button",
                                class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                                onclick: move |_| copied_label.set(Some("Copied Wi-Fi config".to_string())),
                                "Copy Wi-Fi"
                            }
                            a {
                                class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                                href: "{wifi_svg_href}",
                                download: "adoreka-wifi-qr.svg",
                                "Download SVG"
                            }
                        }
                    }
                }

                // vCard Contact Share
                div { class: "flex flex-col items-center gap-3 rounded-xl border border-border bg-surface-subtle p-4",
                    span { class: "text-sm font-semibold text-foreground", "vCard Contact" }
                    QrCode::Root {
                        value: vcard_payload,
                        variant: QrCodeVariant::Default,
                        size: QrCodeSize::Sm,
                        level: QrErrorCorrection::Medium,
                        shape: QrShape::Square,
                        quiet_zone: 2u32,
                        aria_label: "Contact vCard QR code".to_string(),
                        QrCode::Frame {}
                        QrCode::Caption { "Ahsan Malik · vCard 3.0" }
                    }
                }
            }
            if let Some(msg) = copied_label() {
                p { class: "text-xs text-foreground-subtle", "{msg}" }
            }
        }
    }
}
