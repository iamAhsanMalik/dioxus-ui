//! Defines the Base UI-style checkbox primitives (`Root`, `Indicator`) alongside
//! backward-compatible `Root` and `Indicator` exports.

use crate::{data_flag, dom, use_controlled, use_unique_id};
use dioxus_core::prelude::*;
use std::ops::Not;
use std::rc::Rc;

/// The state of a [`Root`] component.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CheckboxState {
    /// The checkbox is checked.
    Checked,
    /// The checkbox is in an indeterminate state, meaning it is neither checked nor unchecked.
    Indeterminate,
    /// The checkbox is unchecked.
    Unchecked,
}

impl CheckboxState {
    fn to_aria_checked(self) -> &'static str {
        match self {
            CheckboxState::Checked => "true",
            CheckboxState::Indeterminate => "mixed",
            CheckboxState::Unchecked => "false",
        }
    }

    fn to_data_state(self) -> &'static str {
        match self {
            CheckboxState::Checked => "checked",
            CheckboxState::Indeterminate => "indeterminate",
            CheckboxState::Unchecked => "unchecked",
        }
    }
}

impl From<CheckboxState> for bool {
    fn from(value: CheckboxState) -> Self {
        !matches!(value, CheckboxState::Unchecked)
    }
}

impl Not for CheckboxState {
    type Output = Self;

    fn not(self) -> Self::Output {
        match self {
            Self::Unchecked => Self::Checked,
            _ => Self::Unchecked,
        }
    }
}

#[derive(Clone, Copy)]
struct CheckboxCtx {
    checked: Memo<CheckboxState>,
    disabled: ReadSignal<bool>,
}

/// The props for the [`Root`] component.
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// The controlled state of the checkbox.
    pub checked: ReadSignal<Option<CheckboxState>>,

    /// The default state of the checkbox when it is not controlled.
    #[props(default = CheckboxState::Unchecked)]
    pub default_checked: CheckboxState,

    /// Whether the checkbox is required in a form.
    #[props(default)]
    pub required: ReadSignal<bool>,

    /// Whether the checkbox is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// The name of the checkbox, used in forms.
    #[props(default)]
    pub name: ReadSignal<String>,

    /// The value of the checkbox, which can be used in forms.
    #[props(default = ReadSignal::new(Signal::new(String::from("on"))))]
    pub value: ReadSignal<String>,

    /// Callback that is called when the checked state changes.
    #[props(default)]
    pub on_checked_change: Callback<CheckboxState>,

    /// Additional attributes to apply to the checkbox element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children to render inside the checkbox.
    pub children: Element,
}

/// # Root
///
/// The `Root` component is a controlled checkbox input that allows users to toggle a state. It can be used in forms or standalone.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Checkbox;
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Checkbox::Root {
///             name: "tos-check",
///             aria_label: "Demo Root",
///             Checkbox::Indicator {
///                 "✅"
///             }
///         }
///     }
/// }
/// ```
///
/// ## Styling
///
/// The [`Root`] component defines the following data attributes you can use to control styling:
/// - `data-state`: `checked`, `indeterminate`, or `unchecked`.
/// - `data-checked` / `data-unchecked` / `data-indeterminate`: Base UI boolean state attributes.
/// - `data-disabled`: Indicates if the checkbox is disabled.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (checked, set_checked) = use_controlled(
        props.checked,
        props.default_checked,
        props.on_checked_change,
    );

    use_context_provider(|| CheckboxCtx {
        checked,
        disabled: props.disabled,
    });

    // safari and firefox on macos do not focus <button> on click by default
    let mut button_ref: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let state = checked();

    rsx! {
        button {
            r#type: "button",
            value: props.value,
            role: "checkbox",
            aria_checked: state.to_aria_checked(),
            aria_required: props.required,
            disabled: props.disabled,
            "data-state": state.to_data_state(),
            "data-checked": data_flag(state == CheckboxState::Checked),
            "data-unchecked": data_flag(state == CheckboxState::Unchecked),
            "data-indeterminate": data_flag(state == CheckboxState::Indeterminate),
            "data-disabled": props.disabled,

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

            // aria says only spacebar can change state of checkboxes
            onkeydown: move |e| {
                if e.key() == Key::Named(NamedKey::Enter) {
                    e.prevent_default();
                }
            },

            ..props.attributes,
            {props.children}
        }
        BubbleInput {
            checked: checked,
            required: props.required,
            name: props.name,
            value: props.value,
            disabled: props.disabled,
        }
    }
}

/// # Indicator
///
/// The indicator for the [`Root`] component, which visually represents the checkbox state. The
/// children will only be rendered when the checkbox is checked or indeterminate.
///
/// This must be used inside a [`Root`] (or [`Root`]) component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Checkbox;
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Checkbox::Root {
///             name: "tos-check",
///             aria_label: "Demo Root",
///             Checkbox::Indicator {
///                 "✅"
///             }
///         }
///     }
/// }
/// ```
///
/// ## Styling
///
/// The [`Indicator`] component defines the following data attributes you can use to control styling:
/// - `data-state`: `checked`, `indeterminate`, or `unchecked`.
/// - `data-checked` / `data-unchecked` / `data-indeterminate`: Base UI boolean state attributes.
/// - `data-disabled`: Indicates if the checkbox is disabled.
#[component]
pub fn Indicator(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx: CheckboxCtx = use_context();
    let checked = (ctx.checked)();

    rsx! {
        span {
            "data-state": checked.to_data_state(),
            "data-checked": data_flag(checked == CheckboxState::Checked),
            "data-unchecked": data_flag(checked == CheckboxState::Unchecked),
            "data-indeterminate": data_flag(checked == CheckboxState::Indeterminate),
            "data-disabled": ctx.disabled,
            ..attributes,

            if checked.into() {
                {children}
            }
        }
    }
}

#[component]
fn BubbleInput(
    checked: ReadSignal<CheckboxState>,
    #[props(extends = input)] attributes: Vec<Attribute>,
) -> Element {
    let id = use_unique_id();

    // sync the native input's checked and indeterminate properties via web-sys
    use_effect(move || {
        let state = checked();
        let is_checked = state != CheckboxState::Unchecked;
        let is_indeterminate = state == CheckboxState::Indeterminate;
        dom::sync_checkbox_input(&id(), is_checked, is_indeterminate);
    });

    rsx! {
        input {
            id,
            r#type: "checkbox",
            aria_hidden: "true",
            tabindex: "-1",
            position: "absolute",
            pointer_events: "none",
            opacity: "0",
            margin: "0",
            transform: "translateX(-100%)",
            checked: checked() != CheckboxState::Unchecked,
            ..attributes,
        }
    }
}
