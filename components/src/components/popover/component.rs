use dioxus::prelude::*;
use dioxus_icons::lucide::X;
use dioxus_primitives::{
    dioxus_attributes::attributes, merge_attributes, ContentAlign, ContentSide, Popover,
};

#[css_module("/src/components/popover/style.css")]
pub struct Styles;

/// Visual surface variant for [`PopoverContent()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum PopoverVariant {
    /// Standard bordered surface (default).
    #[default]
    Default,
    /// Deeper shadow elevation.
    Elevated,
    /// Frosted translucent glass surface.
    Glass,
}

impl PopoverVariant {
    fn as_str(self) -> &'static str {
        match self {
            PopoverVariant::Default => "default",
            PopoverVariant::Elevated => "elevated",
            PopoverVariant::Glass => "glass",
        }
    }
}

/// Width preset for [`PopoverContent()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum PopoverSize {
    /// Fits content with sensible min/max bounds (default).
    #[default]
    Auto,
    /// Compact popover (`14rem`).
    Sm,
    /// Medium popover (`20rem`).
    Md,
    /// Wide popover (`26rem`).
    Lg,
}

impl PopoverSize {
    fn as_str(self) -> &'static str {
        match self {
            PopoverSize::Auto => "auto",
            PopoverSize::Sm => "sm",
            PopoverSize::Md => "md",
            PopoverSize::Lg => "lg",
        }
    }
}

/// Alignment preset for [`PopoverFooter()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum PopoverFooterAlign {
    /// Right-aligned actions (default).
    #[default]
    End,
    /// Left-aligned actions.
    Start,
    /// Space-between (e.g. Reset on left, Apply on right).
    Between,
    /// Equal-width stretched buttons across the full footer width.
    Stretch,
}

impl PopoverFooterAlign {
    fn as_str(self) -> &'static str {
        match self {
            PopoverFooterAlign::End => "end",
            PopoverFooterAlign::Start => "start",
            PopoverFooterAlign::Between => "between",
            PopoverFooterAlign::Stretch => "stretch",
        }
    }
}

#[component]
pub fn PopoverRoot(props: Popover::RootProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_popover
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Popover::Root {
            is_modal: props.is_modal,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            id: props.id,
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn PopoverTrigger(props: Popover::TriggerProps) -> Element {
    let base = attributes!(button {
        class: Styles::dx_popover_trigger
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Popover::Trigger { attributes: merged, {props.children} }
    }
}

/// Props for [`PopoverContent()`].
#[derive(Props, Clone, PartialEq)]
pub struct PopoverContentProps {
    /// Optional DOM id.
    #[props(default)]
    pub id: ReadSignal<Option<String>>,

    /// Optional extra CSS class.
    #[props(default)]
    pub class: Option<String>,

    /// Placement side relative to trigger.
    #[props(default = ContentSide::Bottom)]
    pub side: ContentSide,

    /// Alignment relative to trigger.
    #[props(default = ContentAlign::Center)]
    pub align: ContentAlign,

    /// Surface style (`Default`, `Elevated`, `Glass`).
    #[props(default)]
    pub variant: PopoverVariant,

    /// Width preset (`Auto`, `Sm`, `Md`, `Lg`).
    #[props(default)]
    pub size: PopoverSize,

    /// Render a directional pointer arrow toward the trigger.
    #[props(default)]
    pub arrow: bool,

    /// Show a frosted loading spinner overlay over the popover content (great for async Popconfirm / filters).
    #[props(default)]
    pub loading: bool,

    /// Optional status text displayed beneath the loading spinner.
    #[props(default)]
    pub loading_text: Option<String>,

    /// Whether pressing Escape closes the popover. Defaults to `true`.
    #[props(default = true)]
    pub close_on_escape: bool,

    /// Whether clicking outside the popover closes it. Defaults to `true`.
    #[props(default = true)]
    pub close_on_outside_click: bool,

    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Popover content children.
    pub children: Element,
}

#[component]
pub fn PopoverContent(props: PopoverContentProps) -> Element {
    let class = if let Some(class) = props.class {
        format!("{} {}", Styles::dx_popover_content, class)
    } else {
        Styles::dx_popover_content.to_string()
    };

    let base = attributes!(div {
        "data-variant": props.variant.as_str(),
        "data-size": props.size.as_str(),
        "data-arrow": if props.arrow { "true" } else { "false" },
        "data-loading": if props.loading { "true" } else { "false" },
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Popover::Popup {
            class,
            id: props.id,
            side: props.side,
            align: props.align,
            close_on_escape: props.close_on_escape,
            close_on_outside_click: props.close_on_outside_click,
            attributes: merged,
            {props.children}
            if props.loading {
                div {
                    class: Styles::dx_popover_loading_overlay,
                    role: "status",
                    aria_live: "polite",
                    aria_busy: "true",
                    span { class: Styles::dx_popover_spinner, aria_hidden: "true" }
                    if let Some(text) = props.loading_text {
                        span { class: Styles::dx_popover_loading_text, "{text}" }
                    }
                }
            }
        }
    }
}

/// Accessible title heading slot inside [`PopoverContent()`].
#[component]
pub fn PopoverTitle(props: Popover::TitleProps) -> Element {
    let base = attributes!(h2 {
        class: Styles::dx_popover_title,
    });
    let merged = merge_attributes(vec![base, props.attributes]);
    rsx! {
        Popover::Title {
            id: props.id,
            attributes: merged,
            {props.children}
        }
    }
}

/// Accessible description slot inside [`PopoverContent()`].
#[component]
pub fn PopoverDescription(props: Popover::DescriptionProps) -> Element {
    let base = attributes!(p {
        class: Styles::dx_popover_description,
    });
    let merged = merge_attributes(vec![base, props.attributes]);
    rsx! {
        Popover::Description {
            id: props.id,
            attributes: merged,
            {props.children}
        }
    }
}

/// Header slot inside [`PopoverContent()`].
#[component]
pub fn PopoverHeader(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_popover_header,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { div { ..merged, {children} } }
}

/// Scrollable body slot inside [`PopoverContent()`].
#[component]
pub fn PopoverBody(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_popover_body,
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { div { ..merged, {children} } }
}

/// Footer actions slot inside [`PopoverContent()`] with alignment options.
#[component]
pub fn PopoverFooter(
    #[props(default)] align: PopoverFooterAlign,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_popover_footer,
        "data-align": align.as_str(),
    });
    let merged = merge_attributes(vec![base, attributes]);
    rsx! { div { ..merged, {children} } }
}

/// Close button slot inside [`PopoverContent()`].
#[component]
pub fn PopoverClose(
    #[props(default)] disabled: ReadSignal<bool>,
    #[props(default)] on_click: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)]
    #[props(extends = button)]
    attributes: Vec<Attribute>,
    #[props(default)] children: Element,
) -> Element {
    let base = attributes!(button {
        class: Styles::dx_popover_close,
    });
    let merged = merge_attributes(vec![base, attributes]);
    let has_children = children != VNode::empty();
    let onclick = Callback::new(move |evt: MouseEvent| {
        if let Some(cb) = &on_click {
            cb.call(evt);
        }
    });

    rsx! {
        Popover::Close {
            disabled,
            onclick,
            attributes: merged,
            if has_children {
                {children}
            } else {
                X { size: "0.95rem" }
            }
        }
    }
}
