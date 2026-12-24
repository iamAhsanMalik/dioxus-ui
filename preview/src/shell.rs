use std::collections::HashMap;
use std::sync::OnceLock;

use crate::components;
use dioxus::prelude::*;
use dx_docs_kit::prelude::{NavEntry, NavIcon, SnapshotStat, TocEntry, TopNavItem};

/// Semantic icons for every sidebar group header.
pub fn nav_group_icons() -> &'static [(&'static str, NavIcon)] {
    &[
        ("Getting Started", NavIcon::Terminal),
        ("Forms", NavIcon::ClipboardList),
        ("Navigation", NavIcon::Compass),
        ("Overlays", NavIcon::Window),
        ("Feedback", NavIcon::Bell),
        ("Disclosure", NavIcon::SquareStack),
        ("Data display", NavIcon::Table),
    ]
}

/// Explicit per-entry icons for all 93 sidebar & `⌘K` items (zero generic 4-square fallbacks).
pub fn nav_icons() -> &'static [(&'static str, NavIcon)] {
    &[
        // Getting Started
        ("home", NavIcon::Home),
        ("docs", NavIcon::FileText),
        ("catalog", NavIcon::Grid),
        ("demos", NavIcon::Layout),
        ("skill", NavIcon::Sparkles),
        // Forms
        ("button", NavIcon::MousePointerClick),
        ("calendar", NavIcon::Calendar),
        ("checkbox", NavIcon::CheckSquare),
        ("color_picker", NavIcon::Pipette),
        ("combobox", NavIcon::Search),
        ("date_picker", NavIcon::Calendar),
        ("field", NavIcon::Type),
        ("fieldset", NavIcon::ClipboardList),
        ("form", NavIcon::ClipboardList),
        ("input", NavIcon::Type),
        ("label", NavIcon::Tag),
        ("number_field", NavIcon::Hash),
        ("otp_input", NavIcon::KeyRound),
        ("questionnaire", NavIcon::ClipboardList),
        ("radio_group", NavIcon::CircleDot),
        ("rating", NavIcon::Star),
        ("search_field", NavIcon::Search),
        ("select", NavIcon::ChevronDown),
        ("slider", NavIcon::Sliders),
        ("switch", NavIcon::ToggleLeft),
        ("textarea", NavIcon::FileText),
        ("time_field", NavIcon::Clock),
        ("toggle", NavIcon::ToggleLeft),
        ("toggle_group", NavIcon::Sliders),
        // Navigation
        ("breadcrumb", NavIcon::MoreHorizontal),
        ("command", NavIcon::Search),
        ("dropdown_menu", NavIcon::ChevronDown),
        ("menubar", NavIcon::Menu),
        ("navbar", NavIcon::Menu),
        ("pagination", NavIcon::MoreHorizontal),
        ("sidebar", NavIcon::PanelLeft),
        ("stepper", NavIcon::GitBranch),
        ("tabs", NavIcon::SquareStack),
        ("toolbar", NavIcon::Wrench),
        // Overlays
        ("alert_dialog", NavIcon::AlertTriangle),
        ("context_menu", NavIcon::Menu),
        ("dialog", NavIcon::Window),
        ("drawer", NavIcon::PanelRight),
        ("hover_card", NavIcon::Info),
        ("popover", NavIcon::MessageSquare),
        ("sheet", NavIcon::PanelRight),
        ("tooltip", NavIcon::Info),
        // Feedback
        ("alert", NavIcon::Bell),
        ("meter", NavIcon::Gauge),
        ("progress", NavIcon::Gauge),
        ("skeleton", NavIcon::Loader),
        ("spinner", NavIcon::Loader),
        ("toast", NavIcon::Bell),
        // Disclosure
        ("accordion", NavIcon::SquareStack),
        ("collapsible", NavIcon::ChevronDown),
        ("tree_view", NavIcon::FolderTree),
        // Data display & workspace
        ("aspect_ratio", NavIcon::Maximize),
        ("attachment", NavIcon::Upload),
        ("audio_player", NavIcon::Volume2),
        ("avatar", NavIcon::User),
        ("badge", NavIcon::Tag),
        ("bubble", NavIcon::Bot),
        ("card", NavIcon::Window),
        ("carousel", NavIcon::Image),
        ("chart", NavIcon::BarChart),
        ("data_grid", NavIcon::Table),
        ("description_list", NavIcon::Rows),
        ("diff", NavIcon::Code),
        ("dock", NavIcon::Compass),
        ("drag_and_drop_list", NavIcon::Move),
        ("editor", NavIcon::Code),
        ("grid_layout", NavIcon::Layout),
        ("image", NavIcon::Image),
        ("item", NavIcon::Rows),
        ("kbd", NavIcon::Keyboard),
        ("list", NavIcon::Rows),
        ("markdown", NavIcon::Markdown),
        ("marker", NavIcon::Tag),
        ("message", NavIcon::MessageSquare),
        ("message_scroller", NavIcon::MessageSquare),
        ("pdf_viewer", NavIcon::FileText),
        ("qr_code", NavIcon::QrCode),
        ("resizable", NavIcon::Columns),
        ("scroll_area", NavIcon::Scroll),
        ("separator", NavIcon::Separator),
        ("settings", NavIcon::Settings),
        ("sound", NavIcon::Volume2),
        ("status_bar", NavIcon::Activity),
        ("tag_group", NavIcon::Tag),
        ("text_view", NavIcon::FileText),
        ("theme", NavIcon::Palette),
        ("video_player", NavIcon::Play),
        ("virtual_list", NavIcon::Rows),
        ("world_map", NavIcon::Globe),
    ]
}

