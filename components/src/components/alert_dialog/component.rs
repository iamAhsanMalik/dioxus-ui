use dioxus::prelude::*;
use dioxus_primitives::AlertDialog;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/alert_dialog/style.css")]
pub struct Styles;

/// Semantic intent for [`AlertDialog()`] controlling action button and icon accent colors.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum AlertDialogIntent {
    /// Destructive action styling (red accent, default for backwards compatibility).
    #[default]
    Destructive,
    /// Warning/caution confirmation styling.
    Warning,
    /// Informational confirmation styling.
    Info,
    /// Positive/success confirmation styling.
    Success,
    /// Neutral primary confirmation styling.
    Default,
}

impl AlertDialogIntent {
    fn as_str(self) -> &'static str {
        match self {
            AlertDialogIntent::Destructive => "destructive",
            AlertDialogIntent::Warning => "warning",
            AlertDialogIntent::Info => "info",
            AlertDialogIntent::Success => "success",
            AlertDialogIntent::Default => "default",
        }
    }
}

/// Width preset for [`AlertDialog()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum AlertDialogSize {
    /// Compact alert (`24rem`).
    Sm,
    /// Standard alert (`32rem`, default).
    #[default]
    Md,
    /// Wide alert (`40rem`).
    Lg,
}

impl AlertDialogSize {
    fn as_str(self) -> &'static str {
        match self {
            AlertDialogSize::Sm => "sm",
            AlertDialogSize::Md => "md",
            AlertDialogSize::Lg => "lg",
        }
    }
}

/// Button layout preset for [`AlertDialogActions()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum AlertDialogActionsLayout {
    /// Right-aligned horizontal row on desktop, stacked on mobile (default).
    #[default]
    End,
    /// Equal 50/50 full-width buttons side-by-side.
    Stretch,
    /// Full-width vertically stacked buttons (primary on top).
    Stacked,
}

impl AlertDialogActionsLayout {
    fn as_str(self) -> &'static str {
        match self {
            AlertDialogActionsLayout::End => "end",
            AlertDialogActionsLayout::Stretch => "stretch",
            AlertDialogActionsLayout::Stacked => "stacked",
        }
    }
}

/// Props for the styled [`AlertDialog()`] component.
#[derive(Props, Clone, PartialEq)]
pub struct AlertDialogProps {
    /// Optional DOM id.
    #[props(default)]
    pub id: ReadSignal<Option<String>>,

    /// Controlled open state.
    #[props(default)]
    pub open: ReadSignal<Option<bool>>,

    /// Default open state when uncontrolled.
    #[props(default)]
    pub default_open: bool,

    /// Callback fired when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,

    /// Semantic intent (`Destructive`, `Warning`, `Info`, `Success`, `Default`).
    #[props(default)]
    pub intent: AlertDialogIntent,

    /// Width preset (`Sm`, `Md`, `Lg`).
    #[props(default)]
    pub size: AlertDialogSize,

    /// Apply frosted backdrop blur behind the alert dialog.
    #[props(default)]
    pub blur_backdrop: bool,

    /// Additional HTML attributes applied to the root backdrop.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Alert dialog children.
    pub children: Element,
}

#[component]
pub fn AlertDialog(props: AlertDialogProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_alert_dialog_backdrop,
        "data-intent": props.intent.as_str(),
        "data-size": props.size.as_str(),
        "data-blur": if props.blur_backdrop { "true" } else { "false" },
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        AlertDialog::Root {
            id: props.id,
            default_open: props.default_open,
            open: props.open,
            on_open_change: props.on_open_change,
            attributes: merged,
            AlertDialog::Popup {
                class: Styles::dx_alert_dialog.to_string(),
                {props.children}
            }
        }
    }
}

/// Optional header layout with a semantic icon badge next to the title & description.
#[component]
pub fn AlertDialogHeader(
    #[props(default)] icon: Option<Element>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_alert_dialog_header,
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged,
            if let Some(icon_el) = icon {
                div { class: Styles::dx_alert_dialog_icon, aria_hidden: "true", {icon_el} }
            }
            div { class: Styles::dx_alert_dialog_header_text, {children} }
        }
    }
}

