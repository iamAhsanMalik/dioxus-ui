use crate::components;
use crate::shell;
use crate::theme;
use crate::Route;
use dioxus::prelude::*;
use dioxus_i18n::prelude::i18n;
use dioxus_icons::lucide::{Check, ChevronLeft, Copy};
use dx_docs_kit::browser;
use dx_docs_kit::prelude::*;
use unic_langid::langid;

const LOCALES: &[LocaleOption] = &[
    LocaleOption {
        code: "en",
        label: "EN",
        native_label: "English",
        rtl: false,
    },
    LocaleOption {
        code: "fr",
        label: "FR",
        native_label: "Français",
        rtl: false,
    },
    LocaleOption {
        code: "es",
        label: "ES",
        native_label: "Español",
        rtl: false,
    },
    LocaleOption {
        code: "de",
        label: "DE",
        native_label: "Deutsch",
        rtl: false,
    },
];

const ANNOUNCEMENT: Announcement = Announcement {
    badge: Some("Dioxus 0.8"),
    text: "89 styled compound components & 78 headless WAI-ARIA primitives — zero document::eval, Blitz-ready.",
    link_label: Some("Browse Catalog →"),
    href: None,
    page_id: Some("catalog"),
};

const RAIL_PROMO: RailPromo = RailPromo {
    eyebrow: "ADOREKA ECOSYSTEM",
    title: "Built with dx-docs-kit",
    description: "Zero-eval Dioxus 0.8 docs & landing shell paired with adoreka-charts.",
    cta_label: "Explore docs-kit →",
    href: "https://iamahsanmalik.github.io/docs-kit/",
};

const FOOTER_COLUMNS: &[FooterColumn] = &[
    FooterColumn {
        title: "Documentation",
        links: &[
            FooterLink {
                label: "Introduction",
                href: None,
                page_id: Some("docs"),
            },
            FooterLink {
                label: "Component Catalog",
                href: None,
                page_id: Some("catalog"),
            },
            FooterLink {
                label: "Demo Apps",
                href: None,
                page_id: Some("demos"),
            },
            FooterLink {
                label: "SKILL.md",
                href: None,
                page_id: Some("skill"),
            },
        ],
    },
    FooterColumn {
        title: "AI & LLM",
        links: &[
            FooterLink {
                label: "llms.txt ↗",
                href: Some("https://iamahsanmalik.github.io/dioxus-ui/llms.txt"),
                page_id: None,
            },
            FooterLink {
                label: "llms-full.txt ↗",
                href: Some("https://iamahsanmalik.github.io/dioxus-ui/llms-full.txt"),
                page_id: None,
            },
            FooterLink {
                label: "AI Skill (SKILL.md) ↗",
                href: Some("https://iamahsanmalik.github.io/dioxus-ui/SKILL.md"),
                page_id: None,
            },
        ],
    },
    FooterColumn {
        title: "Ecosystem",
        links: &[
            FooterLink {
                label: "GitHub Repository ↗",
                href: Some("https://github.com/iamAhsanMalik/dioxus-ui"),
                page_id: None,
            },
            FooterLink {
                label: "adoreka-charts ↗",
                href: Some("https://iamahsanmalik.github.io/adoreka-charts/"),
                page_id: None,
            },
            FooterLink {
                label: "dx-docs-kit ↗",
                href: Some("https://iamahsanmalik.github.io/docs-kit/"),
                page_id: None,
            },
        ],
    },
];

const HOME_TOC: &[TocEntry] = &[
    TocEntry {
        id: "hero",
        label: "Introduction",
    },
    TocEntry {
        id: "how-it-works",
        label: "Highlights",
    },
    TocEntry {
        id: "showcase",
        label: "Interactive showcase",
    },
    TocEntry {
        id: "quickstart",
        label: "Quickstart",
    },
];

