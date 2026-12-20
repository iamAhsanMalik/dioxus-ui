use crate::components;
use crate::icons::ComponentIcon;
use crate::layout::{CopyCommandButton, DocsSidebar};
use crate::pages::ComponentInstallCommand;
use crate::theme;
use crate::Route;
use dioxus::prelude::*;
use dioxus_icons::lucide::{
    ArrowRight, BookOpen, ChevronDown, LayoutGrid, Menu, Moon, Search, SlidersHorizontal, Sun, X,
};

#[derive(Clone, Copy)]
pub struct ShellState {
    pub compact_sidebar: Signal<bool>,
    pub search_open: Signal<bool>,
    pub browse_sheet_open: Signal<bool>,
    pub theme_sheet_open: Signal<bool>,
    pub accent: Signal<&'static str>,
    pub version: Signal<&'static str>,
}

impl ShellState {
    pub fn new() -> Self {
        Self {
            compact_sidebar: Signal::new(false),
            search_open: Signal::new(false),
            browse_sheet_open: Signal::new(false),
            theme_sheet_open: Signal::new(false),
            accent: Signal::new("ocean"),
            version: Signal::new("v0.8"),
        }
    }
}

pub fn use_shell_state() -> ShellState {
    use_context::<ShellState>()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RightPanelMode {
    Catalog,
    Docs,
    Component {
        name: &'static str,
        has_variants: bool,
        docs_html: &'static str,
    },
}

#[component]
pub fn VersionDropdown() -> Element {
    let mut shell = use_shell_state();
    let mut open = use_signal(|| false);
    let current = (shell.version)();

    let versions: &[(&'static str, &'static str)] =
        &[("v0.8", "Latest"), ("v0.9", "Next"), ("v0.7", "Legacy")];

    rsx! {
        div { class: "dx-version-wrap",
            button {
                class: "dx-version-trigger",
                r#type: "button",
                aria_label: "{current} — Documentation version",
                aria_expanded: open(),
                onclick: move |_| open.toggle(),
                span { "{current}" }
                ChevronDown { size: "13px" }
            }
            if open() {
                div { class: "dx-version-menu", role: "menu",
                    for (ver, tag) in versions.iter().copied() {
                        button {
                            key: "{ver}",
                            class: if current == ver { "dx-version-option dx-version-option-active" } else { "dx-version-option" },
                            r#type: "button",
                            role: "menuitem",
                            onclick: move |_| {
                                shell.version.set(ver);
                                open.set(false);
                            },
                            span { "{ver}" }
                            span { class: "dx-version-badge", "{tag}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn AccentPicker() -> Element {
    let mut shell = use_shell_state();
    use_effect(move || {
        spawn(async move {
            let persisted = theme::current_accent().await;
            if (shell.accent)() != persisted {
                shell.accent.set(persisted);
            }
        });
    });
    let current = (shell.accent)();

    let presets: &[(&'static str, &'static str, &'static str)] = &[
        (
            "neutral",
            "Neutral accent",
            "dx-accent-dot dx-accent-dot-neutral",
        ),
        ("ocean", "Ocean accent", "dx-accent-dot dx-accent-dot-ocean"),
        (
            "emerald",
            "Emerald accent",
            "dx-accent-dot dx-accent-dot-emerald",
        ),
        ("rose", "Rose accent", "dx-accent-dot dx-accent-dot-rose"),
    ];

    rsx! {
        div { class: "dx-accent-group", role: "group", aria_label: "Accent color",
            for (key, label, base_cls) in presets.iter().copied() {
                button {
                    key: "{key}",
                    class: if current == key { format!("{base_cls} dx-accent-dot-active") } else { base_cls.to_string() },
                    r#type: "button",
                    aria_label: "{label}",
                    title: "{label}",
                    onclick: move |_| {
                        shell.accent.set(key);
                        theme::set_accent(key);
                    },
                }
            }
        }
    }
}

#[component]
pub fn CatalogCardThumb(name: &'static str) -> Element {
    let kind = match name {
        "chart" | "world_map" => "chart",
        "data_grid" | "virtual_list" | "drag_and_drop_list" | "list" => "table",
        "calendar" | "date_picker" | "time_field" => "calendar",
        "bubble" | "message" | "message_scroller" => "chat",
        "command" => "command",
        "dock" | "resizable" | "grid_layout" | "sidebar" => "dock",
        "tabs" | "navbar" | "menubar" | "toolbar" | "breadcrumb" | "pagination" | "stepper" => {
            "tabs"
        }
        "switch" | "checkbox" | "radio_group" | "slider" | "toggle" | "toggle_group" => "controls",
        "dialog" | "alert_dialog" | "sheet" | "drawer" | "popover" | "tooltip" | "hover_card" => {
            "modal"
        }
        "alert" | "toast" | "progress" | "meter" | "spinner" | "skeleton" | "badge" => "feedback",
        _ => "surface",
    };

    rsx! {
        div { class: "dx-catalog-thumb",
            match kind {
                "chart" => rsx! {
                    svg {
                        class: "dx-thumb-svg",
                        view_box: "0 0 180 68",
                        fill: "none",
                        "aria-hidden": "true",
                        defs {
                            linearGradient { id: "dx-thumb-chart-grad", x1: "0", y1: "0", x2: "0", y2: "1",
                                stop { offset: "0%", stop_color: "var(--dx-accent)", stop_opacity: "0.38" }
                                stop { offset: "100%", stop_color: "var(--dx-accent)", stop_opacity: "0" }
                            }
                        }
                        path {
                            d: "M12 52 C 36 44, 48 26, 72 30 C 96 34, 114 22, 134 18 C 150 15, 160 12, 168 10 L 168 62 L 12 62 Z",
                            fill: "url(#dx-thumb-chart-grad)",
                        }
                        path {
                            d: "M12 52 C 36 44, 48 26, 72 30 C 96 34, 114 22, 134 18 C 150 15, 160 12, 168 10",
                            stroke: "var(--dx-accent)",
                            stroke_width: "2.2",
                            stroke_linecap: "round",
                        }
                    }
                },
                "table" => rsx! {
                    div { class: "dx-thumb-table",
                        div { class: "dx-thumb-table-head",
                            span { "Account" }
                            span { "Status" }
                            span { "MRR" }
                        }
                        div { class: "dx-thumb-table-row",
                            span { "Acme" }
                            span { class: "dx-thumb-dot-ok", "Active" }
                            span { "$14k" }
                        }
                        div { class: "dx-thumb-table-row",
                            span { "Oxide" }
                            span { class: "dx-thumb-dot-warn", "Sync" }
                            span { "$4.2k" }
                        }
                    }
                },
                "calendar" => rsx! {
                    div { class: "dx-thumb-cal",
                        for idx in 0..14 {
                            span {
                                key: "{idx}",
                                class: if idx == 4 { "dx-thumb-cal-cell dx-thumb-cal-active" } else if idx == 5 || idx == 6 { "dx-thumb-cal-cell dx-thumb-cal-range" } else { "dx-thumb-cal-cell" },
                            }
                        }
                    }
                },
                "chat" => rsx! {
                    div { class: "dx-thumb-chat",
                        div { class: "dx-thumb-bubble-out", "Add dark mode" }
                        div { class: "dx-thumb-bubble-in", "Done · 0 eval" }
                    }
                },
                "command" => rsx! {
                    div { class: "dx-thumb-cmd",
                        span { "Search docs..." }
                        span { class: "dx-kbd", "⌘K" }
                    }
                },
                "dock" => rsx! {
                    div { class: "dx-thumb-dock",
                        div { class: "dx-thumb-dock-left" }
                        div { class: "dx-thumb-dock-right" }
                    }
                },
                "tabs" => rsx! {
                    div { class: "dx-thumb-tabs",
                        span { class: "dx-thumb-tab dx-thumb-tab-active", "Overview" }
                        span { class: "dx-thumb-tab", "API" }
                        span { class: "dx-thumb-tab", "Code" }
                    }
                },
                "controls" => rsx! {
                    div { class: "dx-thumb-controls",
                        div { class: "dx-thumb-switch",
                            span { class: "dx-thumb-switch-knob" }
                        }
                        div { class: "dx-thumb-slider",
                            span { class: "dx-thumb-slider-fill" }
                        }
                    }
                },
                "modal" => rsx! {
                    div { class: "dx-thumb-modal",
                        div { class: "dx-thumb-bar-lg" }
                        div { class: "dx-thumb-bar-sm" }
                        div { class: "dx-thumb-pill" }
                    }
                },
                "feedback" => rsx! {
                    div { class: "dx-thumb-feedback",
                        span { class: "dx-thumb-status-dot" }
                        div { class: "dx-thumb-bar-lg" }
                    }
                },
                _ => rsx! {
                    div { class: "dx-thumb-surface",
                        div { class: "dx-thumb-bar-lg" }
                        div { class: "dx-thumb-bar-sm" }
                        div { class: "dx-thumb-pill" }
                    }
                },
            }
        }
    }
}

#[component]
pub fn CatalogPage() -> Element {
    let shell = use_shell_state();
    let mut selected_category = use_signal(|| Option::<components::ComponentCategory>::None);
    let mut search_query = use_signal(String::new);

    let total_count = components::DEMOS.len();
    let query_lower = search_query().trim().to_lowercase();

    let filtered: Vec<&crate::ComponentDemoData> = components::DEMOS
        .iter()
        .filter(|demo| {
            let cat_ok = match selected_category() {
                Some(cat) => components::category_of(demo.name) == cat,
                None => true,
            };
            if !cat_ok {
                return false;
            }
            if query_lower.is_empty() {
                return true;
            }
            let display = demo.name.replace('_', " ");
            display.to_lowercase().contains(&query_lower)
                || demo.description.to_lowercase().contains(&query_lower)
        })
        .collect();

    let layout_class = if (shell.compact_sidebar)() {
        "dx-docs-layout dx-docs-layout-compact dx-docs-layout-catalog"
    } else {
        "dx-docs-layout dx-docs-layout-catalog"
    };

    rsx! {
        div { class: "{layout_class}",
            DocsSidebar { active_component: None, catalog_active: true }
            main { class: "dx-catalog-page",
                header { class: "dx-catalog-header",
                    p { class: "dx-docs-eyebrow", "Docs / Catalog" }
                    div { class: "dx-component-page-title-row",
                        h1 { "Component Catalog" }
                        div { class: "dx-component-inline-command",
                            code { "dx components list" }
                            CopyCommandButton { command: "dx components list".to_string() }
                        }
                    }
                    p {
                        "Browse every Dioxus Ui component visually with preview thumbnails, category filters, and instant CLI install."
                    }
                    div { class: "dx-catalog-pills-row",
                        span { class: "dx-meta-chip",
                            span { class: "dx-meta-dot" }
                            "{total_count} Production Components"
                        }
                        span { class: "dx-meta-chip", "Dioxus 0.8" }
                        span { class: "dx-meta-chip", "Zero document::eval" }
                    }
                }
                div { class: "dx-catalog-controls",
                    div { class: "dx-catalog-tabs", role: "tablist", aria_label: "Filter by category",
                        button {
                            class: if selected_category().is_none() { "dx-catalog-tab dx-catalog-tab-active" } else { "dx-catalog-tab" },
                            r#type: "button",
                            role: "tab",
                            aria_selected: selected_category().is_none(),
                            onclick: move |_| selected_category.set(None),
                            "All ({total_count})"
                        }
                        for cat in components::ComponentCategory::ALL.iter().copied() {
                            button {
                                key: "{cat.label()}",
                                class: if selected_category() == Some(cat) { "dx-catalog-tab dx-catalog-tab-active" } else { "dx-catalog-tab" },
                                r#type: "button",
                                role: "tab",
                                aria_selected: selected_category() == Some(cat),
                                onclick: move |_| selected_category.set(Some(cat)),
                                "{cat.label()}"
                            }
                        }
                    }
                    input {
                        class: "dx-catalog-search",
                        r#type: "search",
                        placeholder: "Search catalog...",
                        aria_label: "Search component catalog",
                        value: "{search_query}",
                        oninput: move |e| search_query.set(e.value()),
                    }
                }
                if filtered.is_empty() {
                    div { class: "dx-command-empty",
                        "No components match your current filter."
                    }
                } else {
                    div { class: "dx-catalog-grid",
                        for demo in filtered {
                            Link {
                                key: "{demo.name}",
                                to: Route::component(demo.name),
                                class: "dx-catalog-card",
                                CatalogCardThumb { name: demo.name }
                                div { class: "dx-catalog-card-body",
                                    div { class: "dx-catalog-card-top",
                                        h2 { class: "dx-catalog-card-name",
                                            {demo.name.replace('_', " ")}
                                        }
                                        span { class: "dx-catalog-card-cat",
                                            {components::category_of(demo.name).label()}
                                        }
                                    }
                                    p { class: "dx-catalog-card-desc", "{demo.description}" }
                                }
                            }
                        }
                    }
                }
            }
            DocsRightPanel { mode: RightPanelMode::Catalog }
        }
    }
}

#[component]
pub fn DocsRightPanel(mode: RightPanelMode) -> Element {
    let total_count = components::DEMOS.len();
    let featured: &[(&'static str, &'static str)] = &[
        ("chart", "Chart"),
        ("data_grid", "Data Grid"),
        ("date_picker", "Date Picker"),
        ("command", "Command Palette"),
        ("bubble", "AI Bubble"),
    ];

    rsx! {
        aside { class: "dx-right-panel", aria_label: "Page context",
            match mode {
                RightPanelMode::Component {
                    name,
                    has_variants,
                    docs_html,
                } => {
                    let doc_headings = extract_doc_headings(docs_html);
                    rsx! {
                        div { class: "dx-right-block",
                            p { class: "dx-right-heading", "On This Page" }
                            ul { class: "dx-toc-list",
                                li {
                                    a { class: "dx-toc-link", href: "#component-preview", "Preview" }
                                }
                                li {
                                    a { class: "dx-toc-link", href: "#installation", "Installation" }
                                }
                                if doc_headings.is_empty() {
                                    li {
                                        a { class: "dx-toc-link", href: "#usage-notes", "Usage notes" }
                                    }
                                } else {
                                    for (slug , label) in doc_headings {
                                        li { key: "{slug}",
                                            a { class: "dx-toc-link", href: "#{slug}", "{label}" }
                                        }
                                    }
                                }
                                if has_variants {
                                    li {
                                        a { class: "dx-toc-link", href: "#variants", "Variants" }
                                    }
                                }
                            }
                        }
                        div { class: "dx-right-block",
                            p { class: "dx-right-heading", "Quick Install" }
                            ComponentInstallCommand { name }
                        }
                    }
                }
                RightPanelMode::Docs => rsx! {
                    div { class: "dx-right-block",
                        p { class: "dx-right-heading", "On This Page" }
                        ul { class: "dx-toc-list",
                            li {
                                a { class: "dx-toc-link", href: "#hero", "Introduction" }
                            }
                            li {
                                a { class: "dx-toc-link", href: "#how-it-works", "How it works" }
                            }
                            li {
                                a { class: "dx-toc-link", href: "#showcase", "Interactive showcase" }
                            }
                        }
                    }
                    div { class: "dx-right-block",
                        p { class: "dx-right-heading", "Featured Components" }
                        div { class: "dx-featured-links",
                            for (slug, label) in featured.iter().copied() {
                                Link {
                                    key: "{slug}",
                                    to: Route::component(slug),
                                    class: "dx-featured-link",
                                    span { "{label}" }
                                    ArrowRight { size: "13px" }
                                }
                            }
                        }
                    }
                },
                RightPanelMode::Catalog => rsx! {
                    div { class: "dx-right-block",
                        p { class: "dx-right-heading", "Featured Components" }
                        div { class: "dx-featured-links",
                            for (slug, label) in featured.iter().copied() {
                                Link {
                                    key: "{slug}",
                                    to: Route::component(slug),
                                    class: "dx-featured-link",
                                    span { "{label}" }
                                    ArrowRight { size: "13px" }
                                }
                            }
                        }
                    }
                },
            }

            {
                let prefix = router().prefix().unwrap_or_default();
                let llms_url = format!("{prefix}/llms.txt");
                let llms_full_url = format!("{prefix}/llms-full.txt");
                let skill_url = format!("{prefix}/SKILL.md");
                let skill_cmd = "curl -fsSL https://iamahsanmalik.github.io/dioxus-ui/SKILL.md -o SKILL.md".to_string();
                rsx! {
                    div { class: "dx-right-block",
                        p { class: "dx-right-heading", "AI & Skills" }
                        div { class: "dx-featured-links",
                            a {
                                href: "{llms_url}",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                class: "dx-featured-link",
                                span { "llms.txt" }
                                ArrowRight { size: "13px" }
                            }
                            a {
                                href: "{llms_full_url}",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                class: "dx-featured-link",
                                span { "llms-full.txt" }
                                ArrowRight { size: "13px" }
                            }
                            a {
                                href: "{skill_url}",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                class: "dx-featured-link",
                                span { "SKILL.md" }
                                ArrowRight { size: "13px" }
                            }
                        }
                        div { class: "dx-skill-install-box",
                            code { class: "dx-skill-install-code", "Add AI Skill" }
                            CopyCommandButton {
                                command: skill_cmd,
                                label: Some("Copy AI skill install command".to_string()),
                            }
                        }
                    }
                }
            }

            div { class: "dx-right-block",
                p { class: "dx-right-heading", "Library Snapshot" }
                div { class: "dx-snapshot-card",
                    div { class: "dx-snapshot-row",
                        span { class: "dx-snapshot-label", "Components" }
                        span { class: "dx-snapshot-val", "{total_count}" }
                    }
                    div { class: "dx-snapshot-row",
                        span { class: "dx-snapshot-label", "document::eval" }
                        span { class: "dx-snapshot-val", "0" }
                    }
                    div { class: "dx-snapshot-row",
                        span { class: "dx-snapshot-label", "Dioxus" }
                        span { class: "dx-snapshot-val", "0.8" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn ComponentPager(current_name: &'static str) -> Element {
    let idx = components::DEMOS
        .iter()
        .position(|d| d.name == current_name);

    let prev = idx
        .and_then(|i| i.checked_sub(1))
        .map(|i| &components::DEMOS[i]);
    let next = idx.and_then(|i| components::DEMOS.get(i + 1));

    rsx! {
        nav { class: "dx-component-pager", aria_label: "Adjacent components",
            if let Some(p) = prev {
                Link { to: Route::component(p.name), class: "dx-pager-card",
                    span { class: "dx-pager-dir", "Previous" }
                    span { class: "dx-pager-name", {p.name.replace('_', " ")} }
                }
            } else {
                div {}
            }
            if let Some(n) = next {
                Link { to: Route::component(n.name), class: "dx-pager-card dx-pager-next",
                    span { class: "dx-pager-dir", "Next" }
                    span { class: "dx-pager-name", {n.name.replace('_', " ")} }
                }
            }
        }
    }
}

/// Stable single-root overlay container so conditional modals/sheets never shift
/// hydrated DOM sibling indices beside `Outlet::<Route>`.
#[component]
pub fn ShellOverlays(in_iframe: bool) -> Element {
    let shell = use_shell_state();
    let mut mounted = use_signal(|| false);
    use_effect(move || {
        mounted.set(true);
    });

    if in_iframe || !mounted() {
        return rsx! {
            div { class: "dx-shell-overlays" }
        };
    }

    rsx! {
        div { class: "dx-shell-overlays",
            MobileBottomNav {}
            div { class: "dx-overlay-slot",
                if (shell.search_open)() {
                    QuickSearchModal {}
                }
            }
            div { class: "dx-overlay-slot",
                if (shell.browse_sheet_open)() {
                    MobileBrowseSheet {}
                }
            }
            div { class: "dx-overlay-slot",
                if (shell.theme_sheet_open)() {
                    MobileThemeSheet {}
                }
            }
        }
    }
}

#[component]
fn QuickSearchModal() -> Element {
    let mut shell = use_shell_state();
    let mut query = use_signal(String::new);

    let q = query().trim().to_lowercase();
    let matches: Vec<&crate::ComponentDemoData> = components::DEMOS
        .iter()
        .filter(|demo| {
            if q.is_empty() {
                return true;
            }
            demo.name.replace('_', " ").to_lowercase().contains(&q)
                || demo.description.to_lowercase().contains(&q)
        })
        .take(20)
        .collect();

    rsx! {
        div {
            class: "dx-modal-backdrop",
            tabindex: "-1",
            onkeydown: move |e: KeyboardEvent| {
                if e.key() == Key::Named(NamedKey::Escape) {
                    shell.search_open.set(false);
                }
            },
            onclick: move |_| shell.search_open.set(false),
            div {
                class: "dx-command-modal",
                role: "dialog",
                aria_modal: "true",
                aria_label: "Search components",
                onclick: move |e| e.stop_propagation(),
                div { class: "dx-command-head",
                    Search { size: "15px" }
                    input {
                        class: "dx-command-input",
                        r#type: "search",
                        placeholder: "Search components by name or description...",
                        autofocus: true,
                        value: "{query}",
                        oninput: move |e| query.set(e.value()),
                    }
                    button {
                        class: "dx-icon-btn",
                        r#type: "button",
                        aria_label: "Close search",
                        onclick: move |_| shell.search_open.set(false),
                        X { size: "15px" }
                    }
                }
                div { class: "dx-command-list",
                    if matches.is_empty() {
                        div { class: "dx-command-empty", "No matching components found." }
                    } else {
                        for demo in matches {
                            Link {
                                key: "{demo.name}",
                                to: Route::component(demo.name),
                                class: "dx-command-item",
                                onclick: move |_| {
                                    query.set(String::new());
                                    shell.search_open.set(false);
                                },
                                span { class: "dx-sidebar-link-main",
                                    ComponentIcon { name: demo.name }
                                    span { {demo.name.replace('_', " ")} }
                                }
                                span { class: "dx-catalog-card-cat",
                                    {components::category_of(demo.name).label()}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn MobileBottomNav() -> Element {
    let mut shell = use_shell_state();
    let route = router().current::<Route>();
    let on_catalog = matches!(route, Route::Catalog { .. });

    rsx! {
        nav { class: "dx-mobile-bottom-nav", aria_label: "Mobile navigation",
            Link {
                to: Route::catalog(),
                class: if on_catalog { "dx-mobile-nav-item dx-mobile-nav-item-active" } else { "dx-mobile-nav-item" },
                onclick: move |_| {
                    shell.browse_sheet_open.set(false);
                    shell.theme_sheet_open.set(false);
                    shell.search_open.set(false);
                },
                LayoutGrid { size: "16px" }
                span { "Catalog" }
            }
            button {
                class: if (shell.browse_sheet_open)() { "dx-mobile-nav-item dx-mobile-nav-item-active" } else { "dx-mobile-nav-item" },
                r#type: "button",
                aria_expanded: (shell.browse_sheet_open)(),
                onclick: move |_| {
                    shell.search_open.set(false);
                    shell.theme_sheet_open.set(false);
                    shell.browse_sheet_open.toggle();
                },
                Menu { size: "16px" }
                span { "Browse" }
            }
            button {
                class: if (shell.search_open)() { "dx-mobile-nav-item dx-mobile-nav-item-active" } else { "dx-mobile-nav-item" },
                r#type: "button",
                aria_expanded: (shell.search_open)(),
                onclick: move |_| {
                    shell.browse_sheet_open.set(false);
                    shell.theme_sheet_open.set(false);
                    shell.search_open.toggle();
                },
                Search { size: "16px" }
                span { "Search" }
            }
            button {
                class: if (shell.theme_sheet_open)() { "dx-mobile-nav-item dx-mobile-nav-item-active" } else { "dx-mobile-nav-item" },
                r#type: "button",
                aria_expanded: (shell.theme_sheet_open)(),
                onclick: move |_| {
                    shell.search_open.set(false);
                    shell.browse_sheet_open.set(false);
                    shell.theme_sheet_open.toggle();
                },
                SlidersHorizontal { size: "16px" }
                span { "Theme" }
            }
        }
    }
}

#[component]
fn MobileBrowseSheet() -> Element {
    let mut shell = use_shell_state();
    let mut filter = use_signal(String::new);

    let q = filter().trim().to_lowercase();
    let total = components::DEMOS.len();

    rsx! {
        div {
            class: "dx-sheet-backdrop",
            tabindex: "-1",
            onkeydown: move |e: KeyboardEvent| {
                if e.key() == Key::Named(NamedKey::Escape) {
                    shell.browse_sheet_open.set(false);
                }
            },
            onclick: move |_| shell.browse_sheet_open.set(false),
            div {
                class: "dx-bottom-sheet",
                role: "dialog",
                aria_modal: "true",
                aria_label: "Browse components",
                onclick: move |e| e.stop_propagation(),
                div { class: "dx-sheet-handle" }
                div { class: "dx-sheet-header",
                    h2 { class: "dx-sheet-title", "Browse Components" }
                    button {
                        class: "dx-sheet-done",
                        r#type: "button",
                        onclick: move |_| shell.browse_sheet_open.set(false),
                        "Done"
                    }
                }
                input {
                    class: "dx-sheet-search",
                    r#type: "search",
                    placeholder: "Search components...",
                    aria_label: "Filter components in browse sheet",
                    value: "{filter}",
                    oninput: move |e| filter.set(e.value()),
                }
                div { class: "dx-sheet-body",
                    if q.is_empty() {
                        div { class: "dx-docs-sidebar-section",
                            p { class: "dx-docs-sidebar-heading", "Getting Started" }
                            Link {
                                to: Route::home(),
                                class: "dx-docs-sidebar-link",
                                onclick: move |_| shell.browse_sheet_open.set(false),
                                span { class: "dx-sidebar-link-main",
                                    BookOpen { size: "14px", class: "dx-sidebar-item-icon" }
                                    span { "Introduction" }
                                }
                            }
                            Link {
                                to: Route::catalog(),
                                class: "dx-docs-sidebar-link",
                                onclick: move |_| shell.browse_sheet_open.set(false),
                                span { class: "dx-sidebar-link-main",
                                    LayoutGrid { size: "14px", class: "dx-sidebar-item-icon" }
                                    span { "Component Catalog" }
                                }
                                span { class: "dx-sidebar-count-pill", "{total}" }
                            }
                        }
                    }
                    for cat in components::ComponentCategory::ALL.iter().copied() {
                        {
                            let items: Vec<&crate::ComponentDemoData> = components::DEMOS
                                .iter()
                                .filter(|c| components::category_of(c.name) == cat)
                                .filter(|c| {
                                    q.is_empty()
                                        || c.name.replace('_', " ").to_lowercase().contains(&q)
                                })
                                .collect();
                            if items.is_empty() {
                                rsx! {}
                            } else {
                                rsx! {
                                    div { key: "{cat.label()}", class: "dx-docs-sidebar-section",
                                        p { class: "dx-docs-sidebar-heading", "{cat.label()}" }
                                        for item in items {
                                            Link {
                                                key: "{item.name}",
                                                to: Route::component(item.name),
                                                class: "dx-docs-sidebar-link",
                                                onclick: move |_| shell.browse_sheet_open.set(false),
                                                span { class: "dx-sidebar-link-main",
                                                    ComponentIcon { name: item.name }
                                                    span { {item.name.replace('_', " ")} }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn MobileThemeSheet() -> Element {
    let mut shell = use_shell_state();
    let mut is_dark = use_signal(|| Route::in_dark_mode().unwrap_or(true));
    use_effect(move || {
        spawn(async move {
            let dark = theme::current_theme_is_dark().await;
            is_dark.set(dark);
            let persisted = theme::current_accent().await;
            if (shell.accent)() != persisted {
                shell.accent.set(persisted);
            }
        });
    });

    let current_accent = (shell.accent)();
    let current_version = (shell.version)();

    let accents: &[(&'static str, &'static str)] = &[
        ("neutral", "Neutral"),
        ("ocean", "Ocean"),
        ("emerald", "Emerald"),
        ("rose", "Rose"),
    ];
    let versions: &[&'static str] = &["v0.8", "v0.9", "v0.7"];

    rsx! {
        div {
            class: "dx-sheet-backdrop",
            tabindex: "-1",
            onkeydown: move |e: KeyboardEvent| {
                if e.key() == Key::Named(NamedKey::Escape) {
                    shell.theme_sheet_open.set(false);
                }
            },
            onclick: move |_| shell.theme_sheet_open.set(false),
            div {
                class: "dx-bottom-sheet",
                role: "dialog",
                aria_modal: "true",
                aria_label: "Appearance settings",
                onclick: move |e| e.stop_propagation(),
                div { class: "dx-sheet-handle" }
                div { class: "dx-sheet-header",
                    h2 { class: "dx-sheet-title", "Appearance" }
                    button {
                        class: "dx-sheet-done",
                        r#type: "button",
                        onclick: move |_| shell.theme_sheet_open.set(false),
                        "Done"
                    }
                }
                div { class: "dx-right-block",
                    p { class: "dx-right-heading", "Color Mode" }
                    div { class: "dx-sheet-option-grid",
                        button {
                            class: if !is_dark() { "dx-sheet-option-btn dx-sheet-option-btn-active" } else { "dx-sheet-option-btn" },
                            r#type: "button",
                            onclick: move |_| {
                                is_dark.set(false);
                                theme::set_theme(false);
                            },
                            Sun { size: "15px" }
                            span { "Light" }
                        }
                        button {
                            class: if is_dark() { "dx-sheet-option-btn dx-sheet-option-btn-active" } else { "dx-sheet-option-btn" },
                            r#type: "button",
                            onclick: move |_| {
                                is_dark.set(true);
                                theme::set_theme(true);
                            },
                            Moon { size: "15px" }
                            span { "Dark" }
                        }
                    }
                }
                div { class: "dx-right-block",
                    p { class: "dx-right-heading", "Accent Preset" }
                    div { class: "dx-sheet-option-grid",
                        for (key, label) in accents.iter().copied() {
                            button {
                                key: "{key}",
                                class: if current_accent == key { "dx-sheet-option-btn dx-sheet-option-btn-active" } else { "dx-sheet-option-btn" },
                                r#type: "button",
                                onclick: move |_| {
                                    shell.accent.set(key);
                                    theme::set_accent(key);
                                },
                                span { "{label}" }
                            }
                        }
                    }
                }
                div { class: "dx-right-block",
                    p { class: "dx-right-heading", "Docs Version" }
                    div { class: "dx-sheet-option-grid",
                        for ver in versions.iter().copied() {
                            button {
                                key: "{ver}",
                                class: if current_version == ver { "dx-sheet-option-btn dx-sheet-option-btn-active" } else { "dx-sheet-option-btn" },
                                r#type: "button",
                                onclick: move |_| shell.version.set(ver),
                                span { "{ver}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn extract_doc_headings(html: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find("<h2 id=\"") {
        let after_attr = &rest[start + 8..];
        let Some(id_end) = after_attr.find('"') else {
            break;
        };
        let slug = after_attr[..id_end].to_string();
        let after_id = &after_attr[id_end + 1..];
        let Some(tag_close) = after_id.find('>') else {
            break;
        };
        let body = &after_id[tag_close + 1..];
        let Some(end) = body.find("</h2>") else {
            break;
        };
        let raw_label = &body[..end];
        let mut label = String::new();
        let mut in_tag = false;
        for ch in raw_label.chars() {
            match ch {
                '<' => in_tag = true,
                '>' => in_tag = false,
                _ if !in_tag => label.push(ch),
                _ => {}
            }
        }
        let label = label.replace("&amp;", "&").trim().to_string();
        if !slug.is_empty() && !label.is_empty() {
            out.push((slug, label));
        }
        rest = &body[end + 5..];
    }
    out
}
