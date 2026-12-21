use dioxus::prelude::*;
use dioxus_icons::lucide::{ChevronLeft, ChevronRight};
use dioxus_primitives::Carousel as CarouselPrimitive;
pub use dioxus_primitives::Carousel::CarouselOrientation;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarouselVariant {
    #[default]
    Default,
    Cards,
    FullBleed,
}

impl CarouselVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Cards => "cards",
            Self::FullBleed => "full-bleed",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarouselIndicatorStyle {
    #[default]
    Dots,
    Pills,
    Bar,
}

impl CarouselIndicatorStyle {
    fn as_str(self) -> &'static str {
        match self {
            Self::Dots => "dots",
            Self::Pills => "pills",
            Self::Bar => "bar",
        }
    }
}

#[css_module("/src/components/carousel/style.css")]
pub struct Styles;

#[derive(Props, Clone, PartialEq)]
pub struct StyledCarouselProps {
    pub count: usize,
    #[props(default)]
    pub index: ReadSignal<Option<usize>>,
    #[props(default)]
    pub default_index: usize,
    #[props(default)]
    pub on_index_change: Callback<usize>,
    #[props(default)]
    pub loop_slides: bool,
    #[props(default)]
    pub orientation: CarouselOrientation,
    #[props(default)]
    pub variant: CarouselVariant,
    #[props(default = "Carousel".to_string())]
    pub aria_label: String,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn Carousel(props: StyledCarouselProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_carousel,
        "data-variant": props.variant.as_str(),
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        CarouselPrimitive::Root {
            count: props.count,
            index: props.index,
            default_index: props.default_index,
            on_index_change: props.on_index_change,
            loop_slides: props.loop_slides,
            orientation: props.orientation,
            aria_label: props.aria_label,
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn CarouselViewport(props: CarouselPrimitive::ViewportProps) -> Element {
    rsx! {
        CarouselPrimitive::Viewport {
            class: Styles::dx_carousel_viewport,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn CarouselTrack(props: CarouselPrimitive::TrackProps) -> Element {
    rsx! {
        CarouselPrimitive::Track {
            class: Styles::dx_carousel_track,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn CarouselSlide(props: CarouselPrimitive::SlideProps) -> Element {
    rsx! {
        CarouselPrimitive::Slide {
            class: Styles::dx_carousel_slide,
            index: props.index,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn CarouselPrevious(props: CarouselPrimitive::PreviousProps) -> Element {
    let base = attributes!(button {
        class: Styles::dx_carousel_nav,
        "data-dir": "prev",
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        CarouselPrimitive::Previous {
            attributes: merged,
            if props.children == VNode::empty() {
                ChevronLeft { size: "18px" }
            } else {
                {props.children}
            }
        }
    }
}

#[component]
pub fn CarouselNext(props: CarouselPrimitive::NextProps) -> Element {
    let base = attributes!(button {
        class: Styles::dx_carousel_nav,
        "data-dir": "next",
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        CarouselPrimitive::Next {
            attributes: merged,
            if props.children == VNode::empty() {
                ChevronRight { size: "18px" }
            } else {
                {props.children}
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct StyledCarouselIndicatorsProps {
    #[props(default)]
    pub style: CarouselIndicatorStyle,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn CarouselIndicators(props: StyledCarouselIndicatorsProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_carousel_indicators,
        "data-indicator-style": props.style.as_str(),
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        CarouselPrimitive::Indicators {
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn CarouselIndicator(props: CarouselPrimitive::IndicatorProps) -> Element {
    rsx! {
        CarouselPrimitive::Indicator {
            class: Styles::dx_carousel_indicator,
            index: props.index,
            attributes: props.attributes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::alert::{
        Alert, AlertActions, AlertAppearance, AlertDescription, AlertTitle, AlertVariant,
    };
    use crate::components::avatar::{
        avatar_color_index, avatar_initials, Avatar, AvatarBadge, AvatarBadgePosition,
        AvatarBadgeVariant, AvatarFallback, AvatarGroup, AvatarGroupSpacing, AvatarImageSize,
        AvatarProfile, AvatarShape, AvatarStatus,
    };
    use crate::components::card::{
        Card, CardAccent, CardAction, CardActions, CardBody, CardCollapseTrigger, CardContent,
        CardDescription, CardDivider, CardEyebrow, CardFooter, CardFooterAlign, CardHeader,
        CardInset, CardInsetVariant, CardMedia, CardOrientation, CardPadding, CardTags, CardTitle,
        CardVariant,
    };
    use crate::components::skeleton::{
        Skeleton, SkeletonAnimation, SkeletonCard, SkeletonText, SkeletonVariant,
    };
    use crate::components::stepper::{
        Stepper, StepperDescription, StepperIndicator, StepperItem, StepperSeparator, StepperSize,
        StepperTitle, StepperTrigger, StepperVariant,
    };

    #[test]
    fn avatar_initials_and_color_helpers_work() {
        assert_eq!(avatar_initials("Muhammad Ahsan"), "MA");
        assert_eq!(avatar_initials("Dioxus"), "DI");
        assert_eq!(avatar_initials("  "), "");
        assert!(avatar_color_index("Muhammad Ahsan") < 8);
    }

    #[test]
    fn batch10_feedback_and_display_render_all_variants_and_slots_via_ssr() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Alert {
                    variant: AlertVariant::Success,
                    appearance: AlertAppearance::LeftAccent,
                    dismissible: true,
                    compact: false,
                    actions: Some(rsx! { AlertActions { button { "Undo" } } }),
                    AlertTitle { "Deployment live" }
                    AlertDescription { "All 10 patches verified." }
                }
                // Integration Card (top accent, leading monogram, status pill, tags, inset credential panel, inline actions)
                Card {
                    variant: CardVariant::Default,
                    padding: CardPadding::Md,
                    accent: CardAccent::Top,
                    accent_color: Some("#111827".to_string()),
                    collapsible: true,
                    CardHeader {
                        leading: Some(rsx! { span { "D1" } }),
                        CardTitle { "Workers SQLite (Cloudflare D1)" }
                        CardDescription { "Zero-Egress Edge Database" }
                        CardAction {
                            span { "Connected · 11ms" }
                            CardCollapseTrigger { "Toggle" }
                        }
                    }
                    CardContent {
                        p { "Bind your Cloudflare D1 SQLite database." }
                        CardTags {
                            span { "$0 BYO Cloudflare" }
                            span { "Edge SQLite" }
                        }
                        CardInset { variant: CardInsetVariant::Monospace,
                            div { "selfima-edge-db" }
                            div { "Token: cf_d1_••••••41b9" }
                        }
                        CardDivider {}
                        CardActions { align: CardFooterAlign::Start,
                            button { "Configure" }
                            button { "Test Ping" }
                        }
                    }
                }
                // Theme Preview Card (inset media with floating overlay, eyebrow meta, right actions)
                Card {
                    variant: CardVariant::Elevated,
                    orientation: CardOrientation::Vertical,
                    selectable: true,
                    selected: true,
                    CardMedia {
                        inset: true,
                        aspect_ratio: Some("16 / 9".to_string()),
                        overlay_top_right: Some(rsx! { span { "Active" } }),
                        div { "Preview frame" }
                    }
                    CardBody {
                        CardHeader {
                            CardEyebrow { "Portfolio · Selfima Studio · v2.4.0" }
                            CardTitle { "Atelier Editorial" }
                            CardDescription { "Minimalist essay & case-study layout." }
                        }
                        CardFooter { align: CardFooterAlign::End, border: false,
                            button { "Details" }
                            button { "Deactivate" }
                        }
                    }
                }
                // Link Card
                Card {
                    href: Some("https://dioxuslabs.com".to_string()),
                    CardHeader {
                        CardTitle { "Cloudflare Edge & Domains" }
                        CardAction { span { "Edge" } }
                    }
                }
                // Rich Avatars: auto-initials, pulsing status, corner badge, gradient ring, editable, group, profile chip
                AvatarGroup {
                    spacing: AvatarGroupSpacing::Normal,
                    expand_on_hover: true,
                    overflow_count: Some(4usize),
                    Avatar {
                        size: AvatarImageSize::Medium,
                        shape: AvatarShape::Circle,
                        status: Some(AvatarStatus::Online),
                        status_position: AvatarBadgePosition::BottomRight,
                        status_pulse: true,
                        ring_gradient: true,
                        badge: Some(rsx! { AvatarBadge { variant: AvatarBadgeVariant::Primary, "3" } }),
                        badge_position: AvatarBadgePosition::TopRight,
                        AvatarFallback { name: Some("Muhammad Ahsan".to_string()), auto_color: true }
                    }
                    Avatar {
                        size: AvatarImageSize::Large,
                        shape: AvatarShape::Rounded,
                        editable: true,
                        AvatarFallback { "DU" }
                    }
                }
                AvatarProfile {
                    avatar: rsx! {
                        Avatar {
                            size: AvatarImageSize::Small,
                            status: Some(AvatarStatus::Online),
                            AvatarFallback { name: Some("Selfima Studio".to_string()), auto_color: true }
                        }
                    },
                    title: "Selfima Studio".to_string(),
                    subtitle: Some("Maintainer · Petaling Jaya".to_string()),
                    interactive: true,
                }
                Skeleton {
                    variant: SkeletonVariant::Rounded,
                    animation: SkeletonAnimation::Shimmer,
                    width: Some("120px".to_string()),
                    height: Some("24px".to_string()),
                }
                SkeletonText { lines: 3usize }
                SkeletonCard { show_media: true, show_avatar: true }
                Stepper {
                    default_step: 1usize,
                    variant: StepperVariant::Outline,
                    size: StepperSize::Md,
                    StepperItem { index: 0usize,
                        StepperTrigger {
                            StepperIndicator { completed: true, "1" }
                            StepperTitle { "Setup" }
                            StepperDescription { "Done" }
                        }
                        StepperSeparator {}
                    }
                    StepperItem { index: 1usize,
                        StepperTrigger {
                            StepperIndicator { loading: true, "2" }
                            StepperTitle { "Verify" }
                        }
                    }
                }
                Carousel {
                    count: 2usize,
                    variant: CarouselVariant::Cards,
                    CarouselViewport {
                        CarouselTrack {
                            CarouselSlide { index: 0usize, "Slide 1" }
                            CarouselSlide { index: 1usize, "Slide 2" }
                        }
                    }
                    CarouselPrevious {}
                    CarouselNext {}
                    CarouselIndicators {
                        style: CarouselIndicatorStyle::Pills,
                        CarouselIndicator { index: 0usize }
                        CarouselIndicator { index: 1usize }
                    }
                }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(r#"data-appearance="left-accent""#));
        assert!(html.contains(r#"data-accent="top""#));
        assert!(html.contains(r#"data-slot="card-leading""#));
        assert!(html.contains(r#"data-slot="card-tags""#));
        assert!(html.contains(r#"data-slot="card-inset""#));
        assert!(html.contains(r#"data-slot="card-actions""#));
        assert!(html.contains(r#"data-slot="card-eyebrow""#));
        assert!(html.contains(r#"data-inset="true""#));
        assert!(html.contains(r#"data-slot="card-collapse-trigger""#));
        assert!(html.contains(r#"href="https://dioxuslabs.com""#));
        assert!(html.contains(r#"data-pulse="true""#));
        assert!(html.contains(r#"data-ring-gradient="true""#));
        assert!(html.contains(r#"data-editable="true""#));
        assert!(html.contains(r#"data-slot="avatar-badge""#));
        assert!(html.contains(r#"data-slot="avatar-profile""#));
        assert!(html.contains("MA"));
        assert!(html.contains("+4"));
        assert!(html.contains(r#"data-animation="shimmer""#));
        assert!(html.contains(r#"data-completed="true""#));
        assert!(html.contains(r#"data-indicator-style="pills""#));
    }
}
