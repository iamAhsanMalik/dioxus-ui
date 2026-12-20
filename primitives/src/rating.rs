//! Headless interactive star/score rating primitive (`Rating::Root`, `Rating::Item`).

use crate::{data_flag, use_controlled};
use dioxus_core::prelude::*;
use dioxus_html::input_data::keyboard_types::{Key, NamedKey};

#[derive(Clone, Copy)]
struct RatingContext {
    value: Memo<f64>,
    set_value: Callback<f64>,
    hovered: Signal<Option<f64>>,
    max: usize,
    step: f64,
    allow_clear: bool,
    disabled: ReadSignal<bool>,
    read_only: ReadSignal<bool>,
}

/// Clamp and snap a rating value to the nearest `step` within `0.0..=max`.
pub(crate) fn clamp_rating(value: f64, max: usize, step: f64) -> f64 {
    if !value.is_finite() {
        return 0.0;
    }
    let step = if step.is_finite() && step > 0.0 {
        step
    } else {
        1.0
    };
    let max_f = max as f64;
    let clamped = value.clamp(0.0, max_f);
    ((clamped / step).round() * step).clamp(0.0, max_f)
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Maximum rating score (number of items). Defaults to `5`.
    #[props(default = 5)]
    pub max: usize,

    /// Controlled rating value.
    #[props(default)]
    pub value: ReadSignal<Option<f64>>,

    /// Initial rating value when uncontrolled.
    #[props(default = 0.0)]
    pub default_value: f64,

    /// Callback invoked whenever the rating value changes.
    #[props(default)]
    pub on_value_change: Callback<f64>,

    /// Increment step (`1.0` for whole stars, `0.5` for half stars).
    #[props(default = 1.0)]
    pub step: f64,

    /// Clicking the currently selected rating resets it to `0.0`.
    #[props(default)]
    pub allow_clear: bool,

    /// Prevent user interaction while keeping focusable display.
    #[props(default)]
    pub read_only: ReadSignal<bool>,

    /// Disable the rating control.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Accessible label for the rating group.
    #[props(default = "Rating".to_string())]
    pub aria_label: String,

    /// Additional HTML attributes applied to the root container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Child [`Item`] elements.
    pub children: Element,
}

/// Accessible rating group (`role="radiogroup"`).
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Rating;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Rating::Root {
///             default_value: 3.0,
///             for i in 1..=5 {
///                 Rating::Item { value: i as f64 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let max = props.max.max(1);
    let step = if props.step > 0.0 { props.step } else { 1.0 };
    let initial = clamp_rating(props.default_value, max, step);
    let (value, set_value) = use_controlled(props.value, initial, props.on_value_change);
    let mut hovered: Signal<Option<f64>> = use_signal(|| None);

    use_context_provider(|| RatingContext {
        value,
        set_value,
        hovered,
        max,
        step,
        allow_clear: props.allow_clear,
        disabled: props.disabled,
        read_only: props.read_only,
    });

    let is_disabled = (props.disabled)();
    let is_read_only = (props.read_only)();

    rsx! {
        div {
            role: "radiogroup",
            aria_label: "{props.aria_label}",
            aria_disabled: if is_disabled { Some("true") } else { None },
            aria_readonly: if is_read_only { Some("true") } else { None },
            "data-rating-root": "",
            "data-disabled": data_flag(is_disabled),
            "data-readonly": data_flag(is_read_only),
            onmouseleave: move |_| hovered.set(None),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Numeric score represented by this item (typically `1.0..=max`).
    pub value: f64,

    /// Additional HTML attributes applied to the item button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Optional custom icon; defaults to `"★"` when filled/highlighted or `"☆"` otherwise.
    #[props(default)]
    pub children: Element,
}

/// Interactive rating item (`role="radio"`).
#[component]
pub fn Item(props: ItemProps) -> Element {
    let mut ctx: RatingContext = use_context();
    let current = (ctx.value)();
    let preview = (ctx.hovered)().unwrap_or(current);
    let is_disabled = (ctx.disabled)();
    let is_read_only = (ctx.read_only)();
    let is_filled = preview >= props.value;
    let is_half = !is_filled && preview + 0.5 >= props.value && preview > props.value - 1.0;
    let is_checked = (current - props.value).abs() < f64::EPSILON;
    let is_tab_stop = !is_disabled
        && (is_checked || (current == 0.0 && (props.value - 1.0).abs() < f64::EPSILON));
    let has_children = props.children != VNode::empty();

    rsx! {
        button {
            r#type: "button",
            role: "radio",
            tabindex: if is_tab_stop { "0" } else { "-1" },
            aria_checked: if is_checked { "true" } else { "false" },
            aria_label: "{props.value} of {ctx.max}",
            disabled: is_disabled,
            "data-rating-item": "",
            "data-value": "{props.value}",
            "data-filled": data_flag(is_filled),
            "data-half": data_flag(is_half),
            "data-highlighted": data_flag((ctx.hovered)().is_some_and(|h| h >= props.value)),
            "data-disabled": data_flag(is_disabled),
            onmouseenter: move |_| {
                if !is_disabled && !is_read_only {
                    ctx.hovered.set(Some(props.value));
                }
            },
            onclick: move |_| {
                if is_disabled || is_read_only {
                    return;
                }
                let next = clamp_rating(props.value, ctx.max, ctx.step);
                if ctx.allow_clear && ((ctx.value)() - next).abs() < f64::EPSILON {
                    ctx.set_value.call(0.0);
                } else {
                    ctx.set_value.call(next);
                }
            },
            onkeydown: move |evt| {
                if is_disabled || is_read_only {
                    return;
                }
                let cur = (ctx.value)();
                let next = match evt.key() {
                    Key::Named(NamedKey::ArrowRight) | Key::Named(NamedKey::ArrowUp) => {
                        Some(clamp_rating(cur + ctx.step, ctx.max, ctx.step))
                    }
                    Key::Named(NamedKey::ArrowLeft) | Key::Named(NamedKey::ArrowDown) => {
                        Some(clamp_rating(cur - ctx.step, ctx.max, ctx.step))
                    }
                    Key::Named(NamedKey::Home) => Some(0.0),
                    Key::Named(NamedKey::End) => Some(ctx.max as f64),
                    _ => None,
                };
                if let Some(val) = next {
                    evt.prevent_default();
                    ctx.set_value.call(val);
                }
            },
            ..props.attributes,
            if has_children {
                {props.children}
            } else if is_filled || is_half {
                "★"
            } else {
                "☆"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_rating_snaps_to_step_and_bounds() {
        assert_eq!(clamp_rating(3.4, 5, 0.5), 3.5);
        assert_eq!(clamp_rating(7.0, 5, 1.0), 5.0);
        assert_eq!(clamp_rating(-1.0, 5, 1.0), 0.0);
    }
}
