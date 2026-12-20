use crate::components;
use crate::icons::ComponentIcon;
use crate::shell;
use crate::theme;
use crate::Route;
use dioxus::prelude::*;
use dioxus_icons::lucide::{
    BookOpen, Check, ChevronDown, ChevronLeft, ChevronRight, Copy, LayoutGrid, Menu, PanelLeft,
    Search, X,
};
use strum::{Display, EnumIter, EnumString, IntoEnumIterator};
use unic_langid::{langid, LanguageIdentifier};

#[component]
pub(crate) fn AppLayout() -> Element {
    use_effect(move || {
        theme::theme_seed();
        if let Some(dark_mode) = Route::in_dark_mode() {
            theme::set_theme(dark_mode);
        }
    });

    rsx! {
        Outlet::<Route> {}
    }
}

#[component]
pub(crate) fn NavigationLayout() -> Element {
    let mut initial_route = use_hook(|| CopyValue::new(true));
    use_effect(move || {
        let route: Route = router().current();
        if initial_route() || !Route::in_iframe().unwrap_or_default() {
            initial_route.set(false);
            return;
        }
        let eval = document::eval(
            "let route = await dioxus.recv();
            window.top.postMessage({ 'route': route }, '*');",
        );
        let _ = eval.send(route.to_string());
    });

    use_context_provider(shell::ShellState::new);
    let in_iframe = Route::in_iframe().unwrap_or_default();

    rsx! {
        div { class: "dx-app-shell",
            Navbar {}
            shell::ShellOverlays { in_iframe }
            div { class: "dx-route-outlet",
                Outlet::<Route> {}
            }
        }
    }
}

#[component]
pub(crate) fn Navbar() -> Element {
    let in_iframe = Route::in_iframe().unwrap_or_default();
    let in_component = matches!(router().current(), Route::ComponentDemo { .. });
    if in_iframe {
        return rsx! {
            nav {
                class: "dx-preview-navbar",
                aria_label: "Primary",
                border: "none",
                padding: "1rem",
                justify_content: "flex-start",
                if in_component {
                    Link {
                        to: Route::home(),
                        class: "dx-navbar-brand",
                        aria_label: "Back",
                        ChevronLeft {
                            size: "2rem",
                            stroke: "var(--secondary-color-4)",
                        }
                    }
                }
            }
        };
    }

    let mut shell = shell::use_shell_state();
    let route = router().current::<Route>();
    let on_docs = matches!(
        route,
        Route::Home { .. } | Route::Docs { .. } | Route::Skill { .. } | Route::ComponentDemo { .. }
    );
    let on_catalog = matches!(route, Route::Catalog { .. });
    let on_demos = matches!(route, Route::Demos { .. });
    let total_components = components::DEMOS.len();

    rsx! {
        nav { class: "dx-preview-navbar", aria_label: "Primary",
            div { class: "dx-navbar-inner",
                div { class: "dx-navbar-primary",
                    Link { to: Route::home(), class: "dx-navbar-brand",
                        img {
                            src: asset!("/assets/dioxus_color.svg"),
                            alt: "Dioxus Logo",
                            width: "18",
                            height: "18",
                        }
                        span { "Dioxus Ui" }
                    }
                    shell::VersionDropdown {}
                    div { class: "dx-navbar-nav",
                        Link {
                            to: Route::docs(),
                            class: if on_docs { "dx-navbar-link dx-navbar-link-active" } else { "dx-navbar-link" },
                            "Docs"
                        }
                        Link {
                            to: Route::catalog(),
                            class: if on_catalog { "dx-navbar-link dx-navbar-link-active" } else { "dx-navbar-link" },
                            "Catalog"
                        }
                        Link {
                            to: Route::demos(),
                            class: if on_demos { "dx-navbar-link dx-navbar-link-active" } else { "dx-navbar-link" },
                            "Demos"
                        }
                        {
                            let prefix = router().prefix().unwrap_or_default();
                            let llms_href = format!("{prefix}/llms.txt");
                            rsx! {
                                a {
                                    href: "{llms_href}",
                                    target: "_blank",
                                    rel: "noopener noreferrer",
                                    class: "dx-navbar-link",
                                    "llms.txt"
                                }
                            }
                        }
                    }
                }
                div { class: "dx-navbar-utilities",
                    button {
                        class: "dx-search-trigger",
                        r#type: "button",
                        onclick: move |_| {
                            shell.browse_sheet_open.set(false);
                            shell.theme_sheet_open.set(false);
                            shell.search_open.set(true);
                        },
                        span { class: "dx-search-trigger-left",
                            Search { size: "14px" }
                            span { "Search {total_components} components..." }
                        }
                        span { class: "dx-kbd", "aria-hidden": "true", "⌘K" }
                    }
                    shell::AccentPicker {}
                    Link {
                        to: "https://github.com/iamAhsanMalik/dioxus-ui",
                        class: "dx-icon-btn",
                        aria_label: "GitHub repository",
                        img {
                            class: "dx-light-mode-only",
                            src: asset!("/assets/github-mark/github-mark.svg"),
                            alt: "GitHub",
                            width: "16",
                            height: "16",
                        }
                        img {
                            class: "dx-dark-mode-only",
                            src: asset!("/assets/github-mark/github-mark-white.svg"),
                            alt: "GitHub",
                            width: "16",
                            height: "16",
                        }
                    }
                    theme::DarkModeToggle {}
                    LanguageSelect {}
                }
            }
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Display, EnumIter, EnumString)]
enum Language {
    English,
    French,
    Spanish,
    German,
}

impl Language {
    const fn id(self) -> LanguageIdentifier {
        match self {
            Language::English => langid!("en-US"),
            Language::French => langid!("fr-FR"),
            Language::Spanish => langid!("es-ES"),
            Language::German => langid!("de-DE"),
        }
    }

    const fn code(self) -> &'static str {
        match self {
            Language::English => "EN",
            Language::French => "FR",
            Language::Spanish => "ES",
            Language::German => "DE",
        }
    }

    const fn localize_name(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::French => "Français",
            Language::Spanish => "Español",
            Language::German => "Deutsch",
        }
    }
}

