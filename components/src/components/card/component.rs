use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes, Sound::{play_sound, SoundEvent}};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardVariant {
    #[default]
    Default,
    Elevated,
    Outline,
    Ghost,
    Glass,
    Filled,
}

impl CardVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Elevated => "elevated",
            Self::Outline => "outline",
            Self::Ghost => "ghost",
            Self::Glass => "glass",
            Self::Filled => "filled",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardPadding {
    None,
    Sm,
    #[default]
    Md,
    Lg,
}

impl CardPadding {
    fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardOrientation {
    #[default]
    Vertical,
    Horizontal,
}

impl CardOrientation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Vertical => "vertical",
            Self::Horizontal => "horizontal",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardAccent {
    #[default]
    None,
    Top,
    Left,
}

impl CardAccent {
    fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Top => "top",
            Self::Left => "left",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardFooterAlign {
    #[default]
    Between,
    Start,
    End,
    Stretch,
}

impl CardFooterAlign {
    fn as_str(self) -> &'static str {
        match self {
            Self::Between => "between",
            Self::Start => "start",
            Self::End => "end",
            Self::Stretch => "stretch",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardInsetVariant {
    #[default]
    Default,
    Muted,
    Outline,
    Monospace,
}

impl CardInsetVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Muted => "muted",
            Self::Outline => "outline",
            Self::Monospace => "monospace",
        }
    }
}

#[derive(Clone, Copy)]
struct CardContext {
    collapsible: bool,
    collapsed: Signal<bool>,
}

#[css_module("/src/components/card/style.css")]
pub struct Styles;

#[component]
pub fn Card(
    #[props(default)] variant: CardVariant,
    #[props(default)] padding: CardPadding,
    #[props(default)] orientation: CardOrientation,
    #[props(default)] accent: CardAccent,
    #[props(default)] accent_color: Option<String>,
    #[props(default)] interactive: bool,
    #[props(default)] selectable: bool,
    #[props(default)] selected: bool,
    #[props(default)] on_select: Option<EventHandler<bool>>,
    #[props(default)] collapsible: bool,
    #[props(default)] default_collapsed: bool,
    #[props(default)] href: Option<String>,
    #[props(default)] target: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] loading: bool,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let collapsed = use_signal(|| default_collapsed);
    use_context_provider(|| CardContext {
        collapsible,
        collapsed,
    });

    let is_interactive = interactive || selectable || href.is_some();
    let accent_style = accent_color
        .as_ref()
        .map(|c| format!("--dx-card-accent-color: {c};"));

    let card_role = if href.is_some() {
        None
    } else if selectable {
        Some("checkbox")
    } else if interactive {
        Some("button")
    } else {
        None
    };

    let base = attributes!(div {
        class: Styles::dx_card,
        "data-slot": "card",
        "data-variant": variant.as_str(),
        "data-padding": padding.as_str(),
        "data-orientation": orientation.as_str(),
        "data-accent": accent.as_str(),
        "data-interactive": if is_interactive { "true" } else { "false" },
        "data-selectable": if selectable { "true" } else { "false" },
        "data-selected": if selected { "true" } else { "false" },
        "data-collapsible": if collapsible { "true" } else { "false" },
        "data-collapsed": if collapsible && collapsed() { "true" } else { "false" },
        "data-disabled": if disabled { "true" } else { "false" },
        "data-loading": if loading { "true" } else { "false" },
        role: card_role,
        aria_checked: if selectable { Some(if selected { "true" } else { "false" }) } else { None },
        aria_disabled: if disabled { Some("true") } else { None },
        tabindex: if (selectable || (interactive && href.is_none())) && !disabled { Some("0") } else { None },
        style: accent_style,
    });
    let merged = merge_attributes(vec![base, attributes]);

    if let Some(url) = href {
        return rsx! {
            a {
                href: url,
                target,
                ..merged,
                {children}
            }
        };
    }

    rsx! {
        div {
            onclick: move |_| {
                if !disabled {
                    if selectable {
                        play_sound(if !selected { SoundEvent::ToggleOn } else { SoundEvent::ToggleOff });
                        if let Some(cb) = &on_select {
                            cb.call(!selected);
                        }
                    } else if interactive {
                        play_sound(SoundEvent::Tick);
                    }
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                if !disabled && (selectable || interactive) {
                    let is_activate = matches!(evt.key(), Key::Named(NamedKey::Enter))
                        || matches!(evt.key(), Key::Character(ref s) if s == " ");
                    if is_activate {
                        evt.prevent_default();
                        if selectable {
                            play_sound(if !selected { SoundEvent::ToggleOn } else { SoundEvent::ToggleOff });
                            if let Some(cb) = &on_select {
                                cb.call(!selected);
                            }
                        } else {
                            play_sound(SoundEvent::Tick);
                        }
                    }
                }
            },
            ..merged,
            {children}
        }
    }
}

#[component]
pub fn CardMedia(
    #[props(default)] inset: bool,
    #[props(default)] aspect_ratio: Option<String>,
    #[props(default)] overlay_top_left: Option<Element>,
    #[props(default)] overlay_top_right: Option<Element>,
    #[props(default)] overlay_bottom_left: Option<Element>,
    #[props(default)] overlay_bottom_right: Option<Element>,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ratio_style = aspect_ratio
        .as_ref()
        .map(|r| format!("aspect-ratio: {r};"));
    let base = attributes!(div {
        class: Styles::dx_card_media,
        "data-slot": "card-media",
        "data-inset": if inset { "true" } else { "false" },
        style: ratio_style,
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged,
            {children}
            if let Some(el) = overlay_top_left {
                div { class: Styles::dx_card_media_overlay, "data-position": "top-left", {el} }
            }
            if let Some(el) = overlay_top_right {
                div { class: Styles::dx_card_media_overlay, "data-position": "top-right", {el} }
            }
            if let Some(el) = overlay_bottom_left {
                div { class: Styles::dx_card_media_overlay, "data-position": "bottom-left", {el} }
            }
            if let Some(el) = overlay_bottom_right {
                div { class: Styles::dx_card_media_overlay, "data-position": "bottom-right", {el} }
            }
        }
    }
}

#[component]
pub fn CardBody(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_card_body,
        "data-slot": "card-body",
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged, {children} }
    }
}

