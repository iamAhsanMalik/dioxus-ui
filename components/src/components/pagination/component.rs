use dioxus::prelude::*;
use dioxus_icons::lucide::{ChevronLeft, ChevronRight, ChevronsLeft, ChevronsRight, Ellipsis};

#[css_module("/src/components/pagination/style.css")]
pub struct Styles;

/// A token returned by [`compute_page_range`] representing either a numbered page or an ellipsis gap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaginationToken {
    /// A 1-based page number.
    Page(usize),
    /// Collapsed gap (`...`) between non-adjacent page numbers.
    Ellipsis,
}

/// Computes a smart, bounded pagination sequence with configurable sibling and boundary counts.
///
/// Always clamps `current_page` into `1..=total_pages`. Returns an empty vector when `total_pages == 0`.
pub fn compute_page_range(
    current_page: usize,
    total_pages: usize,
    sibling_count: usize,
    boundary_count: usize,
) -> Vec<PaginationToken> {
    if total_pages == 0 {
        return Vec::new();
    }
    let current = current_page.clamp(1, total_pages);
    let boundary = boundary_count.min(total_pages);
    let total_slots = boundary * 2 + sibling_count * 2 + 3;
    if total_pages <= total_slots {
        return (1..=total_pages).map(PaginationToken::Page).collect();
    }

    let left_sibling = current.saturating_sub(sibling_count).max(boundary + 2);
    let right_sibling = (current + sibling_count).min(total_pages.saturating_sub(boundary + 1));

    let show_left_ellipsis = left_sibling > boundary + 2;
    let show_right_ellipsis = right_sibling < total_pages.saturating_sub(boundary + 1);

    let mut tokens = Vec::new();
    for p in 1..=boundary {
        tokens.push(PaginationToken::Page(p));
    }

    if !show_left_ellipsis && show_right_ellipsis {
        let left_end = (boundary + 2 + sibling_count * 2).min(total_pages);
        for p in (boundary + 1)..=left_end {
            tokens.push(PaginationToken::Page(p));
        }
        tokens.push(PaginationToken::Ellipsis);
        for p in (total_pages - boundary + 1)..=total_pages {
            tokens.push(PaginationToken::Page(p));
        }
    } else if show_left_ellipsis && !show_right_ellipsis {
        tokens.push(PaginationToken::Ellipsis);
        let right_start = total_pages
            .saturating_sub(boundary + 1 + sibling_count * 2)
            .max(boundary + 1);
        for p in right_start..=total_pages {
            tokens.push(PaginationToken::Page(p));
        }
    } else {
        if show_left_ellipsis {
            tokens.push(PaginationToken::Ellipsis);
        } else if boundary + 1 < left_sibling {
            for p in (boundary + 1)..left_sibling {
                tokens.push(PaginationToken::Page(p));
            }
        }
        for p in left_sibling..=right_sibling {
            tokens.push(PaginationToken::Page(p));
        }
        if show_right_ellipsis {
            tokens.push(PaginationToken::Ellipsis);
        } else if right_sibling < total_pages.saturating_sub(boundary) {
            for p in (right_sibling + 1)..=(total_pages - boundary) {
                tokens.push(PaginationToken::Page(p));
            }
        }
        for p in (total_pages - boundary + 1)..=total_pages {
            tokens.push(PaginationToken::Page(p));
        }
    }

    tokens
}

/// Visual variant for [`Pagination()`].
#[derive(Copy, Clone, PartialEq, Eq, Default)]
pub enum PaginationVariant {
    /// Outlined active page button (default).
    #[default]
    Default,
    /// Solid accent-filled active page button.
    Solid,
    /// Minimal borderless links.
    Ghost,
    /// Circular/pill-shaped page buttons.
    Pill,
}

impl PaginationVariant {
    fn as_str(self) -> &'static str {
        match self {
            PaginationVariant::Default => "default",
            PaginationVariant::Solid => "solid",
            PaginationVariant::Ghost => "ghost",
            PaginationVariant::Pill => "pill",
        }
    }
}