#[component]
fn LanguageSelect() -> Element {
    let mut current_lang = use_signal(|| Language::English);
    let mut open = use_signal(|| false);
    let active = current_lang();

    rsx! {
        div { class: "dx-language-container",
            button {
                class: "dx-language-select-value",
                r#type: "button",
                aria_label: "{active.code()} — Select language",
                aria_haspopup: "menu",
                aria_expanded: open(),
                onclick: move |_| open.toggle(),
                span { "{active.code()}" }
                ChevronDown { size: "13px" }
            }
            if open() {
                div { class: "dx-lang-menu", role: "menu", aria_label: "Languages",
                    for lang in Language::iter() {
                        button {
                            key: "{lang.code()}",
                            class: if active == lang { "dx-version-option dx-version-option-active" } else { "dx-version-option" },
                            r#type: "button",
                            role: "menuitem",
                            onclick: move |_| {
                                current_lang.set(lang);
                                open.set(false);
                                let id = lang.id();
                                tracing::info!("Current lang: {id}");
                            },
                            span { "{lang.localize_name()}" }
                            span { class: "dx-version-badge", "{lang.code()}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub(crate) fn DocsSidebar(
    active_component: Option<&'static str>,
    #[props(default = false)] catalog_active: bool,
) -> Element {
    let mut shell = shell::use_shell_state();
    let mut open = use_signal(|| false);
    let mut filter = use_signal(String::new);
    let mut expanded = use_signal(move || {
        active_component
            .map(|name| vec![components::category_of(name).label()])
            .unwrap_or_default()
    });
    use_effect(move || {
        if let Some(name) = active_component {
            let cat = components::category_of(name).label();
            if !expanded.peek().contains(&cat) {
                expanded.with_mut(|list| list.push(cat));
            }
        }
    });
    let close = move |_| open.set(false);
    let compact = (shell.compact_sidebar)();
    let q = filter().trim().to_lowercase();
    let total_count = components::DEMOS.len();
    let any_matches = q.is_empty()
        || components::DEMOS
            .iter()
            .any(|c| c.name.replace('_', " ").to_lowercase().contains(&q));

    rsx! {
        aside {
            id: "dx-docs-sidebar-nav",
            aria_label: "Component navigation",
            class: if open() { "dx-docs-sidebar dx-docs-sidebar-open" } else { "dx-docs-sidebar" },
            div { class: "dx-sidebar-toolbar",
                input {
                    class: "dx-sidebar-filter",
                    r#type: "search",
                    placeholder: "Filter...",
                    aria_label: "Filter sidebar components",
                    value: "{filter}",
                    oninput: move |e| filter.set(e.value()),
                }
                button {
                    class: "dx-sidebar-compact-btn",
                    r#type: "button",
                    aria_label: if compact { "Expand sidebar" } else { "Collapse sidebar to icons" },
                    title: if compact { "Expand sidebar" } else { "Compact icon rail" },
                    onclick: move |_| shell.compact_sidebar.toggle(),
                    PanelLeft { size: "15px" }
                }
                if open() {
                    button {
                        class: "dx-docs-sidebar-close",
                        r#type: "button",
                        aria_label: "Close navigation",
                        onclick: close,
                        X { size: "16" }
                    }
                }
            }
            div { class: "dx-docs-sidebar-scroll",
                if q.is_empty() {
                    div { class: "dx-docs-sidebar-section dx-docs-sidebar-getting-started",
                        p { class: "dx-docs-sidebar-heading", "Getting Started" }
                        Link {
                            to: Route::home(),
                            class: if active_component.is_none() && !catalog_active {
                                "dx-docs-sidebar-link dx-docs-sidebar-link-active"
                            } else {
                                "dx-docs-sidebar-link"
                            },
                            onclick: close,
                            span { class: "dx-sidebar-link-main",
                                BookOpen { size: "14px", class: "dx-sidebar-item-icon" }
                                span { class: "dx-sidebar-link-label", "Introduction" }
                            }
                        }
                        Link {
                            to: Route::catalog(),
                            class: if catalog_active {
                                "dx-docs-sidebar-link dx-docs-sidebar-link-active"
                            } else {
                                "dx-docs-sidebar-link"
                            },
                            onclick: close,
                            span { class: "dx-sidebar-link-main",
                                LayoutGrid { size: "14px", class: "dx-sidebar-item-icon" }
                                span { class: "dx-sidebar-link-label", "Component Catalog" }
                            }
                            span { class: "dx-sidebar-count-pill", "{total_count}" }
                        }
                    }
                }
                if !any_matches {
                    div { class: "dx-docs-sidebar-section",
                        p { class: "dx-docs-sidebar-heading", "No components found" }
                    }
                }
                for category in components::ComponentCategory::ALL {
                    {
                        let cat_label = category.label();
                        let is_expanded =
                            compact || !q.is_empty() || expanded().contains(&cat_label);
                        let items: Vec<_> = components::DEMOS
                            .iter()
                            .filter(|c| components::category_of(c.name) == *category)
                            .filter(|c| {
                                q.is_empty()
                                    || c.name.replace('_', " ").to_lowercase().contains(&q)
                            })
                            .collect();
                        let item_count = items.len();
                        if items.is_empty() {
                            rsx! {}
                        } else {
                            rsx! {
                                div { key: "{cat_label}", class: "dx-docs-sidebar-section",
                                    button {
                                        class: "dx-sidebar-cat-btn",
                                        r#type: "button",
                                        aria_expanded: is_expanded,
                                        onclick: move |_| {
                                            expanded.with_mut(|list| {
                                                if let Some(pos) = list.iter().position(|c| *c == cat_label) {
                                                    list.remove(pos);
                                                } else {
                                                    list.push(cat_label);
                                                }
                                            });
                                        },
                                        span { "{cat_label}" }
                                        span { class: "dx-sidebar-cat-meta",
                                            span { class: "dx-sidebar-cat-count", "{item_count}" }
                                            span { class: "dx-sidebar-cat-toggle",
                                                if is_expanded {
                                                    ChevronDown { size: "13px" }
                                                } else {
                                                    ChevronRight { size: "13px" }
                                                }
                                            }
                                        }
                                    }
                                    if is_expanded {
                                        div { class: "dx-sidebar-cat-items",
                                            for item in items {
                                                Link {
                                                    key: "{item.name}",
                                                    to: Route::component(item.name),
                                                    class: if active_component == Some(item.name) {
                                                        "dx-docs-sidebar-link dx-docs-sidebar-link-active"
                                                    } else {
                                                        "dx-docs-sidebar-link"
                                                    },
                                                    title: item.name.replace('_', " "),
                                                    onclick: close,
                                                    span { class: "dx-sidebar-link-main",
                                                        ComponentIcon { name: item.name }
                                                        span { class: "dx-sidebar-link-label",
                                                            {item.name.replace('_', " ")}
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
        button {
            class: "dx-docs-sidebar-toggle",
            r#type: "button",
            aria_label: "Open navigation",
            aria_expanded: open(),
            aria_controls: "dx-docs-sidebar-nav",
            onclick: move |_| open.set(true),
            Menu { size: "18" }
            span { "Menu" }
        }
    }
}

#[component]
pub(crate) fn CopyButton(#[props(extends=GlobalAttributes)] attributes: Vec<Attribute>) -> Element {
    let mut copied = use_signal(|| false);

    rsx! {
        button {
            class: "dx-copy-button",
            r#type: "button",
            aria_label: "Copy code",
            "data-copied": copied,
            "onclick": "const visiblePre = Array.from(this.parentNode.querySelectorAll('pre')).find((pre) => pre.offsetParent !== null); navigator.clipboard.writeText(visiblePre ? visiblePre.innerText : Array.from(this.parentNode.childNodes).filter((node) => node !== this).map((node) => node.textContent).join('').trim());",
            onclick: move |_| copied.set(true),
            ..attributes,
            if copied() {
                Check { width: "16px", height: "16px" }
            } else {
                Copy { width: "16px", height: "16px" }
            }
        }
    }
}

#[component]
pub(crate) fn CopyCommandButton(
    command: String,
    #[props(default)] label: Option<String>,
) -> Element {
    let mut copied = use_signal(|| false);
    let aria_label = label.unwrap_or_else(|| format!("Copy command {command}"));

    rsx! {
        button {
            class: "dx-copy-button dx-component-card-copy",
            r#type: "button",
            aria_label: "{aria_label}",
            "data-copied": copied,
            "data-copy-text": "{command}",
            "onclick": "navigator.clipboard.writeText(this.dataset.copyText);",
            onclick: move |_| copied.set(true),
            if copied() {
                Check { width: "14px", height: "14px" }
            } else {
                Copy { width: "14px", height: "14px" }
            }
        }
    }
}
