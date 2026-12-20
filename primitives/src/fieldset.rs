//! Accessible fieldset primitive for grouping related form fields with a legend.

use crate::{data_flag, use_id_or, use_unique_id};
use dioxus_core::prelude::*;

#[derive(Clone, Copy)]
struct FieldsetCtx {
    legend_id: Memo<String>,
    has_legend: Signal<bool>,
    disabled: ReadSignal<bool>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Optional ID for the legend element.
    #[props(default)]
    pub legend_id: ReadSignal<Option<String>>,

    /// Whether all fields in this fieldset are disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Whether the fieldset is in an invalid state (`aria-invalid="true"`).
    #[props(default)]
    pub invalid: ReadSignal<bool>,

    /// Additional attributes applied to the `<fieldset>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Fieldset contents (`Legend` and child fields).
    pub children: Element,
}

/// Groups related form controls under an accessible `<fieldset>` with a [`Legend`].
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::{Field, Fieldset};
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Fieldset::Root {
///             Fieldset::Legend { "Billing details" }
///             Field::Root {
///                 Field::Label { "Company" }
///                 Field::Control { placeholder: "Acme Inc." }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let gen_id = use_unique_id();
    let legend_id = use_id_or(gen_id, props.legend_id);
    let has_legend = use_signal(|| false);

    use_context_provider(|| FieldsetCtx {
        legend_id,
        has_legend,
        disabled: props.disabled,
    });

    let disabled = (props.disabled)();
    let invalid = (props.invalid)();
    let labelledby = if (props.legend_id)().is_some() || has_legend() {
        Some(legend_id())
    } else {
        None
    };

    rsx! {
        fieldset {
            disabled,
            aria_labelledby: labelledby,
            aria_invalid: invalid.then_some("true"),
            "data-disabled": data_flag(disabled),
            "data-invalid": data_flag(invalid),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Legend`].
#[derive(Props, Clone, PartialEq)]
pub struct LegendProps {
    /// Additional attributes applied to the `<legend>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Legend text or elements.
    pub children: Element,
}

/// Caption for a [`Root`] fieldset.
#[component]
pub fn Legend(props: LegendProps) -> Element {
    let mut ctx: FieldsetCtx = use_context();

    use_effect(move || {
        ctx.has_legend.set(true);
    });
    use_drop(move || {
        ctx.has_legend.set(false);
    });

    rsx! {
        legend {
            id: (ctx.legend_id)(),
            "data-disabled": data_flag((ctx.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}