const DOCS_TOC: &[TocEntry] = &[
    TocEntry {
        id: "how-it-works",
        label: "How it works",
    },
    TocEntry {
        id: "add-a-component",
        label: "Add a component",
    },
    TocEntry {
        id: "theming",
        label: "Theming & Accents",
    },
    TocEntry {
        id: "architecture",
        label: "Architecture & Blitz",
    },
    TocEntry {
        id: "accessibility",
        label: "Accessibility & ARIA",
    },
    TocEntry {
        id: "recommended-workflow",
        label: "Recommended workflow",
    },
];

const AI_SKILL_CMD: &str =
    "curl -fsSL https://iamahsanmalik.github.io/dioxus-ui/SKILL.md -o SKILL.md";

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
    let mut active_locale = use_signal(|| "en");

    use_effect(move || {
        let route: Route = router().current();
        if initial_route() || !Route::in_iframe().unwrap_or_default() {
            initial_route.set(false);
            return;
        }
        post_iframe_route(&route.to_string());
    });

    let in_iframe = Route::in_iframe().unwrap_or_default();
    if in_iframe {
        return rsx! {
            div { class: "dx-app-shell",
                Navbar {}
                div { class: "dx-route-outlet",
                    Outlet::<Route> {}
                }
            }
        };
    }

    let route = router().current::<Route>();
    let nav = navigator();

    let (layout_mode, active_id, page_title, toc_items, quick_install) = match &route {
        Route::Home { .. } => (
            ShellMode::Landing,
            "home",
            "Dioxus Ui — Accessible Dioxus 0.8 Component Library",
            HOME_TOC,
            "dx components list",
        ),
        Route::Docs { .. } => (
            ShellMode::Docs,
            "docs",
            "Docs — Dioxus Ui",
            DOCS_TOC,
            "dx components list",
        ),
        Route::Catalog { .. } => (
            ShellMode::Docs,
            "catalog",
            "Component Catalog — Dioxus Ui",
            &[][..],
            "dx components list",
        ),
        Route::Demos { .. } => (
            ShellMode::Docs,
            "demos",
            "Demo Apps — Dioxus Ui",
            &[][..],
            "dx components list",
        ),
        Route::Skill { .. } => (
            ShellMode::Docs,
            "skill",
            "SKILL.md — Dioxus Ui",
            &[][..],
            "dx components list",
        ),
        Route::ComponentDemo { name, .. } => {
            let static_name = components::DEMOS
                .iter()
                .find(|d| d.name == name)
                .map(|d| d.name)
                .unwrap_or("docs");
            (
                ShellMode::Docs,
                static_name,
                shell::component_page_title(static_name),
                shell::component_toc(static_name),
                shell::component_install_cmd(static_name),
            )
        }
        _ => (
            ShellMode::Docs,
            "docs",
            "Dioxus Ui",
            DOCS_TOC,
            "dx components list",
        ),
    };

    let navigate_to = move |id: &'static str| {
        let target = match id {
            "home" => Route::home(),
            "docs" => Route::docs(),
            "catalog" => Route::catalog(),
            "demos" => Route::demos(),
            "skill" => Route::Skill {
                dark_mode: Route::in_dark_mode(),
            },
            slug => Route::component(slug),
        };
        let _ = nav.push(target);
    };

    let cur_loc = *active_locale.read();
    let footer = Some(rsx! {
        DocsFooter {
            brand_name: "Dioxus Ui",
            tagline: "Accessible, zero-eval compound UI primitives and styled components for Dioxus 0.8.",
            columns: FOOTER_COLUMNS,
            copyright: "MIT OR Apache-2.0 · Built with dx-docs-kit",
            logo: Some(rsx! {
                img {
                    src: asset!("/assets/dioxus_color.svg"),
                    alt: "Dioxus Logo",
                    width: "18",
                    height: "18",
                }
            }),
            on_select: navigate_to,
        }
    });

    rsx! {
        DocsShell {
            brand_name: "Dioxus Ui",
            version: "v0.8",
            layout_mode,
            page_title: Some(page_title),
            meta_description: Some("89 accessible, zero-eval, compound UI components and 78 headless primitives for Dioxus 0.8."),
            logo: Some(rsx! {
                img {
                    src: asset!("/assets/dioxus_color.svg"),
                    alt: "Dioxus Logo",
                    width: "18",
                    height: "18",
                }
            }),
            top_nav: shell::top_nav(),
            announcement: Some(ANNOUNCEMENT),
            locales: LOCALES,
            active_locale: Some(cur_loc),
            on_locale_change: move |code: &'static str| {
                active_locale.set(code);
                let lang = match code {
                    "fr" => langid!("fr-FR"),
                    "es" => langid!("es-ES"),
                    "de" => langid!("de-DE"),
                    _ => langid!("en-US"),
                };
                i18n().set_language(lang);
            },
            github_url: "https://github.com/iamAhsanMalik/dioxus-ui",
            quick_install,
            ai_skill_cmd: Some(AI_SKILL_CMD),
            llms_txt_url: Some("https://iamahsanmalik.github.io/dioxus-ui/llms.txt"),
            rail_promo: Some(RAIL_PROMO),
            nav_groups: shell::nav_groups(),
            nav_items: shell::nav_items(),
            nav_icons: shell::nav_icons(),
            nav_group_icons: shell::nav_group_icons(),
            active_id,
            on_select: navigate_to,
            toc_items,
            snapshot_stats: shell::snapshot_stats(),
            footer,
            div { class: "dx-route-outlet",
                Outlet::<Route> {}
            }
        }
    }
}