/// Size preset for [`Pagination()`].
#[derive(Copy, Clone, PartialEq, Eq, Default)]
pub enum PaginationSize {
    /// Compact buttons for dense tables.
    Sm,
    /// Standard size (default).
    #[default]
    Md,
    /// Large touch-friendly buttons.
    Lg,
}

impl PaginationSize {
    fn as_str(self) -> &'static str {
        match self {
            PaginationSize::Sm => "sm",
            PaginationSize::Md => "md",
            PaginationSize::Lg => "lg",
        }
    }
}

#[derive(Copy, Clone, PartialEq, Default)]
#[non_exhaustive]
pub enum PaginationLinkSize {
    #[default]
    Icon,
    Default,
}

impl PaginationLinkSize {
    pub fn class(&self) -> &'static str {
        match self {
            PaginationLinkSize::Icon => "icon",
            PaginationLinkSize::Default => "default",
        }
    }
}

#[derive(Copy, Clone, PartialEq)]
#[non_exhaustive]
pub enum PaginationLinkKind {
    First,
    Previous,
    Next,
    Last,
}

impl PaginationLinkKind {
    pub fn attr(&self) -> &'static str {
        match self {
            PaginationLinkKind::First => "first",
            PaginationLinkKind::Previous => "previous",
            PaginationLinkKind::Next => "next",
            PaginationLinkKind::Last => "last",
        }
    }
}

#[component]
pub fn Pagination(
    #[props(default)] variant: PaginationVariant,
    #[props(default)] size: PaginationSize,
    #[props(default)] compact: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        nav {
            class: Styles::dx_pagination,
            "data-slot": "pagination",
            "data-variant": variant.as_str(),
            "data-size": size.as_str(),
            "data-compact": compact,
            role: "navigation",
            aria_label: "pagination",
            ..attributes,
            {children}
        }
    }
}

#[component]
pub fn PaginationContent(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        ul {
            class: Styles::dx_pagination_content,
            "data-slot": "pagination-content",
            ..attributes,
            {children}
        }
    }
}

