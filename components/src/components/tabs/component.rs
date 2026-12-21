use dioxus::prelude::*;
use dioxus_icons::lucide::X;
use dioxus_primitives::Sound::{play_sound, SoundEvent};
use dioxus_primitives::Tabs;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/tabs/style.css")]
pub struct Styles;

/// The visual variant of the [`Tabs()`] component.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum TabsVariant {
    /// Segmented pill container (default).
    #[default]
    Default,
    /// Minimal borderless tabs.
    Ghost,
    /// Bottom (or left in vertical mode) active underline indicator.
    Underline,
    /// Rounded pill tabs with filled active state.
    Pill,
    /// Browser/folder-style enclosed card tabs attached to the panel.
    Enclosed,
    /// Subtle tinted background on the active tab.
    Soft,
}

impl TabsVariant {
    fn to_class(self) -> &'static str {
        match self {
            TabsVariant::Default => "default",
            TabsVariant::Ghost => "ghost",
            TabsVariant::Underline => "underline",
            TabsVariant::Pill => "pill",
            TabsVariant::Enclosed => "enclosed",
            TabsVariant::Soft => "soft",
        }
    }
}

/// The size scale of the [`Tabs()`] component.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum TabsSize {
    /// Compact size for dense toolbars and inspector panels.
    Sm,
    /// Standard size (default).
    #[default]
    Md,
    /// Spacious size for top-level navigation and touch screens.
    Lg,
}

impl TabsSize {
    fn as_str(self) -> &'static str {
        match self {
            TabsSize::Sm => "sm",
            TabsSize::Md => "md",
            TabsSize::Lg => "lg",
        }
    }
}

/// The layout direction of the [`Tabs()`] component.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum TabsLayout {
    /// Horizontal tab bar above panels (default).
    #[default]
    Horizontal,
    /// Vertical sidebar tab list beside panels.
    Vertical,
}

impl TabsLayout {
    fn as_str(self) -> &'static str {
        match self {
            TabsLayout::Horizontal => "horizontal",
            TabsLayout::Vertical => "vertical",
        }
    }
}

/// The props for the [`Tabs()`] component.
#[derive(Props, Clone, PartialEq)]
pub struct TabsProps {
    /// The class of the tabs component.
    #[props(default)]
    pub class: String,

    /// The controlled value of the active tab.
    pub value: ReadSignal<Option<String>>,

    /// The default active tab value when uncontrolled.
    #[props(default)]
    pub default_value: String,

    /// Callback fired when the active tab changes.
    #[props(default)]
    pub on_value_change: Callback<String>,

    /// Whether the tabs are disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Whether keyboard navigation is horizontal.
    /// Defaults to `layout != TabsLayout::Vertical` when omitted.
    #[props(default)]
    pub horizontal: ReadSignal<Option<bool>>,

    /// Whether focus should loop around when reaching the end.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub roving_loop: ReadSignal<bool>,

    /// Visual style variant.
    #[props(default)]
    pub variant: TabsVariant,

    /// Size preset (`Sm`, `Md`, `Lg`).
    #[props(default)]
    pub size: TabsSize,

    /// Layout direction (`Horizontal` or `Vertical` sidebar).
    #[props(default)]
    pub layout: TabsLayout,

    /// Stretch triggers equally across the full width of the tab list.
    #[props(default)]
    pub full_width: bool,

    /// Enable smooth horizontal touch scrolling when tabs overflow on mobile.
    #[props(default)]
    pub scrollable: bool,

    /// Additional attributes to apply to the tabs element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the tabs component.
    pub children: Element,
}