#[component]
pub fn AlertDialogTitle(props: AlertDialog::TitleProps) -> Element {
    rsx! {
        AlertDialog::Title {
            class: Styles::dx_alert_dialog_title,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn AlertDialogDescription(props: AlertDialog::DescriptionProps) -> Element {
    rsx! {
        AlertDialog::Description {
            class: Styles::dx_alert_dialog_description,
            attributes: props.attributes,
            {props.children}
        }
    }
}

/// Optional GitHub-style typed confirmation input guard inside [`AlertDialog()`].
///
/// Fires `on_match_change(true)` when the typed text matches `expected` exactly.
#[derive(Props, Clone, PartialEq)]
pub struct AlertDialogConfirmInputProps {
    /// Exact string the user must type to enable confirmation (e.g. `"DELETE"`).
    pub expected: String,

    /// Optional prompt label rendered above the input.
    #[props(default)]
    pub label: Option<String>,

    /// Optional placeholder override (defaults to `expected`).
    #[props(default)]
    pub placeholder: Option<String>,

    /// Controlled input value (optional; uncontrolled internal signal used if `None`).
    #[props(default)]
    pub value: Option<String>,

    /// Fires with `true` when input matches `expected`, `false` otherwise.
    #[props(default)]
    pub on_match_change: Option<Callback<bool>>,

    /// Fires with the raw input text on every change.
    #[props(default)]
    pub on_input: Option<Callback<String>>,

    /// Additional HTML attributes applied to the wrapper.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[component]
pub fn AlertDialogConfirmInput(props: AlertDialogConfirmInputProps) -> Element {
    let mut internal = use_signal(String::new);
    let current = match props.value.clone() {
        Some(v) => v,
        None => internal(),
    };
    let matched = current == props.expected;
    let placeholder_text = props
        .placeholder
        .clone()
        .unwrap_or_else(|| props.expected.clone());
    let expected_for_cb = props.expected.clone();
    let on_match_change = props.on_match_change;
    let on_input = props.on_input;

    let base = attributes!(div {
        class: Styles::dx_alert_dialog_confirm,
        "data-matched": if matched { "true" } else { "false" },
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        div { ..merged,
            label { class: Styles::dx_alert_dialog_confirm_label,
                if let Some(lbl) = props.label {
                    "{lbl}"
                } else {
                    span { "Type " }
                    code { class: Styles::dx_alert_dialog_confirm_code, "{props.expected}" }
                    span { " to confirm" }
                }
            }
            input {
                r#type: "text",
                class: Styles::dx_alert_dialog_confirm_input,
                value: "{current}",
                placeholder: "{placeholder_text}",
                autocomplete: "off",
                spellcheck: "false",
                oninput: move |evt| {
                    let next = evt.value();
                    internal.set(next.clone());
                    if let Some(cb) = &on_input {
                        cb.call(next.clone());
                    }
                    if let Some(cb) = &on_match_change {
                        cb.call(next == expected_for_cb);
                    }
                },
            }
        }
    }
}

/// Footer container pairing an optional left slot (e.g. "Don't ask again" checkbox) with actions.
#[component]
pub fn AlertDialogFooter(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_alert_dialog_footer,
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged, {children} }
    }
}

/// Props for [`AlertDialogActions()`] supporting `End`, `Stretch` (50/50 full-width), and `Stacked`.
#[derive(Props, Clone, PartialEq)]
pub struct AlertDialogActionsProps {
    /// Action button layout (`End`, `Stretch`, `Stacked`).
    #[props(default)]
    pub layout: AlertDialogActionsLayout,

    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Action buttons.
    pub children: Element,
}

#[component]
pub fn AlertDialogActions(props: AlertDialogActionsProps) -> Element {
    let base = attributes!(div {
        "data-layout": props.layout.as_str(),
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        AlertDialog::Actions {
            class: Styles::dx_alert_dialog_actions,
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn AlertDialogCancel(props: AlertDialog::CloseProps) -> Element {
    rsx! {
        AlertDialog::Close {
            on_click: props.on_click,
            class: Styles::dx_alert_dialog_cancel,
            attributes: props.attributes,
            {props.children}
        }
    }
}

/// Props for [`AlertDialogAction()`] supporting async `loading` & `disabled` states.
#[derive(Props, Clone, PartialEq)]
pub struct AlertDialogActionProps {
    /// Optional click handler.
    #[props(default)]
    pub on_click: Option<Callback<MouseEvent>>,

    /// Show inline spinner and disable clicks while an async action is running.
    #[props(default)]
    pub loading: bool,

    /// Optional replacement label shown while `loading` is `true`.
    #[props(default)]
    pub loading_text: Option<String>,

    /// Disable the action button.
    #[props(default)]
    pub disabled: bool,

    /// Additional attributes applied to the button.
    #[props(extends = GlobalAttributes)]
    #[props(extends = button)]
    pub attributes: Vec<Attribute>,

    /// Button label content.
    pub children: Element,
}

#[component]
pub fn AlertDialogAction(props: AlertDialogActionProps) -> Element {
    let is_disabled = props.disabled || props.loading;
    let base = attributes!(button {
        class: Styles::dx_alert_dialog_action,
        "data-loading": if props.loading { "true" } else { "false" },
        disabled: is_disabled,
        aria_busy: if props.loading { Some("true") } else { None },
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        AlertDialog::Action {
            prevent_auto_close: props.loading,
            on_click: if is_disabled { None } else { props.on_click },
            attributes: merged,
            if props.loading {
                span { class: Styles::dx_alert_dialog_spinner, aria_hidden: "true" }
                if let Some(text) = props.loading_text {
                    "{text}"
                } else {
                    {props.children}
                }
            } else {
                {props.children}
            }
        }
    }
}
