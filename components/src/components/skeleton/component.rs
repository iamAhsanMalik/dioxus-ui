use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SkeletonVariant {
    #[default]
    Rounded,
    Rectangular,
    Circular,
    Text,
}

impl SkeletonVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Rounded => "rounded",
            Self::Rectangular => "rectangular",
            Self::Circular => "circular",
            Self::Text => "text",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SkeletonAnimation {
    #[default]
    Shimmer,
    Pulse,
    None,
}

impl SkeletonAnimation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Shimmer => "shimmer",
            Self::Pulse => "pulse",
            Self::None => "none",
        }
    }
}

#[css_module("/src/components/skeleton/style.css")]
pub struct Styles;

#[component]
pub fn Skeleton(
    #[props(default)] variant: SkeletonVariant,
    #[props(default)] animation: SkeletonAnimation,
    #[props(default)] width: Option<String>,
    #[props(default)] height: Option<String>,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let mut inline_style = String::new();
    if let Some(w) = width {
        inline_style.push_str(&format!("width:{w};"));
    }
    if let Some(h) = height {
        inline_style.push_str(&format!("height:{h};"));
    }

    let base = attributes!(div {
        class: Styles::dx_skeleton,
        "aria-hidden": "true",
        "data-variant": variant.as_str(),
        "data-animation": animation.as_str(),
        style: if inline_style.is_empty() { None } else { Some(inline_style) },
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged }
    }
}

#[component]
pub fn SkeletonText(
    #[props(default = 3usize)] lines: usize,
    #[props(default)] animation: SkeletonAnimation,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let count = lines.max(1);
    let base = attributes!(div {
        class: Styles::dx_skeleton_text_stack,
        "aria-hidden": "true",
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged,
            for idx in 0..count {
                Skeleton {
                    key: "{idx}",
                    variant: SkeletonVariant::Text,
                    animation,
                    width: if idx + 1 == count && count > 1 { Some("65%".to_string()) } else { Some("100%".to_string()) },
                }
            }
        }
    }
}

#[component]
pub fn SkeletonCard(
    #[props(default = true)] show_media: bool,
    #[props(default = true)] show_avatar: bool,
    #[props(default)] animation: SkeletonAnimation,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_skeleton_card,
        "aria-hidden": "true",
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged,
            if show_media {
                Skeleton {
                    variant: SkeletonVariant::Rounded,
                    animation,
                    width: Some("100%".to_string()),
                    height: Some("9rem".to_string()),
                }
            }
            if show_avatar {
                div { class: Styles::dx_skeleton_row,
                    Skeleton {
                        variant: SkeletonVariant::Circular,
                        animation,
                        width: Some("2.5rem".to_string()),
                        height: Some("2.5rem".to_string()),
                    }
                    div { class: Styles::dx_skeleton_col,
                        Skeleton { variant: SkeletonVariant::Text, animation, width: Some("55%".to_string()) }
                        Skeleton { variant: SkeletonVariant::Text, animation, width: Some("35%".to_string()) }
                    }
                }
            }
            SkeletonText { lines: 3, animation }
        }
    }
}
