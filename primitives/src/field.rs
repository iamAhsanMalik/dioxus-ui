//! Accessible form field primitive linking a control, label, description, and validation error.

use crate::{data_flag, use_id_or, use_unique_id};
use dioxus_core::prelude::*;

#[derive(Clone, Copy)]
struct FieldCtx {
    control_id: Memo<String>,
    name: ReadSignal<Option<String>>,
    description_id: Memo<String>,
    error_id: Memo<String>,
    has_description: Signal<bool>,
    has_error: Signal<bool>,
    disabled: ReadSignal<bool>,
    invalid: ReadSignal<bool>,
    required: ReadSignal<bool>,
    dirty: Signal<bool>,
    touched: Signal<bool>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Optional ID applied to the field's control element.
    #[props(default)]
    pub id: ReadSignal<Option<String>>,

    /// Optional field name for form semantics.
    #[props(default)]
    pub name: ReadSignal<Option<String>>,

    /// Whether the field and its control are disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Whether the field is currently in an invalid state.
    #[props(default)]
    pub invalid: ReadSignal<bool>,

    /// Whether the field is required.
    #[props(default)]
    pub required: ReadSignal<bool>,

    /// Additional attributes applied to the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Field parts (`Label`, `Control`, `Description`, `Error`).
    pub children: Element,
}

/// Groups a form control with its label, description, and error message.
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Field;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Field::Root {
///             required: true,
///             Field::Label { "Email" }
///             Field::Control { placeholder: "you@example.com" }
///             Field::Description { "We will never share your email." }
///             Field::Error { "Please enter a valid email address." }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let base_id = use_unique_id();
    let control_id = use_id_or(base_id, props.id);
    let description_id = use_memo(move || format!("{}-description", control_id()));
    let error_id = use_memo(move || format!("{}-error", control_id()));
    let has_description = use_signal(|| false);
    let has_error = use_signal(|| false);
    let dirty = use_signal(|| false);
    let touched = use_signal(|| false);

    use_context_provider(|| FieldCtx {
        control_id,
        name: props.name,
        description_id,
        error_id,
        has_description,
        has_error,
        disabled: props.disabled,
        invalid: props.invalid,
        required: props.required,
        dirty,
        touched,
    });

    let disabled = (props.disabled)();
    let invalid = (props.invalid)();
    let required = (props.required)();

    rsx! {
        div {
            "data-field": "true",
            "data-disabled": data_flag(disabled),
            "data-invalid": data_flag(invalid),
            "data-valid": data_flag(!invalid),
            "data-required": data_flag(required),
            "data-dirty": data_flag(dirty()),
            "data-touched": data_flag(touched()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Label`].
#[derive(Props, Clone, PartialEq)]
pub struct LabelProps {
    /// Additional attributes applied to the label element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Label text or elements.
    pub children: Element,
}

/// Accessible `<label>` automatically bound to [`Control`] via `for`.
#[component]
pub fn Label(props: LabelProps) -> Element {
    let ctx: FieldCtx = use_context();
    let disabled = (ctx.disabled)();
    let invalid = (ctx.invalid)();
    let required = (ctx.required)();

    rsx! {
        label {
            r#for: (ctx.control_id)(),
            "data-disabled": data_flag(disabled),
            "data-invalid": data_flag(invalid),
            "data-required": data_flag(required),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Control`].
#[derive(Props, Clone, PartialEq)]
pub struct ControlProps {
    /// Controlled value for the input.
    #[props(default)]
    pub value: ReadSignal<Option<String>>,

    /// Default uncontrolled value.
    #[props(default)]
    pub default_value: String,

    /// Input type attribute (defaults to `"text"`).
    #[props(default = "text".to_string())]
    pub r#type: String,

    /// Optional placeholder text.
    #[props(default)]
    pub placeholder: Option<String>,

    /// Called when the input value changes.
    #[props(default)]
    pub on_value_change: Callback<String>,

    /// Additional attributes applied to the input element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Form input control wired to [`Root`] accessibility and validation attributes.
#[component]
pub fn Control(props: ControlProps) -> Element {
    let mut ctx: FieldCtx = use_context();
    let mut internal_value = use_signal(|| props.default_value.clone());

    let current_value = use_memo(move || {
        (props.value)()
            .clone()
            .unwrap_or_else(|| internal_value.cloned())
    });

    let described_by = use_memo(move || {
        let mut ids = Vec::new();
        if (ctx.has_description)() {
            ids.push((ctx.description_id)());
        }
        if (ctx.invalid)() && (ctx.has_error)() {
            ids.push((ctx.error_id)());
        }
        if ids.is_empty() {
            None
        } else {
            Some(ids.join(" "))
        }
    });

    let disabled = (ctx.disabled)();
    let invalid = (ctx.invalid)();
    let required = (ctx.required)();

    rsx! {
        input {
            id: (ctx.control_id)(),
            name: (ctx.name)(),
            r#type: props.r#type,
            value: current_value(),
            placeholder: props.placeholder,
            disabled,
            required,
            aria_invalid: invalid.then_some("true"),
            aria_required: required.then_some("true"),
            aria_describedby: described_by(),
            "data-disabled": data_flag(disabled),
            "data-invalid": data_flag(invalid),
            "data-valid": data_flag(!invalid),
            "data-dirty": data_flag((ctx.dirty)()),
            "data-touched": data_flag((ctx.touched)()),
            oninput: move |evt| {
                let next = evt.value();
                internal_value.set(next.clone());
                ctx.dirty.set(true);
                props.on_value_change.call(next);
            },
            onblur: move |_| {
                ctx.touched.set(true);
            },
            ..props.attributes,
        }
    }
}

/// Props for [`Description`].
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Additional attributes applied to the description element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Helper description content.
    pub children: Element,
}

/// Helper text automatically linked to [`Control`] via `aria-describedby`.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    let mut ctx: FieldCtx = use_context();
    use_hook(move || {
        ctx.has_description.set(true);
    });
    use_drop(move || {
        ctx.has_description.set(false);
    });

    rsx! {
        p {
            id: (ctx.description_id)(),
            "data-disabled": data_flag((ctx.disabled)()),
            "data-invalid": data_flag((ctx.invalid)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Error`].
#[derive(Props, Clone, PartialEq)]
pub struct ErrorProps {
    /// Render the error even when `Field::Root` is not marked `invalid`.
    #[props(default)]
    pub force_show: ReadSignal<bool>,

    /// Additional attributes applied to the error element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Validation error message.
    pub children: Element,
}

/// Validation error message shown when the field is invalid (or `force_show` is true).
#[component]
pub fn Error(props: ErrorProps) -> Element {
    let mut ctx: FieldCtx = use_context();
    use_hook(move || {
        ctx.has_error.set(true);
    });
    use_drop(move || {
        ctx.has_error.set(false);
    });

    let visible = (ctx.invalid)() || (props.force_show)();

    rsx! {
        if visible {
            p {
                id: (ctx.error_id)(),
                role: "alert",
                "data-invalid": "true",
                ..props.attributes,
                {props.children}
            }
        }
    }
}