/// Static sidebar group list derived once from `ComponentCategory::ALL`.
pub fn nav_groups() -> &'static [&'static str] {
    static GROUPS: OnceLock<&'static [&'static str]> = OnceLock::new();
    GROUPS.get_or_init(|| {
        let mut out = vec!["Getting Started"];
        for cat in components::ComponentCategory::ALL.iter().copied() {
            out.push(cat.label());
        }
        Box::leak(out.into_boxed_slice())
    })
}

/// Static sidebar & `⌘K` navigation entries derived once from `components::DEMOS`.
pub fn nav_items() -> &'static [NavEntry] {
    static ITEMS: OnceLock<&'static [NavEntry]> = OnceLock::new();
    ITEMS.get_or_init(|| {
        let count_badge: &'static str =
            Box::leak(components::DEMOS.len().to_string().into_boxed_str());
        let mut out = vec![
            NavEntry {
                id: "docs",
                label: "Introduction",
                group: "Getting Started",
                badge: None,
            },
            NavEntry {
                id: "catalog",
                label: "Component Catalog",
                group: "Getting Started",
                badge: Some(count_badge),
            },
            NavEntry {
                id: "demos",
                label: "Demo Apps",
                group: "Getting Started",
                badge: Some("6"),
            },
            NavEntry {
                id: "skill",
                label: "SKILL.md",
                group: "Getting Started",
                badge: Some("AI"),
            },
        ];

        for cat in components::ComponentCategory::ALL.iter().copied() {
            let group = cat.label();
            for demo in components::DEMOS
                .iter()
                .filter(|c| components::category_of(c.name) == cat)
            {
                let label: &'static str =
                    Box::leak(title_case_component(demo.name).into_boxed_str());
                out.push(NavEntry {
                    id: demo.name,
                    label,
                    group,
                    badge: None,
                });
            }
        }

        Box::leak(out.into_boxed_slice())
    })
}

/// Top navigation tabs where "Docs" stays active on docs, skill, and all component pages.
pub fn top_nav() -> &'static [TopNavItem] {
    static TOP_NAV: OnceLock<&'static [TopNavItem]> = OnceLock::new();
    TOP_NAV.get_or_init(|| {
        let mut docs_ids = vec!["docs", "skill"];
        for demo in components::DEMOS.iter() {
            docs_ids.push(demo.name);
        }
        let docs_active: &'static [&'static str] = Box::leak(docs_ids.into_boxed_slice());

        Box::leak(Box::new([
            TopNavItem {
                id: "home",
                label: "Home",
                href: None,
                active_ids: &["home"],
            },
            TopNavItem {
                id: "docs",
                label: "Docs",
                href: None,
                active_ids: docs_active,
            },
            TopNavItem {
                id: "catalog",
                label: "Catalog",
                href: None,
                active_ids: &["catalog"],
            },
            TopNavItem {
                id: "demos",
                label: "Demos",
                href: None,
                active_ids: &["demos"],
            },
        ]))
    })
}