/// Minimal navbar used only by embedded iframe routes and the standalone Email Client demo.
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
                    Link { to: Route::demos(), class: "dx-navbar-link", "← Back to Demos" }
                }
                div { class: "dx-navbar-utilities",
                    theme::DarkModeToggle {}
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn post_iframe_route(route: &str) {
    if let Some(win) = web_sys::window() {
        if let Ok(Some(top)) = win.top() {
            let payload = wasm_bindgen::JsValue::from_str(&format!(
                r#"{{"route":"{}"}}"#,
                route.replace('\"', "\\\"")
            ));
            let _ = top.post_message(&payload, "*");
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn post_iframe_route(_route: &str) {}

#[cfg(target_arch = "wasm32")]
fn copy_parent_code_block() {
    use wasm_bindgen::JsCast;
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let Some(active) = doc.active_element() else {
        return;
    };
    let Some(parent) = active.parent_element() else {
        return;
    };
    if let Ok(Some(pre)) = parent.query_selector("pre") {
        if let Ok(el) = pre.dyn_into::<web_sys::HtmlElement>() {
            let text = el.inner_text();
            if !text.is_empty() {
                browser::copy_text(&text);
                return;
            }
        }
    }
    if let Some(text) = parent.text_content() {
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            browser::copy_text(trimmed);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn copy_parent_code_block() {}

#[component]
pub(crate) fn CopyButton(#[props(extends=GlobalAttributes)] attributes: Vec<Attribute>) -> Element {
    let mut copied = use_signal(|| false);

    rsx! {
        button {
            class: "dx-copy-button",
            r#type: "button",
            aria_label: "Copy code",
            "data-copied": copied,
            onclick: move |_| {
                copy_parent_code_block();
                copied.set(true);
            },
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
    let cmd_for_click = command.clone();

    rsx! {
        button {
            class: "dx-copy-button dx-component-card-copy",
            r#type: "button",
            aria_label: "{aria_label}",
            "data-copied": copied,
            "data-copy-text": "{command}",
            onclick: move |_| {
                browser::copy_text(&cmd_for_click);
                copied.set(true);
            },
            if copied() {
                Check { width: "14px", height: "14px" }
            } else {
                Copy { width: "14px", height: "14px" }
            }
        }
    }
}
