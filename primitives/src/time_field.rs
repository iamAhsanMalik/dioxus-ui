//! Headless segmented time-of-day input primitive (`TimeField::Root`, `Segment`, `Separator`,
//! `Period`) with 12h/24h support, keyboard spinbutton controls, and zero `document::eval`.

use crate::{data_flag, use_controlled};
use dioxus_core::prelude::*;
use dioxus_html::input_data::keyboard_types::{Key, NamedKey};

/// Plain 24-hour time-of-day value (`0..=23`, `0..=59`, `0..=59`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TimeValue {
    /// Hour in 24-hour format (`0..=23`).
    pub hour: u8,
    /// Minute (`0..=59`).
    pub minute: u8,
    /// Second (`0..=59`).
    pub second: u8,
}

impl TimeValue {
    /// Create a clamped [`TimeValue`].
    pub fn new(hour: u8, minute: u8, second: u8) -> Self {
        Self {
            hour: hour % 24,
            minute: minute % 60,
            second: second % 60,
        }
    }

    /// Return the 12-hour clock hour (`1..=12`).
    pub fn hour_12(self) -> u8 {
        match self.hour % 12 {
            0 => 12,
            h => h,
        }
    }

    /// Return `true` when `hour >= 12` (PM).
    pub fn is_pm(self) -> bool {
        self.hour >= 12
    }

    /// Return a new [`TimeValue`] with the hour stepped by `delta` (wrapping modulo 24).
    pub fn add_hours(self, delta: i8) -> Self {
        let h = (self.hour as i16 + delta as i16).rem_euclid(24) as u8;
        Self { hour: h, ..self }
    }

    /// Return a new [`TimeValue`] with the minute stepped by `delta` (wrapping modulo 60).
    pub fn add_minutes(self, delta: i8) -> Self {
        let m = (self.minute as i16 + delta as i16).rem_euclid(60) as u8;
        Self { minute: m, ..self }
    }

    /// Return a new [`TimeValue`] with the second stepped by `delta` (wrapping modulo 60).
    pub fn add_seconds(self, delta: i8) -> Self {
        let s = (self.second as i16 + delta as i16).rem_euclid(60) as u8;
        Self { second: s, ..self }
    }

    /// Toggle between AM and PM while keeping the 12-hour face value.
    pub fn toggle_period(self) -> Self {
        Self {
            hour: (self.hour + 12) % 24,
            ..self
        }
    }
}

/// Which numeric time segment a [`Segment`] edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeSegmentKind {
    /// Hour segment (`00..=23` or `01..=12`).
    Hour,
    /// Minute segment (`00..=59`).
    Minute,
    /// Second segment (`00..=59`).
    Second,
}

impl TimeSegmentKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Hour => "hour",
            Self::Minute => "minute",
            Self::Second => "second",
        }
    }

    fn aria_label(self) -> &'static str {
        match self {
            Self::Hour => "Hour",
            Self::Minute => "Minute",
            Self::Second => "Second",
        }
    }
}

#[derive(Clone, Copy)]
struct TimeFieldContext {
    value: Memo<TimeValue>,
    set_value: Callback<TimeValue>,
    hour_cycle_24: ReadSignal<bool>,
    disabled: ReadSignal<bool>,
    read_only: ReadSignal<bool>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled time value.
    #[props(default)]
    pub value: ReadSignal<Option<TimeValue>>,

    /// Initial time value when uncontrolled. Defaults to `09:00:00`.
    #[props(default = TimeValue::new(9, 0, 0))]
    pub default_value: TimeValue,

    /// Callback invoked when any segment changes.
    #[props(default)]
    pub on_value_change: Callback<TimeValue>,

    /// Use 24-hour display (`true`) or 12-hour AM/PM display (`false`).
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub hour_cycle_24: ReadSignal<bool>,

    /// Disable editing.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Make segments read-only.
    #[props(default)]
    pub read_only: ReadSignal<bool>,

    /// Accessible label for the time field group.
    #[props(default = "Time".to_string())]
    pub aria_label: String,

    /// Additional HTML attributes applied to the root group.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Child [`Segment`], [`Separator`], and [`Period`] elements.
    pub children: Element,
}