#[component]
pub fn PaginationItem(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        li {
            "data-slot": "pagination-item",
            ..attributes,
            {children}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct PaginationLinkProps {
    #[props(default)]
    pub is_active: bool,
    #[props(default)]
    pub disabled: bool,
    #[props(default)]
    pub size: PaginationLinkSize,
    #[props(default)]
    pub data_kind: Option<PaginationLinkKind>,
    onclick: Option<EventHandler<MouseEvent>>,
    onmousedown: Option<EventHandler<MouseEvent>>,
    onmouseup: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)]
    #[props(extends = a)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn PaginationLink(props: PaginationLinkProps) -> Element {
    let aria_current = if props.is_active { Some("page") } else { None };
    let data_kind = props.data_kind.map(|kind| kind.attr());
    let disabled = props.disabled;
    rsx! {
        a {
            class: Styles::dx_pagination_link,
            "data-slot": "pagination-link",
            "data-active": props.is_active,
            "data-disabled": disabled,
            "data-size": props.size.class(),
            "data-kind": data_kind,
            aria_current: aria_current,
            aria_disabled: if disabled { Some("true") } else { None },
            tabindex: if disabled { "-1" } else { "0" },
            onclick: move |event| {
                if disabled {
                    event.prevent_default();
                    return;
                }
                if let Some(f) = &props.onclick {
                    f.call(event);
                }
            },
            onkeydown: move |event: KeyboardEvent| {
                let is_activate = matches!(event.key(), Key::Named(NamedKey::Enter))
                    || matches!(event.key(), Key::Character(ref s) if s == " ");
                if is_activate {
                    event.prevent_default();
                    if !disabled {
                        if let Some(f) = &props.onclick {
                            f.call(synthetic_mouse_event());
                        }
                    }
                }
            },
            onmousedown: move |event| {
                if disabled {
                    return;
                }
                if let Some(f) = &props.onmousedown {
                    f.call(event);
                }
            },
            onmouseup: move |event| {
                if disabled {
                    return;
                }
                if let Some(f) = &props.onmouseup {
                    f.call(event);
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn PaginationFirst(
    #[props(default)] disabled: bool,
    #[props(default)] label: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
    onmousedown: Option<EventHandler<MouseEvent>>,
    onmouseup: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)]
    #[props(extends = a)]
    attributes: Vec<Attribute>,
) -> Element {
    let text = label.unwrap_or_else(|| "First".to_string());
    rsx! {
        PaginationLink {
            disabled,
            size: PaginationLinkSize::Default,
            aria_label: "Go to first page",
            data_kind: Some(PaginationLinkKind::First),
            onclick,
            onmousedown,
            onmouseup,
            attributes,
            ChevronsLeft { size: "1rem" }
            span { class: Styles::dx_pagination_label, "{text}" }
        }
    }
}

#[component]
pub fn PaginationPrevious(
    #[props(default)] disabled: bool,
    #[props(default)] label: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
    onmousedown: Option<EventHandler<MouseEvent>>,
    onmouseup: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)]
    #[props(extends = a)]
    attributes: Vec<Attribute>,
) -> Element {
    let text = label.unwrap_or_else(|| "Previous".to_string());
    rsx! {
        PaginationLink {
            disabled,
            size: PaginationLinkSize::Default,
            aria_label: "Go to previous page",
            data_kind: Some(PaginationLinkKind::Previous),
            onclick,
            onmousedown,
            onmouseup,
            attributes,
            ChevronLeft { size: "1rem" }
            span { class: Styles::dx_pagination_label, "{text}" }
        }
    }
}

#[component]
pub fn PaginationNext(
    #[props(default)] disabled: bool,
    #[props(default)] label: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
    onmousedown: Option<EventHandler<MouseEvent>>,
    onmouseup: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)]
    #[props(extends = a)]
    attributes: Vec<Attribute>,
) -> Element {
    let text = label.unwrap_or_else(|| "Next".to_string());
    rsx! {
        PaginationLink {
            disabled,
            size: PaginationLinkSize::Default,
            aria_label: "Go to next page",
            data_kind: Some(PaginationLinkKind::Next),
            onclick,
            onmousedown,
            onmouseup,
            attributes,
            span { class: Styles::dx_pagination_label, "{text}" }
            ChevronRight { size: "1rem" }
        }
    }
}

#[component]
pub fn PaginationLast(
    #[props(default)] disabled: bool,
    #[props(default)] label: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
    onmousedown: Option<EventHandler<MouseEvent>>,
    onmouseup: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)]
    #[props(extends = a)]
    attributes: Vec<Attribute>,
) -> Element {
    let text = label.unwrap_or_else(|| "Last".to_string());
    rsx! {
        PaginationLink {
            disabled,
            size: PaginationLinkSize::Default,
            aria_label: "Go to last page",
            data_kind: Some(PaginationLinkKind::Last),
            onclick,
            onmousedown,
            onmouseup,
            attributes,
            span { class: Styles::dx_pagination_label, "{text}" }
            ChevronsRight { size: "1rem" }
        }
    }
}

#[component]
pub fn PaginationEllipsis(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        span {
            class: Styles::dx_pagination_ellipsis,
            "data-slot": "pagination-ellipsis",
            ..attributes,
            span { aria_hidden: "true", Ellipsis { size: "1rem" } }
            span { class: Styles::dx_sr_only, "More pages" }
        }
    }
}

/// Displays a summary readout such as `"Page 3 of 12"` or `"Showing 21–40 of 240"`.
#[component]
pub fn PaginationSummary(
    current_page: usize,
    total_pages: usize,
    #[props(default)] total_items: Option<usize>,
    #[props(default)] page_size: Option<usize>,
    #[props(default)] label: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let safe_total_pages = total_pages.max(1);
    let clamped_page = current_page.clamp(1, safe_total_pages);
    let text = if let Some(custom) = label {
        custom
    } else if let (Some(total), Some(size)) = (total_items, page_size) {
        if total == 0 || size == 0 {
            "0 items".to_string()
        } else {
            let max_page = total.div_ceil(size).max(1);
            let page = current_page.clamp(1, max_page);
            let start = (page - 1) * size + 1;
            let end = (start + size - 1).min(total);
            format!("Showing {start}–{end} of {total}")
        }
    } else if total_pages == 0 {
        "0 pages".to_string()
    } else {
        format!("Page {clamped_page} of {safe_total_pages}")
    };

    rsx! {
        span {
            class: Styles::dx_pagination_summary,
            "data-slot": "pagination-summary",
            aria_live: "polite",
            ..attributes,
            "{text}"
        }
    }
}

