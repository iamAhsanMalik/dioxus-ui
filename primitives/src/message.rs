//! Headless chat message primitive (`Message::Root`, `Header`, `Author`, `Timestamp`,
//! `Content`, `Actions`, `Action`) with semantic role and delivery/streaming status.

use crate::data_flag;
use dioxus_core::prelude::*;

/// Semantic author role of a chat message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MessageRole {
    /// End-user prompt or reply.
    User,
    /// AI assistant or agent response.
    #[default]
    Assistant,
    /// System notice or instruction.
    System,
    /// Tool call or tool output message.
    Tool,
}

impl MessageRole {
    /// Returns the `data-role` attribute string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Assistant => "assistant",
            Self::System => "system",
            Self::Tool => "tool",
        }
    }
}

/// Delivery or generation lifecycle status of a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MessageStatus {
    /// Queued or in-flight to the server.
    Sending,
    /// Actively streaming generated tokens.
    Streaming,
    /// Delivered and finalized.
    #[default]
    Sent,
    /// Delivery or generation failed.
    Error,
}

impl MessageStatus {
    /// Returns the `data-status` attribute string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Sending => "sending",
            Self::Streaming => "streaming",
            Self::Sent => "sent",
            Self::Error => "error",
        }
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Author role (`User`, `Assistant`, `System`, `Tool`).
    #[props(default)]
    pub role: ReadSignal<MessageRole>,

    /// Delivery/streaming status.
    #[props(default)]
    pub status: ReadSignal<MessageStatus>,

    /// Additional HTML attributes applied to the root `<article>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Message parts (`Header`, `Content`, `Actions`).
    pub children: Element,
}

/// Semantic chat message container (`<article>`).
///
/// # Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Message;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Message::Root {
///             role: Message::MessageRole::Assistant,
///             status: Message::MessageStatus::Sent,
///             Message::Header {
///                 Message::Author { "Gemini" }
///                 Message::Timestamp { "10:42 AM" }
///             }
///             Message::Content { "All 210 tests passed." }
///             Message::Actions {
///                 Message::Action { aria_label: "Copy message", "Copy" }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let role = (props.role)();
    let status = (props.status)();
    let busy = matches!(status, MessageStatus::Sending | MessageStatus::Streaming);

    let is_streaming = status == MessageStatus::Streaming;
    let is_error = status == MessageStatus::Error;

    rsx! {
        article {
            role: is_error.then_some("alert"),
            aria_live: is_streaming.then_some("polite"),
            aria_busy: busy.then_some("true"),
            "data-message-root": "",
            "data-role": role.as_str(),
            "data-status": status.as_str(),
            "data-streaming": data_flag(is_streaming),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Header`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderProps {
    /// Additional HTML attributes applied to the header container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Author and timestamp children.
    pub children: Element,
}

/// Metadata header row for a chat message.
#[component]
pub fn Header(props: HeaderProps) -> Element {
    rsx! {
        header {
            "data-message-header": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Author`].
#[derive(Props, Clone, PartialEq)]
pub struct AuthorProps {
    /// Additional HTML attributes applied to the author label.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Sender display name.
    pub children: Element,
}

/// Sender display name element.
#[component]
pub fn Author(props: AuthorProps) -> Element {
    rsx! {
        span {
            "data-message-author": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Timestamp`].
#[derive(Props, Clone, PartialEq)]
pub struct TimestampProps {
    /// Optional ISO-8601 `datetime` attribute value.
    #[props(default)]
    pub datetime: Option<String>,

    /// Additional HTML attributes applied to the `<time>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Formatted timestamp text.
    pub children: Element,
}

/// Semantic `<time>` timestamp element for a message.
#[component]
pub fn Timestamp(props: TimestampProps) -> Element {
    rsx! {
        time {
            datetime: props.datetime,
            "data-message-timestamp": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Content`].
#[derive(Props, Clone, PartialEq)]
pub struct ContentProps {
    /// Additional HTML attributes applied to the content body.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Message text, rich content, or attachments.
    pub children: Element,
}

/// Primary message content body.
#[component]
pub fn Content(props: ContentProps) -> Element {
    rsx! {
        div {
            "data-message-content": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Actions`].
#[derive(Props, Clone, PartialEq)]
pub struct ActionsProps {
    /// Accessible label for the action toolbar.
    #[props(default = "Message actions".to_string())]
    pub aria_label: String,

    /// Additional HTML attributes applied to the action toolbar.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// [`Action()`] buttons.
    pub children: Element,
}

/// Toolbar row for message actions (`role="toolbar"`).
#[component]
pub fn Actions(props: ActionsProps) -> Element {
    rsx! {
        div {
            role: "toolbar",
            aria_label: "{props.aria_label}",
            "data-message-actions": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Action()`].
#[derive(Props, Clone, PartialEq)]
pub struct ActionProps {
    /// Whether this action button is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Optional accessible label.
    #[props(default)]
    pub aria_label: Option<String>,

    /// Click callback.
    #[props(default)]
    pub onclick: Callback<MouseEvent>,

    /// Additional HTML attributes applied to the button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Button label or icon.
    pub children: Element,
}

/// Interactive action button inside [`Actions`] (e.g., Copy, Retry, Feedback).
#[component]
pub fn Action(props: ActionProps) -> Element {
    let disabled = (props.disabled)();
    rsx! {
        button {
            r#type: "button",
            disabled,
            aria_label: props.aria_label,
            "data-message-action": "",
            "data-disabled": data_flag(disabled),
            onclick: move |evt| {
                if !disabled {
                    props.onclick.call(evt);
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}
