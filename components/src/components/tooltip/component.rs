use dioxus::prelude::*;
use dioxus_primitives::{
    dioxus_attributes::attributes, merge_attributes, ContentAlign, ContentSide, Tooltip,
};

#[css_module("/src/components/tooltip/style.css")]
pub struct Styles;

/// Visual theme variant for [`TooltipContent()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum TooltipVariant {
    /// High-contrast inverted tooltip (default).
    #[default]
    Default,
    /// Light card-style tooltip with subtle border.
    Light,
    /// Informational accent tooltip.
    Info,
    /// Warning/caution tooltip.
    Warning,
    /// Error/destructive tooltip.
    Error,
}

impl TooltipVariant {
    fn as_str(self) -> &'static str {
        match self {
            TooltipVariant::Default => "default",
            TooltipVariant::Light => "light",
            TooltipVariant::Info => "info",
            TooltipVariant::Warning => "warning",
            TooltipVariant::Error => "error",
        }
    }
}

/// Size preset for [`TooltipContent()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum TooltipSize {
    /// Compact single-line tooltip.
    Sm,
    /// Standard tooltip (default).
    #[default]
    Md,
    /// Rich multi-line tooltip.
    Lg,
}

impl TooltipSize {
    fn as_str(self) -> &'static str {
        match self {
            TooltipSize::Sm => "sm",
            TooltipSize::Md => "md",
            TooltipSize::Lg => "lg",
        }
    }
}

