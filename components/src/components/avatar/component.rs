use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;
use dioxus_primitives::Avatar::{self, AvatarState};

#[css_module("/src/components/avatar/style.css")]
pub struct Styles;

/// Compute up to 2 uppercase initials from a display name (e.g. "Muhammad Ahsan" -> "MA").
pub fn avatar_initials(name: &str) -> String {
    let parts: Vec<String> = name
        .split_whitespace()
        .map(|s| s.trim_start_matches(|c: char| !c.is_alphanumeric()))
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect();
    match parts.len() {
        0 => String::new(),
        1 => parts[0]
            .chars()
            .filter(|c| c.is_alphanumeric())
            .take(2)
            .collect::<String>()
            .to_uppercase(),
        _ => {
            let first = parts[0].chars().next().unwrap_or_default();
            let last = parts[parts.len() - 1].chars().next().unwrap_or_default();
            format!("{first}{last}").to_uppercase()
        }
    }
}

/// Deterministic palette index (0..8) derived from a display name.
pub fn avatar_color_index(name: &str) -> usize {
    name.bytes().fold(0usize, |acc, b| {
        acc.wrapping_mul(31).wrapping_add(b as usize)
    }) % 8
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum AvatarImageSize {
    Xs,
    #[default]
    Small,
    Medium,
    Large,
    Xl,
    Xxl,
}

impl AvatarImageSize {
    fn to_class(self) -> &'static str {
        match self {
            AvatarImageSize::Xs => Styles::dx_avatar_xs.inner,
            AvatarImageSize::Small => Styles::dx_avatar_sm.inner,
            AvatarImageSize::Medium => Styles::dx_avatar_md.inner,
            AvatarImageSize::Large => Styles::dx_avatar_lg.inner,
            AvatarImageSize::Xl => Styles::dx_avatar_xl.inner,
            AvatarImageSize::Xxl => Styles::dx_avatar_xxl.inner,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum AvatarShape {
    #[default]
    Circle,
    Rounded,
    Square,
}

impl AvatarShape {
    fn to_class(self) -> &'static str {
        match self {
            AvatarShape::Circle => Styles::dx_avatar_circle.inner,
            AvatarShape::Rounded => Styles::dx_avatar_rounded.inner,
            AvatarShape::Square => Styles::dx_avatar_square.inner,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AvatarStatus {
    Online,
    Offline,
    Busy,
    Away,
    Dnd,
}

impl AvatarStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Online => "online",
            Self::Offline => "offline",
            Self::Busy => "busy",
            Self::Away => "away",
            Self::Dnd => "dnd",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum AvatarBadgePosition {
    #[default]
    BottomRight,
    TopRight,
    BottomLeft,
    TopLeft,
}

impl AvatarBadgePosition {
    fn as_str(self) -> &'static str {
        match self {
            Self::BottomRight => "bottom-right",
            Self::TopRight => "top-right",
            Self::BottomLeft => "bottom-left",
            Self::TopLeft => "top-left",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum AvatarBadgeVariant {
    #[default]
    Default,
    Primary,
    Success,
    Warning,
    Destructive,
}

impl AvatarBadgeVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Primary => "primary",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Destructive => "destructive",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum AvatarGroupSpacing {
    Tight,
    #[default]
    Normal,
    Loose,
}

impl AvatarGroupSpacing {
    fn as_str(self) -> &'static str {
        match self {
            Self::Tight => "tight",
            Self::Normal => "normal",
            Self::Loose => "loose",
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct AvatarProps {
    #[props(default)]
    pub on_load: Option<EventHandler<()>>,
    #[props(default)]
    pub on_error: Option<EventHandler<()>>,
    #[props(default)]
    pub on_state_change: Option<EventHandler<AvatarState>>,
    #[props(default)]
    pub size: AvatarImageSize,
    #[props(default)]
    pub shape: AvatarShape,
    #[props(default)]
    pub status: Option<AvatarStatus>,
    #[props(default)]
    pub status_position: AvatarBadgePosition,
    #[props(default)]
    pub status_pulse: bool,
    #[props(default)]
    pub badge: Option<Element>,
    #[props(default)]
    pub badge_position: AvatarBadgePosition,
    #[props(default)]
    pub ring: bool,
    #[props(default)]
    pub ring_gradient: bool,
    #[props(default)]
    pub ring_color: Option<String>,
    #[props(default)]
    pub interactive: bool,
    #[props(default)]
    pub editable: bool,
    #[props(default)]
    pub edit_icon: Option<Element>,
    #[props(default = "Change avatar".to_string())]
    pub edit_label: String,
    #[props(default)]
    pub onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn Avatar(props: AvatarProps) -> Element {
    let class = format!(
        "{} {} {}",
        Styles::dx_avatar,
        props.size.to_class(),
        props.shape.to_class()
    );
    let is_interactive = props.interactive || props.editable || props.onclick.is_some();
    let ring_style = props
        .ring_color
        .as_ref()
        .map(|c| format!("--dx-avatar-ring-color: {c};"));

    let base = attributes!(span {
        class,
        "data-slot": "avatar",
        "data-ring": if props.ring { "true" } else { "false" },
        "data-ring-gradient": if props.ring_gradient { "true" } else { "false" },
        "data-interactive": if is_interactive { "true" } else { "false" },
        "data-editable": if props.editable { "true" } else { "false" },
        style: ring_style,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    let on_click = props.onclick;

    rsx! {
        span {
            class: Styles::dx_avatar_wrap,
            "data-slot": "avatar-wrap",
            "data-interactive": if is_interactive { "true" } else { "false" },
            role: if is_interactive { Some("button") } else { None },
            tabindex: if is_interactive { Some("0") } else { None },
            aria_label: if props.editable { Some(props.edit_label.clone()) } else { None },
            onclick: move |evt| {
                if let Some(cb) = &on_click {
                    cb.call(evt);
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                if !is_interactive {
                    return;
                }
                let is_activate = matches!(evt.key(), Key::Named(NamedKey::Enter))
                    || matches!(evt.key(), Key::Character(ref s) if s == " ");
                if is_activate {
                    evt.prevent_default();
                    if let Some(cb) = &on_click {
                        cb.call(synthetic_mouse_event());
                    }
                }
            },
            Avatar::Root {
                on_load: props.on_load,
                on_error: props.on_error,
                on_state_change: props.on_state_change,
                attributes: merged,
                {props.children}
                if props.editable {
                    span {
                        class: Styles::dx_avatar_edit_overlay,
                        "data-slot": "avatar-edit-overlay",
                        aria_hidden: "true",
                        if let Some(icon) = props.edit_icon {
                            {icon}
                        } else {
                            "Edit"
                        }
                    }
                }
            }
            if let Some(st) = props.status {
                span {
                    class: Styles::dx_avatar_status,
                    "data-slot": "avatar-status",
                    "data-status": st.as_str(),
                    "data-position": props.status_position.as_str(),
                    "data-pulse": if props.status_pulse { "true" } else { "false" },
                    aria_label: st.as_str(),
                }
            }
            if let Some(badge) = props.badge {
                span {
                    class: Styles::dx_avatar_badge_slot,
                    "data-slot": "avatar-badge-slot",
                    "data-position": props.badge_position.as_str(),
                    {badge}
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct AvatarImageProps {
    #[props(default)]
    pub id: ReadSignal<Option<String>>,
    pub src: String,
    #[props(default)]
    pub alt: String,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[component]
pub fn AvatarImage(props: AvatarImageProps) -> Element {
    let base = attributes!(img {
        class: Styles::dx_avatar_image,
        "data-slot": "avatar-image",
        draggable: "false",
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Avatar::Image {
            id: props.id,
            src: props.src,
            alt: props.alt,
            attributes: merged,
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct AvatarFallbackProps {
    /// Optional display name used to auto-compute 2-letter initials and/or deterministic tint.
    #[props(default)]
    pub name: Option<String>,
    /// When true and `name` is provided, applies a deterministic accessible background tint.
    #[props(default)]
    pub auto_color: bool,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn AvatarFallback(props: AvatarFallbackProps) -> Element {
    let color_attr = if props.auto_color {
        props
            .name
            .as_deref()
            .map(|n| avatar_color_index(n).to_string())
    } else {
        None
    };

    let base = attributes!(span {
        class: Styles::dx_avatar_fallback,
        "data-slot": "avatar-fallback",
        "data-color": color_attr,
    });
    let merged = merge_attributes(vec![base, props.attributes]);
    let computed = props.name.as_deref().map(avatar_initials);

    rsx! {
        Avatar::Fallback {
            attributes: merged,
            if let Some(initials) = computed {
                if !initials.is_empty() {
                    "{initials}"
                } else {
                    {props.children}
                }
            } else {
                {props.children}
            }
        }
    }
}

#[component]
pub fn AvatarBadge(
    #[props(default)] variant: AvatarBadgeVariant,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: Styles::dx_avatar_badge,
        "data-slot": "avatar-badge",
        "data-variant": variant.as_str(),
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        span { ..merged, {children} }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ImageAvatarProps {
    pub src: String,
    #[props(default)]
    pub alt: String,
    #[props(default)]
    pub on_load: Option<EventHandler<()>>,
    #[props(default)]
    pub on_error: Option<EventHandler<()>>,
    #[props(default)]
    pub on_state_change: Option<EventHandler<AvatarState>>,
    #[props(default)]
    pub size: AvatarImageSize,
    #[props(default)]
    pub shape: AvatarShape,
    #[props(default)]
    pub status: Option<AvatarStatus>,
    #[props(default)]
    pub status_pulse: bool,
    #[props(default)]
    pub badge: Option<Element>,
    #[props(default)]
    pub ring: bool,
    #[props(default)]
    pub ring_gradient: bool,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn ImageAvatar(props: ImageAvatarProps) -> Element {
    rsx! {
        Avatar {
            on_load: props.on_load,
            on_error: props.on_error,
            on_state_change: props.on_state_change,
            size: props.size,
            shape: props.shape,
            status: props.status,
            status_pulse: props.status_pulse,
            badge: props.badge,
            ring: props.ring,
            ring_gradient: props.ring_gradient,
            attributes: props.attributes,
            AvatarImage {
                src: props.src,
                alt: props.alt,
            }
            AvatarFallback {
                {props.children}
            }
        }
    }
}

#[component]
pub fn AvatarGroup(
    #[props(default)] spacing: AvatarGroupSpacing,
    #[props(default)] expand_on_hover: bool,
    #[props(default)] overflow_count: Option<usize>,
    #[props(default)] on_overflow_click: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_avatar_group,
        role: "group",
        "data-slot": "avatar-group",
        "data-spacing": spacing.as_str(),
        "data-expand-hover": if expand_on_hover { "true" } else { "false" },
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged,
            {children}
            if let Some(extra) = overflow_count {
                if extra > 0 {
                    if let Some(cb) = on_overflow_click {
                        button {
                            r#type: "button",
                            class: Styles::dx_avatar_overflow,
                            "data-interactive": "true",
                            onclick: move |evt| cb.call(evt),
                            "+{extra}"
                        }
                    } else {
                        span { class: Styles::dx_avatar_overflow, "+{extra}" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn AvatarProfile(
    avatar: Element,
    title: String,
    #[props(default)] subtitle: Option<String>,
    #[props(default)] badge: Option<Element>,
    #[props(default)] trailing: Option<Element>,
    #[props(default)] interactive: bool,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let is_interactive = interactive || onclick.is_some();
    let base = attributes!(div {
        class: Styles::dx_avatar_profile,
        "data-slot": "avatar-profile",
        "data-interactive": if is_interactive { "true" } else { "false" },
        role: if is_interactive { Some("button") } else { None },
        tabindex: if is_interactive { Some("0") } else { None },
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div {
            onclick: move |evt| {
                if let Some(cb) = &onclick {
                    cb.call(evt);
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                if !is_interactive {
                    return;
                }
                let is_activate = matches!(evt.key(), Key::Named(NamedKey::Enter))
                    || matches!(evt.key(), Key::Character(ref s) if s == " ");
                if is_activate {
                    evt.prevent_default();
                    if let Some(cb) = &onclick {
                        cb.call(synthetic_mouse_event());
                    }
                }
            },
            ..merged,
            {avatar}
            div { class: Styles::dx_avatar_profile_text,
                div { class: Styles::dx_avatar_profile_title_row,
                    span { class: Styles::dx_avatar_profile_title, "{title}" }
                    if let Some(b) = badge {
                        {b}
                    }
                }
                if let Some(sub) = subtitle {
                    span { class: Styles::dx_avatar_profile_subtitle, "{sub}" }
                }
            }
            if let Some(t) = trailing {
                div { class: Styles::dx_avatar_profile_trailing, {t} }
            }
        }
    }
}

fn synthetic_mouse_event() -> dioxus::prelude::MouseEvent {
    use dioxus::html::{
        geometry::{ClientPoint, Coordinates, ElementPoint, PagePoint, ScreenPoint},
        input_data::{MouseButton, MouseButtonSet},
        HasMouseData, InteractionLocation, ModifiersInteraction, MouseData, PointerInteraction,
    };

    struct KeyboardClickData;

    impl HasMouseData for KeyboardClickData {
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
    }

    impl InteractionLocation for KeyboardClickData {
        fn client_coordinates(&self) -> ClientPoint {
            ClientPoint::zero()
        }
        fn screen_coordinates(&self) -> ScreenPoint {
            ScreenPoint::zero()
        }
        fn page_coordinates(&self) -> PagePoint {
            PagePoint::zero()
        }
    }

    impl dioxus::html::InteractionElementOffset for KeyboardClickData {
        fn element_coordinates(&self) -> ElementPoint {
            ElementPoint::zero()
        }
        fn coordinates(&self) -> Coordinates {
            Coordinates::new(
                ScreenPoint::zero(),
                ClientPoint::zero(),
                ElementPoint::zero(),
                PagePoint::zero(),
            )
        }
    }

    impl ModifiersInteraction for KeyboardClickData {
        fn modifiers(&self) -> dioxus::prelude::Modifiers {
            dioxus::prelude::Modifiers::empty()
        }
    }

    impl PointerInteraction for KeyboardClickData {
        fn trigger_button(&self) -> Option<MouseButton> {
            Some(MouseButton::Primary)
        }
        fn held_buttons(&self) -> MouseButtonSet {
            MouseButtonSet::empty()
        }
    }

    dioxus::prelude::MouseEvent::new(std::rc::Rc::new(MouseData::new(KeyboardClickData)), true)
}
