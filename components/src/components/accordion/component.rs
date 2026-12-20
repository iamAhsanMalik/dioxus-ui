use dioxus::prelude::*;
use dioxus_icons::lucide::ChevronDown;
use dioxus_primitives::Accordion;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/accordion/style.css")]
pub struct Styles;

/// Visual style variant for [`Accordion()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum AccordionVariant {
    /// Clean bottom hairline dividers (default).
    #[default]
    Default,
    /// Contained outer border around all items.
    Bordered,
    /// Separate floating cards with spacing between items.
    Separated,
    /// Borderless items with subtle hover surface.
    Ghost,
    /// Edge-to-edge full-width flush layout.
    Flush,
}

impl AccordionVariant {
    fn as_str(self) -> &'static str {
        match self {
            AccordionVariant::Default => "default",
            AccordionVariant::Bordered => "bordered",
            AccordionVariant::Separated => "separated",
            AccordionVariant::Ghost => "ghost",
            AccordionVariant::Flush => "flush",
        }
    }
}

/// Size preset for [`Accordion()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum AccordionSize {
    /// Compact density.
    Sm,
    /// Standard density (default).
    #[default]
    Md,
    /// Spacious density for FAQs and touch screens.
    Lg,
}

impl AccordionSize {
    fn as_str(self) -> &'static str {
        match self {
            AccordionSize::Sm => "sm",
            AccordionSize::Md => "md",
            AccordionSize::Lg => "lg",
        }
    }
}

/// Placement of the expand/collapse indicator in [`AccordionTrigger()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum AccordionIconPosition {
    /// Trailing chevron on the right (default).
    #[default]
    Right,
    /// Leading chevron on the left.
    Left,
    /// No built-in chevron (fully headless custom trigger content).
    None,
}

impl AccordionIconPosition {
    fn as_str(self) -> &'static str {
        match self {
            AccordionIconPosition::Right => "right",
            AccordionIconPosition::Left => "left",
            AccordionIconPosition::None => "none",
        }
    }
}

/// Props for the styled [`Accordion()`] component.
#[derive(Props, Clone, PartialEq)]
pub struct AccordionProps {
    /// Optional DOM id.
    #[props(default)]
    pub id: Option<String>,

    /// Allow multiple accordion items to be expanded simultaneously.
    #[props(default)]
    pub allow_multiple_open: ReadSignal<bool>,

    /// Disable the entire accordion.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Allow collapsing the last open item.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub collapsible: ReadSignal<bool>,

    /// Horizontal keyboard orientation.
    #[props(default)]
    pub horizontal: ReadSignal<bool>,

    /// Visual style variant.
    #[props(default)]
    pub variant: AccordionVariant,

    /// Size preset (`Sm`, `Md`, `Lg`).
    #[props(default)]
    pub size: AccordionSize,

    /// Default placement of the expand chevron (`Right`, `Left`, `None`).
    #[props(default)]
    pub icon_position: AccordionIconPosition,

    /// Expand to full container width instead of capping at `28rem`.
    #[props(default)]
    pub full_width: bool,

    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Accordion items.
    pub children: Element,
}

#[component]
pub fn Accordion(props: AccordionProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_accordion,
        "data-variant": props.variant.as_str(),
        "data-size": props.size.as_str(),
        "data-icon-position": props.icon_position.as_str(),
        "data-full-width": props.full_width || props.variant == AccordionVariant::Flush,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Accordion::Root {
            id: props.id,
            allow_multiple_open: props.allow_multiple_open,
            disabled: props.disabled,
            collapsible: props.collapsible,
            horizontal: props.horizontal,
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn AccordionItem(props: Accordion::ItemProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_accordion_item,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Accordion::Item {
            disabled: props.disabled,
            default_open: props.default_open,
            on_change: props.on_change,
            on_trigger_click: props.on_trigger_click,
            index: props.index,
            attributes: merged,
            {props.children}
        }
    }
}

/// Props for the styled [`AccordionTrigger()`] component.
#[derive(Props, Clone, PartialEq)]
pub struct AccordionTriggerProps {
    /// Optional DOM id.
    #[props(default)]
    pub id: Option<String>,

    /// Optional leading icon element.
    #[props(default)]
    pub icon: Option<Element>,

    /// Optional secondary subtitle line beneath the heading.
    #[props(default)]
    pub subtitle: Option<String>,

    /// Optional trailing badge/pill text.
    #[props(default)]
    pub badge: Option<String>,

    /// Optional custom expand/collapse icon (replaces the default `ChevronDown`).
    #[props(default)]
    pub expand_icon: Option<Element>,

    /// Optional per-trigger override for indicator position (`Right`, `Left`, `None`).
    #[props(default)]
    pub icon_position: Option<AccordionIconPosition>,

    /// Additional attributes applied to the trigger button.
    #[props(extends = GlobalAttributes)]
    #[props(extends = button)]
    pub attributes: Vec<Attribute>,

    /// Trigger heading content.
    pub children: Element,
}

#[component]
pub fn AccordionTrigger(props: AccordionTriggerProps) -> Element {
    let base = attributes!(button {
        class: Styles::dx_accordion_trigger,
        "data-trigger-icon-position": props.icon_position.map(|p| p.as_str()),
    });
    let merged = merge_attributes(vec![base, props.attributes]);
    let show_chevron = props.icon_position != Some(AccordionIconPosition::None);

    rsx! {
        Accordion::Trigger { id: props.id, attributes: merged,
            span { class: Styles::dx_accordion_trigger_main,
                if let Some(icon) = props.icon {
                    span { class: Styles::dx_accordion_leading_icon, aria_hidden: "true", {icon} }
                }
                span { class: Styles::dx_accordion_trigger_text,
                    span { class: Styles::dx_accordion_trigger_title, {props.children} }
                    if let Some(subtitle) = props.subtitle {
                        span { class: Styles::dx_accordion_trigger_subtitle, "{subtitle}" }
                    }
                }
            }
            if let Some(badge) = props.badge {
                span { class: Styles::dx_accordion_badge, "{badge}" }
            }
            if show_chevron {
                span { class: Styles::dx_accordion_expand_icon, aria_hidden: "true",
                    if let Some(custom_icon) = props.expand_icon {
                        {custom_icon}
                    } else {
                        ChevronDown {
                            size: "20px",
                            stroke: "var(--secondary-color-4)",
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn AccordionContent(props: Accordion::PanelProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_accordion_content,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Accordion::Panel { id: props.id, attributes: merged,
            div { class: Styles::dx_accordion_content_inner, {props.children} }
        }
    }
}