/// Accessible page-size selector (`10`, `25`, `50`, `100` per page).
#[component]
pub fn PaginationPageSize(
    value: usize,
    #[props(default = vec![10, 25, 50, 100])] options: Vec<usize>,
    #[props(default = "Rows:".to_string())] label: String,
    #[props(default)] on_change: Callback<usize>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        label {
            class: Styles::dx_pagination_page_size,
            "data-slot": "pagination-page-size",
            ..attributes,
            span { class: Styles::dx_pagination_control_label, "{label}" }
            select {
                class: Styles::dx_pagination_select,
                value: "{value}",
                onchange: move |evt| {
                    if let Ok(parsed) = evt.value().parse::<usize>() {
                        on_change.call(parsed);
                    }
                },
                for opt in options {
                    option {
                        value: "{opt}",
                        selected: opt == value,
                        "{opt}"
                    }
                }
            }
        }
    }
}

/// Quick numeric page jumper (`Go to page`) with mobile `inputmode="numeric"` support.
#[component]
pub fn PaginationJumpTo(
    total_pages: usize,
    #[props(default = "Go to:".to_string())] label: String,
    #[props(default = "Page".to_string())] placeholder: String,
    #[props(default)] on_jump: Callback<usize>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let mut draft = use_signal(String::new);

    let mut submit_jump = move || {
        if let Ok(parsed) = draft().trim().parse::<usize>() {
            if total_pages > 0 {
                on_jump.call(parsed.clamp(1, total_pages));
                draft.set(String::new());
            }
        }
    };

    rsx! {
        label {
            class: Styles::dx_pagination_jump,
            "data-slot": "pagination-jump",
            ..attributes,
            span { class: Styles::dx_pagination_control_label, "{label}" }
            input {
                class: Styles::dx_pagination_input,
                r#type: "text",
                inputmode: "numeric",
                pattern: "[0-9]*",
                placeholder: "{placeholder}",
                value: "{draft}",
                aria_label: "{label}",
                oninput: move |evt| draft.set(evt.value()),
                onkeydown: move |evt| {
                    if evt.key() == Key::Named(NamedKey::Enter) {
                        evt.prevent_default();
                        submit_jump();
                    }
                },
            }
            button {
                r#type: "button",
                class: Styles::dx_pagination_link,
                "data-slot": "pagination-jump-submit",
                disabled: total_pages == 0,
                aria_label: "Go to entered page",
                onclick: move |_| submit_jump(),
                "Go"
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accordion::{
        Accordion, AccordionContent, AccordionIconPosition, AccordionItem, AccordionSize,
        AccordionTrigger, AccordionVariant,
    };
    use crate::breadcrumb::{
        Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbList,
        BreadcrumbPage, BreadcrumbSeparator, BreadcrumbSize, BreadcrumbVariant,
    };
    use crate::tabs::{
        TabActions, TabContent, TabGroup, TabList, TabTrigger, Tabs, TabsLayout, TabsSize,
        TabsVariant,
    };

    #[test]
    fn compute_page_range_handles_small_and_large_totals() {
        assert_eq!(compute_page_range(1, 0, 1, 1), vec![]);
        assert_eq!(
            compute_page_range(1, 5, 1, 1),
            vec![
                PaginationToken::Page(1),
                PaginationToken::Page(2),
                PaginationToken::Page(3),
                PaginationToken::Page(4),
                PaginationToken::Page(5),
            ]
        );
        // Middle of 20 pages -> 1 ... 9 10 11 ... 20
        assert_eq!(
            compute_page_range(10, 20, 1, 1),
            vec![
                PaginationToken::Page(1),
                PaginationToken::Ellipsis,
                PaginationToken::Page(9),
                PaginationToken::Page(10),
                PaginationToken::Page(11),
                PaginationToken::Ellipsis,
                PaginationToken::Page(20),
            ]
        );
    }

    #[test]
    fn batch5_tabs_accordion_breadcrumb_pagination_render_via_ssr() {
        #[component]
        fn Demo() -> Element {
            rsx! {
                div {
                    Tabs {
                        default_value: "media".to_string(),
                        variant: TabsVariant::Underline,
                        size: TabsSize::Lg,
                        layout: TabsLayout::Vertical,
                        scrollable: true,
                        TabList {
                            TabGroup {
                                label: Some("Core".to_string()),
                                color: Some("#6366f1".to_string()),
                                TabTrigger {
                                    value: "media".to_string(),
                                    index: 0usize,
                                    badge: Some("4".to_string()),
                                    pinned: true,
                                    closable: true,
                                    "Media"
                                }
                            }
                            TabActions {
                                button { "+" }
                            }
                            TabTrigger {
                                value: "subtitles".to_string(),
                                index: 1usize,
                                "Subtitles"
                            }
                        }
                        TabContent { value: "media".to_string(), index: 0usize, "Media Panel" }
                        TabContent {
                            value: "subtitles".to_string(),
                            index: 1usize,
                            keep_mounted: true,
                            "Preserved Subtitles"
                        }
                    }

                    Accordion {
                        variant: AccordionVariant::Separated,
                        size: AccordionSize::Lg,
                        icon_position: AccordionIconPosition::Left,
                        full_width: true,
                        AccordionItem { index: 0usize, default_open: true,
                            AccordionTrigger {
                                subtitle: Some("Codec & hardware acceleration".to_string()),
                                badge: Some("Pro".to_string()),
                                "Playback Engine"
                            }
                            AccordionContent { "GPU decoding enabled." }
                        }
                    }

                    Breadcrumb {
                        variant: BreadcrumbVariant::Pill,
                        size: BreadcrumbSize::Md,
                        scrollable: true,
                        BreadcrumbList {
                            BreadcrumbItem {
                                BreadcrumbLink { href: Some("#home".to_string()), "Library" }
                            }
                            BreadcrumbSeparator {}
                            BreadcrumbItem {
                                BreadcrumbEllipsis { on_click: move |_| {} }
                            }
                            BreadcrumbSeparator {}
                            BreadcrumbItem {
                                BreadcrumbPage { max_width: Some("10rem".to_string()), "Season 01" }
                            }
                        }
                    }

                    Pagination {
                        variant: PaginationVariant::Solid,
                        size: PaginationSize::Md,
                        PaginationSummary {
                            current_page: 2,
                            total_pages: 10,
                            total_items: Some(200),
                            page_size: Some(20),
                        }
                        PaginationContent {
                            PaginationItem { PaginationFirst { disabled: false } }
                            PaginationItem { PaginationPrevious { disabled: false } }
                            PaginationItem { PaginationLink { is_active: true, "2" } }
                            PaginationItem { PaginationEllipsis {} }
                            PaginationItem { PaginationNext { disabled: false } }
                            PaginationItem { PaginationLast { disabled: false } }
                        }
                        PaginationPageSize { value: 20 }
                        PaginationJumpTo { total_pages: 10 }
                    }
                }
            }
        }

        let mut dom = VirtualDom::new(Demo);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("data-variant=\"underline\""));
        assert!(html.contains("data-layout=\"vertical\""));
        assert!(html.contains("data-pinned=\"true\""));
        assert!(html.contains("--dx-tab-group-color: #6366f1;"));
        assert!(html.contains("Preserved Subtitles"));
        assert!(html.contains("data-variant=\"separated\""));
        assert!(html.contains("hardware acceleration"));
        assert!(html.contains("data-variant=\"pill\""));
        assert!(html.contains("Showing 21–40 of 200"));
        assert!(html.contains("inputmode=\"numeric\""));
    }
}
