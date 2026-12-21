//! Defines the Base UI-style switch primitives (`Root`, `Thumb`) alongside
//! backward-compatible `Root` and `Thumb` exports.

use crate::{data_flag, use_controlled};
use dioxus_core::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy)]
struct SwitchCtx {
    checked: Memo<bool>,
    disabled: ReadSignal<bool>,
}

/// The props for the [`Root`] component.
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// The controlled checked state of the switch.
    pub checked: ReadSignal<Option<bool>>,

    /// The default checked state when uncontrolled.
    #[props(default = false)]
    pub default_checked: bool,

    /// Whether the switch is disabled.
    #[props(default = ReadSignal::new(Signal::new(false)))]
    pub disabled: ReadSignal<bool>,

    /// Whether the switch is required in a form.
    #[props(default)]
    pub required: ReadSignal<bool>,

    /// The name attribute for form submission.
    #[props(default)]
    pub name: ReadSignal<String>,

    /// The value attribute for form submission.
    #[props(default = ReadSignal::new(Signal::new(String::from("on"))))]
    pub value: ReadSignal<String>,

    /// Callback fired when the checked state changes.
    #[props(default)]
    pub on_checked_change: Callback<bool>,

    /// Additional attributes to apply to the switch element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the switch component.
    pub children: Element,
}

/// # Root
///
/// The `Root` component is a toggle control that allows users to switch a state on or off.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Switch;
/// #[component]
/// fn Demo() -> Element {
///     let mut checked = use_signal(|| false);
///     rsx! {
///         Switch::Root {
///             checked: checked(),
///             aria_label: "Root Demo",
///             Switch::Thumb {}
///         }
///     }
/// }
/// ```
///
/// ## Styling
///
/// The [`Root`] component defines the following data attributes you can use to control styling:
/// - `data-state`: `checked` or `unchecked`.
/// - `data-checked` / `data-unchecked`: Base UI boolean state attributes.
/// - `data-disabled`: Indicates if the switch is disabled. Values are `true` or `false`.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (checked, set_checked) = use_controlled(
        props.checked,
        props.default_checked,
        props.on_checked_change,
    );

    use_context_provider(|| SwitchCtx {
        checked,
        disabled: props.disabled,
    });

    // safari and firefox on macos do not focus <button> on click by default
    let mut button_ref: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let is_checked = checked();

    rsx! {
        button {
            r#type: "button",
            role: "switch",
            value: props.value,
            aria_checked: is_checked,
            aria_required: props.required,
            disabled: props.disabled,
            "data-state": if is_checked { "checked" } else { "unchecked" },
            "data-checked": data_flag(is_checked),
            "data-unchecked": data_flag(!is_checked),
            "data-disabled": if (props.disabled)() { "true" } else { "false" },

            onmounted: move |evt| button_ref.set(Some(evt.data())),
            onclick: move |_| {
                let new_checked = !checked();
                set_checked.call(new_checked);
                if let Some(node) = button_ref() {
                    spawn(async move {
                        let _ = node.set_focus(true).await;
                    });
                }
            },

            // switches should only toggle on space, not enter
            onkeydown: move |e| {
                if e.key() == Key::Named(NamedKey::Enter) {
                    e.prevent_default();
                }
            },

            ..props.attributes,
            {props.children}
        }

        // hidden input for form submission
        input {
            r#type: "checkbox",
            aria_hidden: true,
            tabindex: -1,
            name: props.name,
            value: props.value,
            checked,
            required: props.required,
            disabled: props.disabled,
            style: "transform: translateX(-100%); position: absolute; pointer-events: none; opacity: 0; margin: 0; width: 0; height: 0;",
        }
    }
}

/// The props for the [`Thumb`] component.
#[derive(Props, Clone, PartialEq)]
pub struct ThumbProps {
    /// Additional attributes to apply to the thumb element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the thumb component.
    pub children: Element,
}

/// # Thumb
///
/// The `Thumb` component represents the visual thumb indicator that moves when the switch is toggled.
///
/// This must be used inside a [`Root`] (or [`Root`]) component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Switch;
/// #[component]
/// fn Demo() -> Element {
///     let mut checked = use_signal(|| false);
///     rsx! {
///         Switch::Root {
///             checked: checked(),
///             aria_label: "Root Demo",
///             Switch::Thumb {}
///         }
///     }
/// }
/// ```
#[component]
pub fn Thumb(props: ThumbProps) -> Element {
    let ctx = try_use_context::<SwitchCtx>();
    let is_checked = ctx.map(|c| (c.checked)()).unwrap_or(false);
    let is_disabled = ctx.map(|c| (c.disabled)()).unwrap_or(false);

    rsx! {
        span {
            "data-state": if is_checked { "checked" } else { "unchecked" },
            "data-checked": data_flag(is_checked),
            "data-unchecked": data_flag(!is_checked),
            "data-disabled": data_flag(is_disabled),
            ..props.attributes,
            {props.children}
        }
    }
}