#[component]
pub fn Tooltip(props: Tooltip::RootProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_tooltip,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Tooltip::Root {
            disabled: props.disabled,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn TooltipTrigger(props: Tooltip::TriggerProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_tooltip_trigger,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Tooltip::Trigger {
            id: props.id,
            as: props.r#as,
            toggle_on_tap: props.toggle_on_tap,
            attributes: merged,
            {props.children}
        }
    }
}

/// Props for [`TooltipContent()`].
#[derive(Props, Clone, PartialEq)]
pub struct TooltipContentProps {
    /// Optional DOM id.
    #[props(default)]
    pub id: ReadSignal<Option<String>>,

    /// Placement side relative to trigger.
    #[props(default = ContentSide::Top)]
    pub side: ContentSide,

    /// Alignment relative to trigger.
    #[props(default = ContentAlign::Center)]
    pub align: ContentAlign,

    /// Visual theme variant (`Default`, `Light`, `Info`, `Warning`, `Error`).
    #[props(default)]
    pub variant: TooltipVariant,

    /// Size preset (`Sm`, `Md`, `Lg`).
    #[props(default)]
    pub size: TooltipSize,

    /// Whether to render the directional pointer arrow (default `true`).
    #[props(default = true)]
    pub arrow: bool,

    /// Optional bold heading rendered above the body text for rich multi-line tooltips.
    #[props(default)]
    pub title: Option<String>,

    /// Allow pointer interaction inside the tooltip (e.g. hovering links or copying text).
    #[props(default)]
    pub interactive: bool,

    /// Optional keyboard shortcut keycap displayed inline (e.g. `"Ctrl+K"`, `"Space"`).
    #[props(default)]
    pub shortcut: Option<String>,

    /// Optional custom CSS max-width (e.g. `"18rem"`).
    #[props(default)]
    pub max_width: Option<String>,

    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Tooltip body content.
    pub children: Element,
}

#[component]
pub fn TooltipContent(props: TooltipContentProps) -> Element {
    let style_str = props
        .max_width
        .map(|w| format!("max-width: {w};"))
        .unwrap_or_default();
    let has_title = props.title.is_some();
    let base = attributes!(div {
        class: Styles::dx_tooltip_content,
        "data-variant": props.variant.as_str(),
        "data-size": props.size.as_str(),
        "data-arrow": if props.arrow { "true" } else { "false" },
        "data-interactive": if props.interactive { "true" } else { "false" },
        "data-rich": if has_title { "true" } else { "false" },
        style: "{style_str}",
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Tooltip::Popup {
            id: props.id,
            side: props.side,
            align: props.align,
            attributes: merged,
            if let Some(heading) = props.title {
                div { class: Styles::dx_tooltip_rich,
                    div { class: Styles::dx_tooltip_rich_head,
                        span { class: Styles::dx_tooltip_title, "{heading}" }
                        if let Some(kbd) = props.shortcut {
                            kbd { class: Styles::dx_tooltip_kbd, "{kbd}" }
                        }
                    }
                    span { class: Styles::dx_tooltip_text, {props.children} }
                }
            } else {
                span { class: Styles::dx_tooltip_text, {props.children} }
                if let Some(kbd) = props.shortcut {
                    kbd { class: Styles::dx_tooltip_kbd, "{kbd}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alert_dialog::{
        AlertDialog, AlertDialogAction, AlertDialogActions, AlertDialogActionsLayout,
        AlertDialogCancel, AlertDialogConfirmInput, AlertDialogDescription, AlertDialogFooter,
        AlertDialogHeader, AlertDialogIntent, AlertDialogSize, AlertDialogTitle,
    };
    use crate::dialog::{
        Dialog, DialogBackdropBlur, DialogBody, DialogClose, DialogDescription, DialogFooter,
        DialogFooterAlign, DialogHeader, DialogPlacement, DialogSize, DialogTitle,
    };
    use crate::drawer::{
        Drawer, DrawerBackdrop, DrawerBody, DrawerClose, DrawerContent, DrawerFooter,
        DrawerFooterAlign, DrawerHandle, DrawerHeader, DrawerSide, DrawerSize, DrawerTitle,
        DrawerVariant,
    };
    use crate::popover::{
        PopoverBody, PopoverClose, PopoverContent, PopoverFooter, PopoverFooterAlign,
        PopoverHeader, PopoverRoot, PopoverSize, PopoverTrigger, PopoverVariant,
    };

    #[test]
    fn batch6_overlays_render_all_variants_and_slots_via_ssr() {
        #[component]
        fn Demo() -> Element {
            rsx! {
                div {
                    Dialog {
                        default_open: true,
                        size: DialogSize::Lg,
                        placement: DialogPlacement::BottomSheet,
                        backdrop_blur: DialogBackdropBlur::Md,
                        show_close_button: true,
                        maximizable: true,
                        default_maximized: true,
                        loading: true,
                        loading_text: Some("Exporting video...".to_string()),
                        progress: Some(68.0),
                        DialogHeader {
                            DialogTitle { "Stream Settings" }
                            DialogDescription { "Configure hardware decoding" }
                        }
                        DialogBody { "Scrollable settings content" }
                        DialogFooter { align: DialogFooterAlign::Stretch,
                            DialogClose { "Close" }
                        }
                    }

                    AlertDialog {
                        default_open: true,
                        intent: AlertDialogIntent::Warning,
                        size: AlertDialogSize::Sm,
                        blur_backdrop: true,
                        AlertDialogHeader {
                            AlertDialogTitle { "Reset Preferences?" }
                            AlertDialogDescription { "This clears saved EQ presets." }
                        }
                        AlertDialogConfirmInput { expected: "RESET".to_string() }
                        AlertDialogFooter {
                            span { "Don't ask again" }
                            AlertDialogActions { layout: AlertDialogActionsLayout::Stretch,
                                AlertDialogCancel { "Cancel" }
                                AlertDialogAction { loading: true, loading_text: Some("Resetting...".to_string()), "Reset" }
                            }
                        }
                    }

                    Drawer {
                        default_open: true,
                        side: DrawerSide::Right,
                        size: DrawerSize::Lg,
                        variant: DrawerVariant::Floating,
                        modal: false,
                        blur_backdrop: true,
                        maximizable: true,
                        loading: true,
                        loading_text: Some("Syncing queue...".to_string()),
                        progress: Some(f64::NAN),
                        DrawerBackdrop {}
                        DrawerContent {
                            DrawerHandle {}
                            DrawerHeader {
                                DrawerTitle { "Playlist Queue" }
                            }
                            DrawerBody { "Track list" }
                            DrawerFooter { align: DrawerFooterAlign::Between,
                                DrawerClose { "Done" }
                            }
                        }
                    }

                    PopoverRoot { default_open: true,
                        PopoverTrigger { "Audio Output" }
                        PopoverContent {
                            variant: PopoverVariant::Glass,
                            size: PopoverSize::Md,
                            arrow: true,
                            loading: true,
                            loading_text: Some("Applying...".to_string()),
                            PopoverHeader {
                                "Output Device"
                                PopoverClose {}
                            }
                            PopoverBody { "HDMI / Bluetooth" }
                            PopoverFooter { align: PopoverFooterAlign::Stretch, "Apply" }
                        }
                    }

                    Tooltip { default_open: true,
                        TooltipTrigger { toggle_on_tap: true, "Play" }
                        TooltipContent {
                            variant: TooltipVariant::Info,
                            size: TooltipSize::Lg,
                            arrow: true,
                            interactive: true,
                            title: Some("Hardware Decode".to_string()),
                            shortcut: Some("Space".to_string()),
                            "Toggle playback"
                        }
                    }
                }
            }
        }

        let mut dom = VirtualDom::new(Demo);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(r#"data-maximized="true""#));
        assert!(html.contains(r#"data-loading="true""#));
        assert!(html.contains(r#"role="progressbar""#));
        assert!(html.contains("Exporting video..."));
        assert!(html.contains(r#"data-align="stretch""#));
        assert!(html.contains(r#"data-intent="warning""#));
        assert!(html.contains("RESET"));
        assert!(html.contains(r#"data-layout="stretch""#));
        assert!(html.contains("Resetting..."));
        assert!(html.contains(r#"data-variant="floating""#));
        assert!(html.contains(r#"data-modal="false""#));
        assert!(html.contains("Syncing queue..."));
        assert!(html.contains(r#"data-variant="glass""#));
        assert!(html.contains("Applying..."));
        assert!(html.contains(r#"data-arrow="true""#));
        assert!(html.contains(r#"data-interactive="true""#));
        assert!(html.contains("Hardware Decode"));
        assert!(html.contains("Space"));
        assert!(html.contains(r#"data-toggle-on-tap="true""#));
    }
}