#[component]
pub fn Tabs(props: TabsProps) -> Element {
    let base = attributes!(div {
        class: format!("{} {}", props.class, Styles::dx_tabs),
        "data-variant": props.variant.to_class(),
        "data-size": props.size.as_str(),
        "data-layout": props.layout.as_str(),
        "data-full-width": props.full_width,
        "data-scrollable": props.scrollable,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    let default_horizontal = props.layout != TabsLayout::Vertical;
    let horizontal = use_memo(move || (props.horizontal)().unwrap_or(default_horizontal));

    rsx! {
        Tabs::Root {
            value: props.value,
            default_value: props.default_value,
            on_value_change: {
                let cb = props.on_value_change;
                Callback::new(move |val: String| {
                    play_sound(SoundEvent::Tick);
                    cb.call(val);
                })
            },
            disabled: props.disabled,
            horizontal: horizontal,
            roving_loop: props.roving_loop,
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn TabList(props: Tabs::ListProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_tabs_list
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Tabs::List { attributes: merged, {props.children} }
    }
}

/// The props for the styled [`TabTrigger()`] component.
#[derive(Props, Clone, PartialEq)]
pub struct TabTriggerProps {
    /// The value of the tab trigger matching its [`TabContent`].
    pub value: String,

    /// The focus order index of the tab trigger.
    pub index: ReadSignal<usize>,

    /// Whether this tab trigger is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Optional DOM id.
    #[props(default)]
    pub id: Option<String>,

    /// Optional extra CSS class.
    #[props(default)]
    pub class: Option<String>,

    /// Optional leading icon element.
    #[props(default)]
    pub icon: Option<Element>,

    /// Optional trailing badge/counter text (e.g. `"12"`, `"New"`).
    #[props(default)]
    pub badge: Option<String>,

    /// Pin this tab (prevents closing even if `closable` is `true` and applies compact pinned styling).
    #[props(default)]
    pub pinned: bool,

    /// Whether this tab shows a close button and supports `Delete` key closing.
    #[props(default)]
    pub closable: bool,

    /// Callback fired with the tab `value` when closed.
    #[props(default)]
    pub on_close: Option<Callback<String>>,

    /// Accessible label for the close button (defaults to `"Close tab"`).
    #[props(default)]
    pub close_label: Option<String>,

    /// Additional attributes applied to the trigger button.
    #[props(extends = GlobalAttributes)]
    #[props(extends = button)]
    pub attributes: Vec<Attribute>,

    /// Tab label content.
    pub children: Element,
}

#[component]
pub fn TabTrigger(props: TabTriggerProps) -> Element {
    let effective_closable = props.closable && !props.pinned;
    let base = attributes!(button {
        class: format!(
            "{} {}",
            Styles::dx_tabs_trigger,
            props.class.unwrap_or_default()
        ),
        "data-pinned": if props.pinned { "true" } else { "false" },
    });
    let merged = merge_attributes(vec![base, props.attributes]);
    let close_val = props.value.clone();
    let on_close_cb = props.on_close;
    let close_aria = props.close_label.unwrap_or_else(|| "Close tab".to_string());

    if effective_closable {
        return rsx! {
            div { class: Styles::dx_tab_item,
                Tabs::Tab {
                    class: None,
                    id: props.id,
                    value: props.value,
                    index: props.index,
                    disabled: props.disabled,
                    closable: true,
                    on_close: props.on_close,
                    attributes: merged,
                    if let Some(icon) = props.icon {
                        span { class: Styles::dx_tabs_icon, aria_hidden: "true", {icon} }
                    }
                    span { class: Styles::dx_tabs_label, {props.children} }
                    if let Some(badge) = props.badge {
                        span { class: Styles::dx_tabs_badge, "{badge}" }
                    }
                }
                button {
                    r#type: "button",
                    class: Styles::dx_tabs_close,
                    aria_label: close_aria,
                    onclick: move |evt: MouseEvent| {
                        evt.stop_propagation();
                        if let Some(cb) = &on_close_cb {
                            cb.call(close_val.clone());
                        }
                    },
                    X { size: "0.75rem" }
                }
            }
        };
    }

    rsx! {
        Tabs::Tab {
            class: None,
            id: props.id,
            value: props.value,
            index: props.index,
            disabled: props.disabled,
            closable: false,
            on_close: None,
            attributes: merged,
            if let Some(icon) = props.icon {
                span { class: Styles::dx_tabs_icon, aria_hidden: "true", {icon} }
            }
            span { class: Styles::dx_tabs_label, {props.children} }
            if let Some(badge) = props.badge {
                span { class: Styles::dx_tabs_badge, "{badge}" }
            }
        }
    }
}

#[component]
pub fn TabContent(props: Tabs::PanelProps) -> Element {
    let base = attributes!(div {
        class: format!(
            "{} {} {}",
            props.class.unwrap_or_default(),
            Styles::dx_tabs_content,
            Styles::dx_tabs_content_themed
        )
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Tabs::Panel {
            class: None,
            value: props.value,
            id: props.id,
            index: props.index,
            keep_mounted: props.keep_mounted,
            attributes: merged,
            {props.children}
        }
    }
}

/// Browser/IDE-style labeled tab group placed inside [`TabList`].
///
/// Supports an optional group `label`, custom CSS `color` token (via `--dx-tab-group-color`),
/// and `collapsed` toggle state.
#[component]
pub fn TabGroup(
    /// Optional group pill label (e.g. `"Audio"`, `"Pinned"`, `"Streams"`).
    #[props(default)]
    label: Option<String>,
    /// Optional CSS color for the group accent pill and top/bottom indicator.
    #[props(default)]
    color: Option<String>,
    /// Whether the group's tabs are currently collapsed behind its label pill.
    #[props(default)]
    collapsed: bool,
    /// Optional click handler on the group label pill (e.g. to toggle `collapsed`).
    #[props(default)]
    on_toggle: Option<EventHandler<MouseEvent>>,
    /// Additional attributes applied to the group wrapper.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    /// Grouped [`TabTrigger`] items.
    children: Element,
) -> Element {
    let style_str = color
        .map(|c| format!("--dx-tab-group-color: {c};"))
        .unwrap_or_default();
    let base = attributes!(div {
        class: Styles::dx_tabs_group,
        role: "group",
        "data-collapsed": if collapsed { "true" } else { "false" },
        style: "{style_str}",
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged,
            if let Some(text) = label {
                if let Some(handler) = on_toggle {
                    button {
                        r#type: "button",
                        class: Styles::dx_tabs_group_label,
                        aria_expanded: !collapsed,
                        onclick: move |evt| handler.call(evt),
                        "{text}"
                    }
                } else {
                    span { class: Styles::dx_tabs_group_label, "{text}" }
                }
            }
            if !collapsed {
                div { class: Styles::dx_tabs_group_items, {children} }
            }
        }
    }
}

/// Trailing action slot placed inside [`TabList`] (e.g. a `+` New Tab button or overflow menu).
#[component]
pub fn TabActions(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_tabs_actions,
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged, {children} }
    }
}