#[component]
pub fn CardHeader(
    #[props(default)] leading: Option<Element>,
    #[props(default)] border: bool,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let has_leading = leading.is_some();
    let base = attributes!(div {
        class: Styles::dx_card_header,
        "data-slot": "card-header",
        "data-has-leading": if has_leading { "true" } else { "false" },
        "data-border": if border { "true" } else { "false" },
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged,
            if let Some(lead) = leading {
                div { class: Styles::dx_card_leading, "data-slot": "card-leading", {lead} }
            }
            {children}
        }
    }
}

#[component]
pub fn CardEyebrow(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_card_eyebrow,
        "data-slot": "card-eyebrow",
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged, {children} }
    }
}

#[component]
pub fn CardTitle(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(h3 {
        class: Styles::dx_card_title,
        "data-slot": "card-title",
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        h3 { ..merged, {children} }
    }
}

#[component]
pub fn CardDescription(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(p {
        class: Styles::dx_card_description,
        "data-slot": "card-description",
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        p { ..merged, {children} }
    }
}

#[component]
pub fn CardAction(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_card_action,
        "data-slot": "card-action",
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged, {children} }
    }
}

#[component]
pub fn CardContent(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = try_use_context::<CardContext>();
    let hidden = ctx.is_some_and(|c| c.collapsible && (c.collapsed)());

    let base = attributes!(div {
        class: Styles::dx_card_content,
        "data-slot": "card-content",
        "data-hidden": if hidden { "true" } else { "false" },
    });
    let merged = merge_attributes(vec![base, attributes]);

    if hidden {
        return rsx! {};
    }

    rsx! {
        div { ..merged, {children} }
    }
}

#[component]
pub fn CardTags(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_card_tags,
        "data-slot": "card-tags",
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged, {children} }
    }
}

#[component]
pub fn CardInset(
    #[props(default)] variant: CardInsetVariant,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_card_inset,
        "data-slot": "card-inset",
        "data-variant": variant.as_str(),
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged, {children} }
    }
}

#[component]
pub fn CardActions(
    #[props(default = CardFooterAlign::Start)] align: CardFooterAlign,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_card_actions,
        "data-slot": "card-actions",
        "data-align": align.as_str(),
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged, {children} }
    }
}

#[component]
pub fn CardDivider(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(hr {
        class: Styles::dx_card_divider,
        "data-slot": "card-divider",
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        hr { ..merged }
    }
}

#[component]
pub fn CardCollapseTrigger(
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = try_use_context::<CardContext>();
    let is_collapsed = ctx.is_some_and(|c| (c.collapsed)());

    let base = attributes!(button {
        r#type: "button",
        class: Styles::dx_card_collapse_trigger,
        "data-slot": "card-collapse-trigger",
        "data-state": if is_collapsed { "closed" } else { "open" },
        aria_expanded: if is_collapsed { "false" } else { "true" },
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        button {
            onclick: move |_| {
                if let Some(mut c) = ctx {
                    let will_collapse = !(c.collapsed)();
                    c.collapsed.toggle();
                    play_sound(if will_collapse { SoundEvent::ToggleOff } else { SoundEvent::ToggleOn });
                }
            },
            ..merged,
            {children}
        }
    }
}

#[component]
pub fn CardFooter(
    #[props(default)] align: CardFooterAlign,
    #[props(default = true)] border: bool,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = try_use_context::<CardContext>();
    if ctx.is_some_and(|c| c.collapsible && (c.collapsed)()) {
        return rsx! {};
    }

    let base = attributes!(div {
        class: Styles::dx_card_footer,
        "data-slot": "card-footer",
        "data-align": align.as_str(),
        "data-border": if border { "true" } else { "false" },
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged, {children} }
    }
}
