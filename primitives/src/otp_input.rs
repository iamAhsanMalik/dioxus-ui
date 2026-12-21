//! Headless one-time passcode / PIN input primitive (`OtpInput::Root`, `Group`, `Slot`, `Separator`).
//!
//! Uses a single accessible `<input>` overlay with visual character slots so mobile OTP autofill
//! (`autocomplete="one-time-code"`), clipboard paste, and keyboard navigation work natively
//! without `document::eval`.

use crate::{data_flag, use_controlled};
use dioxus_core::prelude::*;
use dioxus_html::input_data::keyboard_types::{Key, NamedKey};

/// Character validation pattern accepted by [`Root`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OtpPattern {
    /// ASCII digits `0..=9` only.
    #[default]
    Numeric,
    /// ASCII alphanumeric characters `0..=9`, `a..=z`, `A..=Z`.
    Alphanumeric,
    /// Any non-whitespace Unicode scalar value.
    Any,
}

impl OtpPattern {
    fn accepts(self, c: char) -> bool {
        match self {
            Self::Numeric => c.is_ascii_digit(),
            Self::Alphanumeric => c.is_ascii_alphanumeric(),
            Self::Any => !c.is_whitespace(),
        }
    }

    fn inputmode(self) -> &'static str {
        match self {
            Self::Numeric => "numeric",
            Self::Alphanumeric | Self::Any => "text",
        }
    }

    fn html_pattern(self) -> &'static str {
        match self {
            Self::Numeric => "[0-9]*",
            Self::Alphanumeric => "[A-Za-z0-9]*",
            Self::Any => ".*",
        }
    }
}

#[derive(Clone, Copy)]
struct OtpContext {
    value: Memo<String>,
    length: usize,
    focused: Signal<bool>,
    active_index: Signal<usize>,
    disabled: ReadSignal<bool>,
    masked: ReadSignal<bool>,
}

/// Filter and truncate raw input according to `pattern` and `max_len`.
pub(crate) fn sanitize_otp(raw: &str, pattern: OtpPattern, max_len: usize) -> String {
    raw.chars()
        .filter(|c| pattern.accepts(*c))
        .take(max_len)
        .collect()
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Total number of character slots (for example `6`).
    #[props(default = 6)]
    pub length: usize,

    /// Controlled OTP value.
    #[props(default)]
    pub value: ReadSignal<Option<String>>,

    /// Initial OTP value when uncontrolled.
    #[props(default)]
    pub default_value: String,

    /// Callback fired whenever the sanitized OTP string changes.
    #[props(default)]
    pub on_value_change: Callback<String>,

    /// Callback fired when the input reaches `length` characters.
    #[props(default)]
    pub on_complete: Callback<String>,

    /// Allowed character class. Defaults to [`OtpPattern::Numeric`].
    #[props(default)]
    pub pattern: OtpPattern,

    /// Mask entered characters like a password field.
    #[props(default)]
    pub masked: ReadSignal<bool>,

    /// Disable the input.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Mark the OTP input as invalid (`aria-invalid="true"`).
    #[props(default)]
    pub invalid: ReadSignal<bool>,

    /// Accessible label for the underlying input element.
    #[props(default = "One-time verification code".to_string())]
    pub aria_label: String,

    /// Optional form field name submitted with the hidden input.
    #[props(default)]
    pub name: ReadSignal<Option<String>>,

    /// Whether the OTP input is required for native form validation.
    #[props(default)]
    pub required: ReadSignal<bool>,

    /// Whether the OTP input is read-only.
    #[props(default)]
    pub read_only: ReadSignal<bool>,

    /// Additional HTML attributes applied to the outer container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Visual slot groups and separators ([`Group`], [`Slot`], [`Separator`]).
    pub children: Element,
}