/// Right-rail library snapshot metrics.
pub fn snapshot_stats() -> &'static [SnapshotStat] {
    static STATS: OnceLock<&'static [SnapshotStat]> = OnceLock::new();
    STATS.get_or_init(|| {
        let total: &'static str = Box::leak(components::DEMOS.len().to_string().into_boxed_str());
        Box::leak(Box::new([
            SnapshotStat {
                label: "Components",
                value: total,
            },
            SnapshotStat {
                label: "document::eval",
                value: "0",
            },
            SnapshotStat {
                label: "Dioxus",
                value: "0.8",
            },
            SnapshotStat {
                label: "WCAG",
                value: "2.2 AA",
            },
        ]))
    })
}

/// Cached per-component TOC entries (Preview, Examples, Installation, + `<h2>` headings).
pub fn component_toc(name: &str) -> &'static [TocEntry] {
    static TOCS: OnceLock<HashMap<&'static str, &'static [TocEntry]>> = OnceLock::new();
    let map = TOCS.get_or_init(|| {
        let mut out = HashMap::new();
        for demo in components::DEMOS.iter() {
            let mut entries = vec![TocEntry {
                id: "component-preview",
                label: "Preview",
            }];
            if demo.variants.len() > 1 {
                entries.push(TocEntry {
                    id: "variants",
                    label: "Examples & Slots",
                });
            }
            entries.push(TocEntry {
                id: "installation",
                label: "Installation",
            });
            let headings = extract_doc_headings(demo.docs);
            if headings.is_empty() {
                entries.push(TocEntry {
                    id: "usage-notes",
                    label: "API & Usage notes",
                });
            } else {
                for (slug, label) in headings {
                    entries.push(TocEntry {
                        id: Box::leak(slug.into_boxed_str()),
                        label: Box::leak(label.into_boxed_str()),
                    });
                }
            }
            let leaked: &'static [TocEntry] = Box::leak(entries.into_boxed_slice());
            out.insert(demo.name, leaked);
        }
        out
    });

    map.get(name).copied().unwrap_or(&[])
}

/// Cached per-component CLI install command (`dx components add <name>`).
pub fn component_install_cmd(name: &str) -> &'static str {
    static CMDS: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    let map = CMDS.get_or_init(|| {
        let mut out = HashMap::new();
        for demo in components::DEMOS.iter() {
            let cmd: &'static str =
                Box::leak(format!("dx components add {}", demo.name).into_boxed_str());
            out.insert(demo.name, cmd);
        }
        out
    });
    map.get(name).copied().unwrap_or("dx components list")
}

/// Cached per-component `<title>` string.
pub fn component_page_title(name: &str) -> &'static str {
    static TITLES: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    let map = TITLES.get_or_init(|| {
        let mut out = HashMap::new();
        for demo in components::DEMOS.iter() {
            let title: &'static str = Box::leak(
                format!("{} — Dioxus Ui", title_case_component(demo.name)).into_boxed_str(),
            );
            out.insert(demo.name, title);
        }
        out
    });
    map.get(name).copied().unwrap_or("Component — Dioxus Ui")
}

