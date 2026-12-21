//! Headless chat bubble primitive (`Bubble::Root`, `Avatar`, `Header`, `Content`, `Footer`,
//! `Typing`) with placement, visual variants, and streaming state attributes.

use crate::data_flag;
use dioxus_core::prelude::*;

/// Horizontal alignment of a chat bubble within a conversation stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BubblePlacement {
    /// Aligned to the inline start (typically incoming/assistant messages).
    #[default]
    Start,
    /// Aligned to the inline end (typically outgoing/user messages).
    End,
}

impl BubblePlacement {
    /// Returns the `data-placement` attribute value.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// Visual presentation style for a chat bubble.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BubbleVariant {
    /// Filled surface background.
    #[default]
    Filled,
    /// Transparent background with visible border.
    Outlined,
    /// Elevated shadow surface.
    Shadow,
    /// Minimal unstyled container.
    Borderless,
}

impl BubbleVariant {
    /// Returns the `data-variant` attribute value.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Filled => "filled",
            Self::Outlined => "outlined",
            Self::Shadow => "shadow",
            Self::Borderless => "borderless",
        }
    }
}

#[derive(Clone, Copy)]
struct BubbleContext {
    placement: ReadSignal<BubblePlacement>,
    variant: ReadSignal<BubbleVariant>,
    streaming: ReadSignal<bool>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Alignment of the bubble (`Start` or `End`). Defaults to [`BubblePlacement::Start`].
    #[props(default)]
    pub placement: ReadSignal<BubblePlacement>,

    /// Visual surface style. Defaults to [`BubbleVariant::Filled`].
    #[props(default)]
    pub variant: ReadSignal<BubbleVariant>,

    /// Whether the bubble content is actively streaming tokens.
    #[props(default)]
    pub streaming: ReadSignal<bool>,

    /// Additional HTML attributes applied to the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Bubble subcomponents (`Avatar`, `Header`, `Content`, `Footer`, `Typing`).
    pub children: Element,
}

/// Root chat bubble container (`role="article"`).
///
/// # Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Bubble;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Bubble::Root {
///             placement: Bubble::BubblePlacement::Start,
///             Bubble::Header { "Assistant" }
///             Bubble::Content { "Hello! How can I help today?" }
///             Bubble::Footer { "Just now" }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    use_context_provider(|| BubbleContext {
        placement: props.placement,
        variant: props.variant,
        streaming: props.streaming,
    });

    let placement = (props.placement)();
    let variant = (props.variant)();
    let streaming = (props.streaming)();

    rsx! {
        div {
            role: "article",
            aria_busy: streaming.then_some("true"),
            "data-bubble-root": "",
            "data-placement": placement.as_str(),
            "data-variant": variant.as_str(),
            "data-streaming": data_flag(streaming),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Avatar`].
#[derive(Props, Clone, PartialEq)]
pub struct AvatarProps {
    /// Additional HTML attributes applied to the avatar slot.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Avatar content (image, initials, or icon).
    pub children: Element,
}

/// Sender avatar slot inside [`Root`].
#[component]
pub fn Avatar(props: AvatarProps) -> Element {
    rsx! {
        div {
            "data-bubble-avatar": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Header`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderProps {
    /// Additional HTML attributes applied to the header slot.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Header content (sender name, model badge, timestamp).
    pub children: Element,
}

/// Header metadata row above [`Content`].
#[component]
pub fn Header(props: HeaderProps) -> Element {
    rsx! {
        div {
            "data-bubble-header": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Content`].
#[derive(Props, Clone, PartialEq)]
pub struct ContentProps {
    /// Additional HTML attributes applied to the bubble content surface.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Message body content.
    pub children: Element,
}

/// Primary bubble content surface inheriting placement, variant, and streaming state.
#[component]
pub fn Content(props: ContentProps) -> Element {
    let ctx = try_use_context::<BubbleContext>();
    let placement = ctx.map(|c| (c.placement)()).unwrap_or_default();
    let variant = ctx.map(|c| (c.variant)()).unwrap_or_default();
    let streaming = ctx.map(|c| (c.streaming)()).unwrap_or(false);

    rsx! {
        div {
            aria_live: streaming.then_some("polite"),
            "data-bubble-content": "",
            "data-placement": placement.as_str(),
            "data-variant": variant.as_str(),
            "data-streaming": data_flag(streaming),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Footer`].
#[derive(Props, Clone, PartialEq)]
pub struct FooterProps {
    /// Additional HTML attributes applied to the footer slot.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Footer content (timestamp, token count, actions).
    pub children: Element,
}

/// Footer row rendered below [`Content`].
#[component]
pub fn Footer(props: FooterProps) -> Element {
    rsx! {
        div {
            "data-bubble-footer": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Typing`].
#[derive(Props, Clone, PartialEq)]
pub struct TypingProps {
    /// Accessible status label announced to screen readers.
    #[props(default = "Assistant is typing".to_string())]
    pub label: String,

    /// Additional HTML attributes applied to the typing indicator.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Optional custom typing indicator markup; defaults to three animated dots.
    #[props(default)]
    pub children: Element,
}

/// Accessible typing / streaming indicator (`role="status"`).
#[component]
pub fn Typing(props: TypingProps) -> Element {
    let has_custom = props.children != VNode::empty();
    rsx! {
        div {
            role: "status",
            aria_label: "{props.label}",
            "data-bubble-typing": "",
            ..props.attributes,
            if has_custom {
                {props.children}
            } else {
                span { aria_hidden: "true", "data-bubble-dot": "" }
                span { aria_hidden: "true", "data-bubble-dot": "" }
                span { aria_hidden: "true", "data-bubble-dot": "" }
            }
        }
    }
}
