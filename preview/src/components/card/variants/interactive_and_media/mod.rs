use dioxus::prelude::*;
use dioxus_components::card::*;

const BTN_STYLE: &str = "padding: 0.25rem 0.65rem; border-radius: 0.375rem; border: 1px solid #cbd5e1; background: #ffffff; color: #0f172a; font-size: 0.72rem; font-weight: 500; cursor: pointer;";
const BTN_ACTIVE_STYLE: &str = "padding: 0.25rem 0.65rem; border-radius: 0.375rem; border: 1px solid #0f172a; background: #0f172a; color: #ffffff; font-size: 0.72rem; font-weight: 600; cursor: pointer;";

#[component]
pub fn Demo() -> Element {
    let mut variant = use_signal(|| CardVariant::Elevated);
    let mut padding = use_signal(|| CardPadding::Md);
    let mut orientation = use_signal(|| CardOrientation::Vertical);
    let mut selected = use_signal(|| false);
    let mut loading = use_signal(|| false);
    let mut disabled = use_signal(|| false);
    let mut inset_media = use_signal(|| false);

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem; width: 100%; max-width: 48rem;",
            div { style: "display: flex; flex-direction: column; gap: 0.6rem; padding: 0.9rem 1rem; border-radius: 0.75rem; border: 1px solid #e2e8f0; background: #f8fafc;",
                div { style: "display: flex; flex-wrap: wrap; gap: 0.35rem; align-items: center;",
                    span { style: "font-size: 0.72rem; font-weight: 600; color: #475569;", "Variant:" }
                    for (lbl, v) in [
                        ("Default", CardVariant::Default),
                        ("Elevated", CardVariant::Elevated),
                        ("Outline", CardVariant::Outline),
                        ("Ghost", CardVariant::Ghost),
                        ("Glass", CardVariant::Glass),
                        ("Filled", CardVariant::Filled),
                    ] {
                        button {
                            r#type: "button",
                            style: if variant() == v { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                            onclick: move |_| variant.set(v),
                            "{lbl}"
                        }
                    }
                }
                div { style: "display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center;",
                    div { style: "display: flex; gap: 0.3rem; align-items: center;",
                        span { style: "font-size: 0.72rem; font-weight: 600; color: #475569;", "Padding:" }
                        for (lbl, p) in [
                            ("None", CardPadding::None),
                            ("Sm", CardPadding::Sm),
                            ("Md", CardPadding::Md),
                            ("Lg", CardPadding::Lg),
                        ] {
                            button {
                                r#type: "button",
                                style: if padding() == p { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                                onclick: move |_| padding.set(p),
                                "{lbl}"
                            }
                        }
                    }
                    button {
                        r#type: "button",
                        style: BTN_STYLE,
                        onclick: move |_| {
                            orientation.set(if orientation() == CardOrientation::Vertical {
                                CardOrientation::Horizontal
                            } else {
                                CardOrientation::Vertical
                            });
                        },
                        if orientation() == CardOrientation::Vertical { "Layout: Vertical" } else { "Layout: Horizontal" }
                    }
                    button {
                        r#type: "button",
                        style: if inset_media() { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                        onclick: move |_| inset_media.toggle(),
                        if inset_media() { "Media: Inset" } else { "Media: Flush" }
                    }
                    button {
                        r#type: "button",
                        style: if loading() { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                        onclick: move |_| loading.toggle(),
                        "Loading"
                    }
                    button {
                        r#type: "button",
                        style: if disabled() { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                        onclick: move |_| disabled.toggle(),
                        "Disabled"
                    }
                }
            }

            Card {
                variant: variant(),
                padding: padding(),
                orientation: orientation(),
                accent: CardAccent::Top,
                accent_color: Some("#4f46e5".to_string()),
                selectable: true,
                selected: selected(),
                on_select: Some(EventHandler::new(move |next| selected.set(next))),
                collapsible: true,
                default_collapsed: false,
                loading: loading(),
                disabled: disabled(),
                CardMedia {
                    inset: inset_media(),
                    aspect_ratio: Some("16 / 9".to_string()),
                    overlay_top_left: Some(rsx! {
                        span { style: "padding: 0.2rem 0.5rem; border-radius: 9999px; background: rgba(15,23,42,0.75); color: #ffffff; font-size: 0.68rem; font-weight: 600;",
                            "LIVE"
                        }
                    }),
                    overlay_top_right: Some(rsx! {
                        span { style: "padding: 0.2rem 0.5rem; border-radius: 9999px; background: rgba(255,255,255,0.9); color: #0f172a; font-size: 0.68rem; font-weight: 600;",
                            if selected() { "Selected" } else { "Select" }
                        }
                    }),
                    overlay_bottom_left: Some(rsx! {
                        span { style: "padding: 0.15rem 0.45rem; border-radius: 0.375rem; background: rgba(15,23,42,0.7); color: #ffffff; font-size: 0.65rem;",
                            "16:9 Media Slot"
                        }
                    }),
                    overlay_bottom_right: Some(rsx! {
                        span { style: "padding: 0.15rem 0.45rem; border-radius: 0.375rem; background: rgba(79,70,229,0.9); color: #ffffff; font-size: 0.65rem; font-weight: 600;",
                            "v0.8"
                        }
                    }),
                    div { style: "width: 100%; height: 100%; min-height: 11rem; display: flex; align-items: center; justify-content: center; background: linear-gradient(135deg, #312e81 0%, #4f46e5 55%, #0ea5e9 100%); color: #ffffff; font-weight: 600; font-size: 0.95rem;",
                        "Dioxus Rich Media Surface"
                    }
                }
                CardBody {
                    CardHeader {
                        leading: Some(rsx! {
                            div { style: "width: 2rem; height: 2rem; border-radius: 0.5rem; background: #eef2ff; color: #4338ca; display: flex; align-items: center; justify-content: center; font-weight: 700; font-size: 0.75rem;",
                                "DX"
                            }
                        }),
                        border: true,
                        CardEyebrow { "Interactive Media Card" }
                        CardTitle { "Composable Card Architecture" }
                        CardDescription { "All 4 CardMedia overlays, leading slot, orientation, padding, and states." }
                        CardAction {
                            CardCollapseTrigger { "Collapse" }
                        }
                    }
                    CardContent {
                        CardTags {
                            span { style: "padding: 0.15rem 0.45rem; border-radius: 9999px; background: #f1f5f9; font-size: 0.68rem; color: #334155;", "Glass" }
                            span { style: "padding: 0.15rem 0.45rem; border-radius: 9999px; background: #f1f5f9; font-size: 0.68rem; color: #334155;", "Horizontal" }
                            span { style: "padding: 0.15rem 0.45rem; border-radius: 9999px; background: #f1f5f9; font-size: 0.68rem; color: #334155;", "Collapsible" }
                        }
                        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(140px, 1fr)); gap: 0.5rem;",
                            CardInset { variant: CardInsetVariant::Muted, "Muted inset block" }
                            CardInset { variant: CardInsetVariant::Outline, "Outline inset block" }
                            CardInset { variant: CardInsetVariant::Monospace, "cargo fmt --check" }
                        }
                    }
                    CardDivider {}
                    CardFooter { align: CardFooterAlign::Between, border: false,
                        span { style: "font-size: 0.72rem; color: #64748b;",
                            if selected() { "Selection active" } else { "Click card to select" }
                        }
                        CardActions { align: CardFooterAlign::End,
                            button { r#type: "button", style: BTN_STYLE, "Preview" }
                            button { r#type: "button", style: BTN_ACTIVE_STYLE, "Open" }
                        }
                    }
                }
            }

            div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr)); gap: 0.75rem;",
                Card {
                    variant: CardVariant::Outline,
                    href: Some("#card-link".to_string()),
                    target: Some("_self".to_string()),
                    CardHeader {
                        CardEyebrow { "Link Card (href)" }
                        CardTitle { "Documentation Hub" }
                        CardDescription { "Renders as an accessible <a> element when href is provided." }
                    }
                }
                Card {
                    variant: CardVariant::Filled,
                    collapsible: true,
                    default_collapsed: true,
                    CardHeader {
                        CardEyebrow { "default_collapsed: true" }
                        CardTitle { "Release Notes" }
                        CardAction {
                            CardCollapseTrigger { "Expand" }
                        }
                    }
                    CardContent {
                        p { style: "margin: 0; font-size: 0.75rem; color: #475569;",
                            "Expanded content revealed via CardCollapseTrigger."
                        }
                    }
                }
            }
        }
    }
}