fn title_case_component(raw: &str) -> String {
    raw.split(['_', '-'])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[component]
pub fn CatalogCardThumb(name: &'static str) -> Element {
    let kind =
        match name {
            "chart" => "chart",
            "world_map" => "globe",
            "data_grid" | "virtual_list" | "drag_and_drop_list" | "list" | "description_list"
            | "item" => "table",
            "calendar" | "date_picker" | "time_field" => "calendar",
            "bubble" | "message" | "message_scroller" => "chat",
            "command" | "search_field" => "command",
            "dock" | "resizable" | "grid_layout" | "sidebar" => "dock",
            "tabs" | "navbar" | "menubar" | "toolbar" | "breadcrumb" | "pagination" | "stepper" => {
                "tabs"
            }
            "switch" | "checkbox" | "radio_group" | "slider" | "toggle" | "toggle_group"
            | "rating" => "controls",
            "input" | "textarea" | "select" | "combobox" | "number_field" | "otp_input"
            | "color_picker" | "field" | "fieldset" | "form" | "label" | "questionnaire" => "forms",
            "button" | "kbd" | "tag_group" | "marker" => "buttons",
            "audio_player" | "video_player" | "sound" | "image" | "carousel" | "avatar"
            | "aspect_ratio" | "qr_code" | "pdf_viewer" => "media",
            "accordion" | "collapsible" | "tree_view" | "dropdown_menu" | "context_menu" => {
                "disclosure"
            }
            "dialog" | "alert_dialog" | "sheet" | "drawer" | "popover" | "tooltip"
            | "hover_card" => "modal",
            "alert" | "toast" | "progress" | "meter" | "spinner" | "skeleton" | "badge"
            | "status_bar" => "feedback",
            _ => "surface",
        };
    let grad_id = format!("dx-thumb-chart-grad-{name}");
    let grad_url = format!("url(#{grad_id})");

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
                            linearGradient { id: "{grad_id}", x1: "0", y1: "0", x2: "0", y2: "1",
                                stop { offset: "0%", stop_color: "var(--dx-accent)", stop_opacity: "0.38" }
                                stop { offset: "100%", stop_color: "var(--dx-accent)", stop_opacity: "0" }
                            }
                        }
                        path {
                            d: "M12 52 C 36 44, 48 26, 72 30 C 96 34, 114 22, 134 18 C 150 15, 160 12, 168 10 L 168 62 L 12 62 Z",
                            fill: "{grad_url}",
                        }
                        path {
                            d: "M12 52 C 36 44, 48 26, 72 30 C 96 34, 114 22, 134 18 C 150 15, 160 12, 168 10",
                            stroke: "var(--dx-accent)",
                            stroke_width: "2.2",
                            stroke_linecap: "round",
                        }
                    }
                },
                "globe" => rsx! {
                    svg {
                        class: "dx-thumb-svg",
                        view_box: "0 0 180 68",
                        fill: "none",
                        "aria-hidden": "true",
                        circle { cx: "90", cy: "34", r: "24", stroke: "var(--dx-accent)", stroke_width: "1.6", opacity: "0.85" }
                        ellipse { cx: "90", cy: "34", rx: "11", ry: "24", stroke: "var(--dx-accent)", stroke_width: "1.2", opacity: "0.55" }
                        line { x1: "66", y1: "34", x2: "114", y2: "34", stroke: "var(--dx-accent)", stroke_width: "1.2", opacity: "0.55" }
                        circle { cx: "82", cy: "26", r: "2.5", fill: "var(--dx-accent)" }
                        circle { cx: "101", cy: "38", r: "2.5", fill: "var(--dx-accent)" }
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
                                class: if idx == 4 {
                                    "dx-thumb-cal-cell dx-thumb-cal-active"
                                } else if idx == 5 || idx == 6 {
                                    "dx-thumb-cal-cell dx-thumb-cal-range"
                                } else {
                                    "dx-thumb-cal-cell"
                                },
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
                "forms" => rsx! {
                    div { class: "dx-thumb-forms",
                        div { class: "dx-thumb-field-label" }
                        div { class: "dx-thumb-input", "hello@dioxus.dev" }
                    }
                },
                "buttons" => rsx! {
                    div { class: "dx-thumb-buttons",
                        span { class: "dx-thumb-btn-primary", "Deploy" }
                        span { class: "dx-thumb-btn-outline", "Cancel" }
                    }
                },
                "media" => rsx! {
                    div { class: "dx-thumb-media",
                        span { class: "dx-thumb-play-dot", "▶" }
                        div { class: "dx-thumb-slider",
                            span { class: "dx-thumb-slider-fill" }
                        }
                    }
                },
                "disclosure" => rsx! {
                    div { class: "dx-thumb-disclosure",
                        div { class: "dx-thumb-disclosure-row dx-thumb-disclosure-open",
                            span { "▾" }
                            div { class: "dx-thumb-bar-lg" }
                        }
                        div { class: "dx-thumb-disclosure-row",
                            span { "▸" }
                            div { class: "dx-thumb-bar-sm" }
                        }
                    }
                },
                "modal" => rsx! {
                    div { class: "dx-thumb-modal-backdrop",
                        div { class: "dx-thumb-modal-card",
                            div { class: "dx-thumb-bar-lg" }
                            div { class: "dx-thumb-bar-sm" }
                            div { class: "dx-thumb-modal-actions",
                                span { class: "dx-thumb-btn-outline", "Close" }
                                span { class: "dx-thumb-btn-primary", "Save" }
                            }
                        }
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
