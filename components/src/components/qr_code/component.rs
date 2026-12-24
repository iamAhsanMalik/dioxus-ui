use dioxus::prelude::*;
pub use dioxus_primitives::QrCode::{
    encode_code128_bars, encode_qr_matrix, render_code128_svg, render_qr_svg, QrErrorCorrection,
    QrMatrix, QrPayload, QrShape, QrStatus, QrTimerStyle,
};
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes, QrCode as Primitive};

#[css_module("/src/components/qr_code/style.css")]
pub struct Styles;

/// Visual surface variants for [`QrCode`].
#[derive(Copy, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum QrCodeVariant {
    #[default]
    Default,
    Card,
    Bordered,
    Minimal,
}

impl QrCodeVariant {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Card => "card",
            Self::Bordered => "bordered",
            Self::Minimal => "minimal",
        }
    }
}

/// Size presets for [`QrCode`].
#[derive(Copy, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum QrCodeSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl QrCodeSize {
    pub fn px(&self) -> u32 {
        match self {
            Self::Sm => 128,
            Self::Md => 192,
            Self::Lg => 256,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

#[component]
pub fn QrCode(
    value: ReadSignal<String>,
    #[props(default)] variant: QrCodeVariant,
    #[props(default)] size: QrCodeSize,
    #[props(default)] level: ReadSignal<QrErrorCorrection>,
    #[props(default)] shape: ReadSignal<QrShape>,
    #[props(default)] status: ReadSignal<QrStatus>,
    #[props(default)] expires_in_secs: ReadSignal<Option<u32>>,
    #[props(default)] on_refresh: Callback<()>,
    #[props(default)] on_expire: Callback<()>,
    #[props(default)] on_unlock: Callback<String>,
    #[props(default = 60)] total_secs: u32,
    #[props(default = ReadSignal::new(Signal::new(4)))] quiet_zone: ReadSignal<u32>,
    #[props(default = ReadSignal::new(Signal::new("#0f172a".to_string())))] fg_color: ReadSignal<
        String,
    >,
    #[props(default = ReadSignal::new(Signal::new("#ffffff".to_string())))] bg_color: ReadSignal<
        String,
    >,
    #[props(default = "QR code".to_string())] aria_label: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    #[props(default)] children: Option<Element>,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_qr_code,
        "data-variant": variant.as_str(),
        "data-size": size.as_str(),
    });
    let merged = merge_attributes(vec![base, attributes]);

    let inner = children.unwrap_or_else(|| {
        rsx! {
            QrCodeFrame {}
            QrCodeStatusOverlay {}
            QrCodeTimer {}
        }
    });

    rsx! {
        Primitive::Root {
            value,
            level,
            size: size.px(),
            quiet_zone,
            shape,
            status,
            expires_in_secs,
            on_refresh,
            on_expire,
            on_unlock,
            total_secs,
            fg_color,
            bg_color,
            aria_label,
            attributes: merged,
            div { class: Styles::dx_qr_stage,
                {inner}
            }
        }
    }
}

#[component]
pub fn QrCodeFrame(props: Primitive::FrameProps) -> Element {
    let base = attributes!(svg {
        class: Styles::dx_qr_frame,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Primitive::Frame { attributes: merged }
    }
}

#[component]
pub fn QrCodeOverlay(props: Primitive::OverlayProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_qr_overlay,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Primitive::Overlay {
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn QrCodeStatusOverlay(props: Primitive::StatusOverlayProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_qr_status_overlay,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Primitive::StatusOverlay {
            refresh_label: props.refresh_label,
            passcode_placeholder: props.passcode_placeholder,
            unlock_label: props.unlock_label,
            attributes: merged,
            children: props.children,
        }
    }
}

#[component]
pub fn QrCodeTimer(props: Primitive::TimerProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_qr_timer,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Primitive::Timer {
            style: props.style,
            prefix: props.prefix,
            unit: props.unit,
            expired_label: props.expired_label,
            label: props.label,
            radius: props.radius,
            children: props.children,
            attributes: merged,
        }
    }
}

#[component]
pub fn QrCodeCaption(props: Primitive::CaptionProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_qr_caption,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Primitive::Caption {
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn QrCodeActions(props: Primitive::ActionsProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_qr_actions,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Primitive::Actions {
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn QrCodeBarcode(props: Primitive::BarcodeProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_qr_barcode,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Primitive::Barcode {
            value: props.value,
            height: props.height,
            show_value: props.show_value,
            aria_label: props.aria_label,
            attributes: merged,
        }
    }
}

#[component]
pub fn QrCodeSecretKey(props: Primitive::SecretKeyProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_qr_secret_key,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Primitive::SecretKey {
            secret: props.secret,
            default_masked: props.default_masked,
            attributes: merged,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styled_qr_code_renders_variants_expiry_timer_and_status_overlay() {
        #[component]
        fn App() -> Element {
            rsx! {
                QrCode {
                    value: QrPayload::wifi("Adoreka-5G", "secret123", "WPA"),
                    variant: QrCodeVariant::Card,
                    size: QrCodeSize::Md,
                    level: QrErrorCorrection::High,
                    shape: QrShape::Dots,
                    status: QrStatus::Expired,
                    expires_in_secs: Some(0),
                    QrCodeFrame {}
                    QrCodeOverlay { "DX" }
                    QrCodeStatusOverlay { refresh_label: "Regenerate" }
                    QrCodeTimer {}
                    QrCodeCaption { "Pair remote controller" }
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains(r#"data-variant="card""#));
        assert!(html.contains(r#"data-status="expired""#));
        assert!(html.contains("Regenerate"));
        assert!(html.contains(r#"role="timer""#));
        assert!(html.contains("Pair remote controller"));
    }
}