/// Accessible one-time passcode / PIN input container.
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::OtpInput;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         OtpInput::Root {
///             length: 6,
///             OtpInput::Group {
///                 OtpInput::Slot { index: 0 }
///                 OtpInput::Slot { index: 1 }
///                 OtpInput::Slot { index: 2 }
///             }
///             OtpInput::Separator {}
///             OtpInput::Group {
///                 OtpInput::Slot { index: 3 }
///                 OtpInput::Slot { index: 4 }
///                 OtpInput::Slot { index: 5 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let length = props.length.max(1);
    let initial = sanitize_otp(&props.default_value, props.pattern, length);
    let (value, set_value) = use_controlled(props.value, initial, props.on_value_change);
    let mut focused = use_signal(|| false);
    let mut active_index = use_signal(|| 0usize);

    use_context_provider(|| OtpContext {
        value,
        length,
        focused,
        active_index,
        disabled: props.disabled,
        masked: props.masked,
    });

    let current = value();
    let is_disabled = (props.disabled)();
    let is_read_only = (props.read_only)();
    let is_invalid = (props.invalid)();
    let is_complete = current.chars().count() >= length;

    rsx! {
        div {
            style: "position:relative;display:inline-flex;align-items:center;",
            "data-otp-root": "",
            "data-disabled": data_flag(is_disabled),
            "data-invalid": data_flag(is_invalid),
            "data-complete": data_flag(is_complete),
            "data-focused": data_flag(focused()),
            ..props.attributes,
            input {
                r#type: if (props.masked)() { "password" } else { "text" },
                inputmode: props.pattern.inputmode(),
                pattern: props.pattern.html_pattern(),
                autocomplete: "one-time-code",
                name: (props.name)(),
                required: (props.required)(),
                readonly: is_read_only,
                aria_label: "{props.aria_label}",
                aria_invalid: is_invalid.then_some("true"),
                value: "{current}",
                disabled: is_disabled,
                style: "position:absolute;inset:0;width:100%;height:100%;opacity:0;cursor:text;z-index:1;font-size:max(16px,1rem);",
                onfocus: move |_| {
                    focused.set(true);
                    let len = value().chars().count();
                    active_index.set(len.min(length - 1));
                },
                onblur: move |_| {
                    focused.set(false);
                },
                oninput: move |evt| {
                    if is_disabled || is_read_only {
                        return;
                    }
                    let next = sanitize_otp(&evt.value(), props.pattern, length);
                    let next_len = next.chars().count();
                    active_index.set(next_len.min(length - 1));
                    set_value.call(next.clone());
                    if next_len == length {
                        props.on_complete.call(next);
                    }
                },
                onkeydown: move |evt| {
                    if is_disabled || is_read_only {
                        return;
                    }
                    match evt.key() {
                        Key::Named(NamedKey::ArrowLeft) => {
                            let cur = active_index();
                            active_index.set(cur.saturating_sub(1));
                        }
                        Key::Named(NamedKey::ArrowRight) => {
                            let cur = active_index();
                            let max_pos = value().chars().count().min(length - 1);
                            active_index.set((cur + 1).min(max_pos));
                        }
                        Key::Named(NamedKey::Home) => active_index.set(0),
                        Key::Named(NamedKey::End) => {
                            let max_pos = value().chars().count().min(length - 1);
                            active_index.set(max_pos);
                        }
                        _ => {}
                    }
                },
            }
            {props.children}
        }
    }
}

/// Props for [`Group`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupProps {
    /// Additional HTML attributes applied to the slot group container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Child [`Slot`] elements.
    pub children: Element,
}

/// Visual grouping container for adjacent [`Slot`] elements.
#[component]
pub fn Group(props: GroupProps) -> Element {
    rsx! {
        div {
            role: "group",
            "data-otp-group": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Slot`].
#[derive(Props, Clone, PartialEq)]
pub struct SlotProps {
    /// Zero-based index of this character slot.
    pub index: usize,

    /// Additional HTML attributes applied to the slot element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Individual character cell rendered inside [`Group`].
#[component]
pub fn Slot(props: SlotProps) -> Element {
    let ctx: OtpContext = use_context();
    let val = (ctx.value)();
    let ch = val.chars().nth(props.index);
    let is_filled = ch.is_some();
    let is_active =
        (ctx.focused)() && (ctx.active_index)() == props.index && props.index < ctx.length;
    let is_disabled = (ctx.disabled)();
    let display = match (ch, (ctx.masked)()) {
        (Some(_), true) => "•".to_string(),
        (Some(c), false) => c.to_string(),
        (None, _) => String::new(),
    };

    rsx! {
        div {
            aria_hidden: "true",
            "data-otp-slot": "",
            "data-index": "{props.index}",
            "data-active": data_flag(is_active),
            "data-filled": data_flag(is_filled),
            "data-disabled": data_flag(is_disabled),
            ..props.attributes,
            "{display}"
        }
    }
}

/// Props for [`Separator`].
#[derive(Props, Clone, PartialEq)]
pub struct SeparatorProps {
    /// Additional HTML attributes applied to the separator element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Optional custom separator markup (defaults to `"-"`).
    #[props(default)]
    pub children: Element,
}

/// Visual separator placed between [`Group`] sections.
#[component]
pub fn Separator(props: SeparatorProps) -> Element {
    let has_children = props.children != VNode::empty();
    rsx! {
        div {
            role: "separator",
            aria_hidden: "true",
            "data-otp-separator": "",
            ..props.attributes,
            if has_children {
                {props.children}
            } else {
                "-"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_respects_pattern_and_length() {
        assert_eq!(
            sanitize_otp("12a-34b5678", OtpPattern::Numeric, 6),
            "123456"
        );
        assert_eq!(
            sanitize_otp("a1-B2 c3", OtpPattern::Alphanumeric, 4),
            "a1B2"
        );
    }
}
