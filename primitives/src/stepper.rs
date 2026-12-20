//! Headless multi-step progress indicator primitive (`Stepper::Root`, `Item`, `Trigger`,
//! `Indicator`, `Title`, `Description`, `Separator`).

use crate::{data_flag, use_controlled};
use dioxus_core::prelude::*;

/// Layout orientation for [`Root`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StepperOrientation {
    /// Steps flow left-to-right.
    #[default]
    Horizontal,
    /// Steps stack top-to-bottom.
    Vertical,
}

impl StepperOrientation {
    /// Returns the `data-orientation` attribute string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

/// Completion state of an individual step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepState {
    /// Step precedes the active step.
    Completed,
    /// Currently active step.
    Active,
    /// Step has not been reached yet.
    Upcoming,
}

impl StepState {
    /// Returns the `data-state` attribute string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Active => "active",
            Self::Upcoming => "upcoming",
        }
    }
}

#[derive(Clone, Copy)]
struct StepperContext {
    active_step: Memo<usize>,
    set_active_step: Callback<usize>,
    linear: ReadSignal<bool>,
    max_visited_step: Signal<usize>,
}

#[derive(Clone, Copy)]
struct StepItemContext {
    index: usize,
    state: Memo<StepState>,
    disabled: ReadSignal<bool>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled zero-based active step index.
    #[props(default)]
    pub active_step: ReadSignal<Option<usize>>,

    /// Initial active step index when uncontrolled.
    #[props(default = 0)]
    pub default_step: usize,

    /// Callback invoked when the active step changes.
    #[props(default)]
    pub on_step_change: Callback<usize>,

    /// When `true`, users can only navigate to completed steps or the next step.
    #[props(default)]
    pub linear: ReadSignal<bool>,

    /// Layout direction. Defaults to [`StepperOrientation::Horizontal`].
    #[props(default)]
    pub orientation: ReadSignal<StepperOrientation>,

    /// Accessible label for the step list.
    #[props(default = "Progress steps".to_string())]
    pub aria_label: String,

    /// Additional HTML attributes applied to the root `<ol>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Child [`Item`] and [`Separator`] elements.
    pub children: Element,
}

/// Multi-step progress indicator container (`<ol>`).
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Stepper;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Stepper::Root {
///             default_step: 1,
///             Stepper::Item {
///                 index: 0,
///                 Stepper::Trigger {
///                     Stepper::Indicator {}
///                     Stepper::Title { "Account" }
///                 }
///             }
///             Stepper::Separator {}
///             Stepper::Item {
///                 index: 1,
///                 Stepper::Trigger {
///                     Stepper::Indicator {}
///                     Stepper::Title { "Billing" }
///                 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let (active_step, set_active_step) =
        use_controlled(props.active_step, props.default_step, props.on_step_change);

    let initial_max = props
        .default_step
        .max(props.active_step.peek().unwrap_or(0));
    let mut max_visited_step = use_signal(move || initial_max);

    use_effect(move || {
        let current = active_step();
        if current > *max_visited_step.peek() {
            max_visited_step.set(current);
        }
    });

    use_context_provider(|| StepperContext {
        active_step,
        set_active_step,
        linear: props.linear,
        max_visited_step,
    });

    rsx! {
        ol {
            aria_label: "{props.aria_label}",
            "data-stepper-root": "",
            "data-orientation": (props.orientation)().as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Zero-based index of this step.
    pub index: usize,

    /// Disable clicking this step.
    #[props(default)]
    pub disabled: bool,

    /// Additional HTML attributes applied to the `<li>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Step content such as [`Trigger`], [`Indicator`], [`Title`], and [`Description`].
    pub children: Element,
}

/// Individual step (`<li>`) inside [`Root`].
#[component]
pub fn Item(props: ItemProps) -> Element {
    let ctx: StepperContext = use_context();
    let index = props.index;
    let state = use_memo(move || {
        let active = (ctx.active_step)();
        if index < active {
            StepState::Completed
        } else if index == active {
            StepState::Active
        } else {
            StepState::Upcoming
        }
    });

    let mut disabled_sig = use_signal(|| props.disabled);
    if *disabled_sig.peek() != props.disabled {
        disabled_sig.set(props.disabled);
    }

    use_context_provider(|| StepItemContext {
        index,
        state,
        disabled: disabled_sig.into(),
    });

    let current_state = state();

    rsx! {
        li {
            aria_current: if current_state == StepState::Active { Some("step") } else { None },
            "data-stepper-item": "",
            "data-state": current_state.as_str(),
            "data-completed": data_flag(current_state == StepState::Completed),
            "data-active": data_flag(current_state == StepState::Active),
            "data-disabled": data_flag(props.disabled),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional HTML attributes applied to the step button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Trigger content.
    pub children: Element,
}

/// Interactive button that activates its parent [`Item`].
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let ctx: StepperContext = use_context();
    let item: StepItemContext = use_context();
    let active = (ctx.active_step)();
    let max_visited = (ctx.max_visited_step)();
    let blocked_by_linear = (ctx.linear)() && item.index > max_visited.max(active) + 1;
    let is_disabled = (item.disabled)() || blocked_by_linear;
    let state = (item.state)();

    rsx! {
        button {
            r#type: "button",
            disabled: is_disabled,
            "data-stepper-trigger": "",
            "data-state": state.as_str(),
            onclick: move |_| {
                if !is_disabled {
                    ctx.set_active_step.call(item.index);
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Indicator`].
#[derive(Props, Clone, PartialEq)]
pub struct IndicatorProps {
    /// Additional HTML attributes applied to the step badge.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Optional custom content; defaults to `"✓"` when completed or the 1-based step number.
    #[props(default)]
    pub children: Element,
}

/// Numeric or checkmark indicator for a step.
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    let item: StepItemContext = use_context();
    let has_children = props.children != VNode::empty();
    let number = item.index + 1;
    let state = (item.state)();

    rsx! {
        span {
            aria_hidden: "true",
            "data-stepper-indicator": "",
            "data-state": state.as_str(),
            ..props.attributes,
            if has_children {
                {props.children}
            } else if state == StepState::Completed {
                "✓"
            } else {
                "{number}"
            }
        }
    }
}

/// Props for [`Title`].
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// Additional HTML attributes applied to the title span.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Step title text.
    pub children: Element,
}

/// Step heading label.
#[component]
pub fn Title(props: TitleProps) -> Element {
    rsx! {
        span {
            "data-stepper-title": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Description`].
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Additional HTML attributes applied to the description span.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Secondary step description text.
    pub children: Element,
}

/// Secondary description for a step.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    rsx! {
        span {
            "data-stepper-description": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Separator`].
#[derive(Props, Clone, PartialEq)]
pub struct SeparatorProps {
    /// Additional HTML attributes applied to the connector element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Visual connector line between adjacent [`Item`] steps.
#[component]
pub fn Separator(props: SeparatorProps) -> Element {
    let state = try_consume_context::<StepItemContext>()
        .map(|item| (item.state)())
        .unwrap_or(StepState::Upcoming);

    rsx! {
        li {
            role: "presentation",
            aria_hidden: "true",
            "data-stepper-separator": "",
            "data-state": state.as_str(),
            ..props.attributes,
        }
    }
}
