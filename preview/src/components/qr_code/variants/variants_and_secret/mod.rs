use dioxus::prelude::*;
use dioxus_components::qr_code::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; align-items: flex-start; gap: 1.5rem;",
            QrCode {
                value: "https://selfima.com".to_string(),
                variant: QrCodeVariant::Card,
                size: QrCodeSize::Sm,
                shape: QrShape::Rounded,
                QrCodeFrame {}
                QrCodeCaption { "Rounded Card QR" }
            }
            QrCode {
                value: QrPayload::totp("Selfima", "ahsan@selfima.com", "JBSWY3DPEHPK3PXP"),
                variant: QrCodeVariant::Bordered,
                size: QrCodeSize::Sm,
                shape: QrShape::Dots,
                QrCodeFrame {}
                QrCodeSecretKey { secret: "JBSWY3DPEHPK3PXP".to_string() }
            }
        }
    }
}