/// Accessible segmented time-of-day field (`role="group"`).
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::TimeField;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         TimeField::Root {
///             TimeField::Segment { kind: TimeField::TimeSegmentKind::Hour }
///             TimeField::Separator {}
///             TimeField::Segment { kind: TimeField::TimeSegmentKind::Minute }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let (value, set_value) =
        use_controlled(props.value, props.default_value, props.on_value_change);

    use_context_provider(|| TimeFieldContext {
        value,
        set_value,
        hour_cycle_24: props.hour_cycle_24,
        disabled: props.disabled,
        read_only: props.read_only,
    });

    rsx! {
        div {
            role: "group",
            aria_label: "{props.aria_label}",
            "data-time-field-root": "",
            "data-disabled": data_flag((props.disabled)()),
            "data-readonly": data_flag((props.read_only)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Segment`].
#[derive(Props, Clone, PartialEq)]
pub struct SegmentProps {
    /// Which component of [`TimeValue`] this segment controls.
    pub kind: TimeSegmentKind,

    /// Additional HTML attributes applied to the spinbutton segment.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Focusable numeric time segment (`role="spinbutton"`) supporting ArrowUp/Down and digit entry.
#[component]
pub fn Segment(props: SegmentProps) -> Element {
    let ctx: TimeFieldContext = use_context();
    let val = (ctx.value)();
    let is_24 = (ctx.hour_cycle_24)();
    let is_disabled = (ctx.disabled)();
    let is_read_only = (ctx.read_only)();

    let (num, min, max) = match props.kind {
        TimeSegmentKind::Hour => {
            if is_24 {
                (val.hour, 0u8, 23u8)
            } else {
                (val.hour_12(), 1u8, 12u8)
            }
        }
        TimeSegmentKind::Minute => (val.minute, 0u8, 59u8),
        TimeSegmentKind::Second => (val.second, 0u8, 59u8),
    };

    let display = format!("{num:02}");

    rsx! {
        span {
            role: "spinbutton",
            tabindex: if is_disabled { "-1" } else { "0" },
            aria_label: props.kind.aria_label(),
            aria_valuenow: "{num}",
            aria_valuemin: "{min}",
            aria_valuemax: "{max}",
            aria_disabled: if is_disabled { Some("true") } else { None },
            aria_readonly: if is_read_only { Some("true") } else { None },
            "data-time-segment": props.kind.as_str(),
            "data-disabled": data_flag(is_disabled),
            onkeydown: move |evt| {
                if is_disabled || is_read_only {
                    return;
                }
                let cur = (ctx.value)();
                let next = match evt.key() {
                    Key::Named(NamedKey::ArrowUp) => Some(match props.kind {
                        TimeSegmentKind::Hour => cur.add_hours(1),
                        TimeSegmentKind::Minute => cur.add_minutes(1),
                        TimeSegmentKind::Second => cur.add_seconds(1),
                    }),
                    Key::Named(NamedKey::ArrowDown) => Some(match props.kind {
                        TimeSegmentKind::Hour => cur.add_hours(-1),
                        TimeSegmentKind::Minute => cur.add_minutes(-1),
                        TimeSegmentKind::Second => cur.add_seconds(-1),
                    }),
                    Key::Character(ref s) if s.len() == 1 => {
                        s.chars().next().and_then(|c| c.to_digit(10)).map(|d| {
                            let d = d as u8;
                            match props.kind {
                                TimeSegmentKind::Hour => {
                                    let combined = (cur.hour % 10) * 10 + d;
                                    let h = if combined < 24 { combined } else { d };
                                    TimeValue { hour: h, ..cur }
                                }
                                TimeSegmentKind::Minute => {
                                    let combined = (cur.minute % 10) * 10 + d;
                                    let m = if combined < 60 { combined } else { d };
                                    TimeValue { minute: m, ..cur }
                                }
                                TimeSegmentKind::Second => {
                                    let combined = (cur.second % 10) * 10 + d;
                                    let s = if combined < 60 { combined } else { d };
                                    TimeValue { second: s, ..cur }
                                }
                            }
                        })
                    }
                    _ => None,
                };
                if let Some(updated) = next {
                    evt.prevent_default();
                    ctx.set_value.call(updated);
                }
            },
            ..props.attributes,
            "{display}"
        }
    }
}

/// Props for [`Separator`].
#[derive(Props, Clone, PartialEq)]
pub struct SeparatorProps {
    /// Additional HTML attributes applied to the separator span.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Optional custom separator (defaults to `":"`).
    #[props(default)]
    pub children: Element,
}

/// Decorative colon separator between time segments.
#[component]
pub fn Separator(props: SeparatorProps) -> Element {
    let has_children = props.children != VNode::empty();
    rsx! {
        span {
            aria_hidden: "true",
            "data-time-separator": "",
            ..props.attributes,
            if has_children {
                {props.children}
            } else {
                ":"
            }
        }
    }
}

/// Props for [`Period`].
#[derive(Props, Clone, PartialEq)]
pub struct PeriodProps {
    /// Additional HTML attributes applied to the AM/PM toggle button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Interactive AM/PM toggle button for 12-hour time fields.
#[component]
pub fn Period(props: PeriodProps) -> Element {
    let ctx: TimeFieldContext = use_context();
    let val = (ctx.value)();
    let is_disabled = (ctx.disabled)();
    let is_read_only = (ctx.read_only)();
    let label = if val.is_pm() { "PM" } else { "AM" };

    rsx! {
        button {
            r#type: "button",
            disabled: is_disabled,
            aria_label: "Day period",
            "data-time-period": label,
            onclick: move |_| {
                if !is_disabled && !is_read_only {
                    ctx.set_value.call((ctx.value)().toggle_period());
                }
            },
            ..props.attributes,
            "{label}"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_value_wraps_cleanly() {
        let t = TimeValue::new(23, 59, 0);
        assert_eq!(t.add_hours(1).hour, 0);
        assert_eq!(t.add_minutes(1).minute, 0);
        assert_eq!(TimeValue::new(0, 0, 0).add_hours(-1).hour, 23);
        assert_eq!(TimeValue::new(13, 30, 0).hour_12(), 1);
        assert!(TimeValue::new(13, 30, 0).is_pm());
        assert_eq!(TimeValue::new(9, 0, 0).toggle_period().hour, 21);
    }
}
