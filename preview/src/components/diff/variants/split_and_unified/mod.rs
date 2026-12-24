use dioxus::prelude::*;
use dioxus_components::diff::{
    compute_line_diff, Diff, DiffBody, DiffHeader, DiffLineKind, DiffMode, DiffModeToggle,
    DiffStats, DiffTitle,
};

const ROUTER_OLD: &str = r#"pub fn resolve_route(path: &str) -> &'static str {
    match path {
        "/" => "home",
        "/docs" => "docs",
        _ => "not_found",
    }
}"#;

const ROUTER_NEW: &str = r#"pub fn resolve_route(path: &str) -> Route {
    match path {
        "/" => Route::Home,
        "/docs" => Route::Docs,
        "/components" => Route::Components,
        _ => Route::NotFound,
    }
}"#;

const CARGO_OLD: &str = r#"[package]
name = "dioxus-ui"
version = "0.7.2"
edition = "2021"

[dependencies]
dioxus = "0.7.0""#;

const CARGO_NEW: &str = r#"[package]
name = "dioxus-ui"
version = "0.8.0"
edition = "2024"

[dependencies]
dioxus = "0.7.3"
serde = { version = "1.0", features = ["derive"] }"#;

const BTN_STYLE: &str = "padding: 0.25rem 0.65rem; border-radius: 0.375rem; border: 1px solid #cbd5e1; background: #ffffff; color: #0f172a; font-size: 0.72rem; font-weight: 500; cursor: pointer;";
const BTN_ACTIVE_STYLE: &str = "padding: 0.25rem 0.65rem; border-radius: 0.375rem; border: 1px solid #0f172a; background: #0f172a; color: #ffffff; font-size: 0.72rem; font-weight: 600; cursor: pointer;";

#[component]
pub fn Demo() -> Element {
    let mut mode = use_signal(|| DiffMode::Split);
    let mut file_idx = use_signal(|| 0usize);

    let (title, original, modified) = if file_idx() == 0 {
        (
            "src/router.rs",
            ROUTER_OLD.to_string(),
            ROUTER_NEW.to_string(),
        )
    } else {
        ("Cargo.toml", CARGO_OLD.to_string(), CARGO_NEW.to_string())
    };

    let diff_lines = compute_line_diff(&original, &modified);
    let context_count = diff_lines
        .iter()
        .filter(|l| l.kind == DiffLineKind::Context)
        .count();
    let added_count = diff_lines
        .iter()
        .filter(|l| l.kind == DiffLineKind::Added)
        .count();
    let removed_count = diff_lines
        .iter()
        .filter(|l| l.kind == DiffLineKind::Removed)
        .count();

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem; width: 100%; max-width: 48rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem; padding: 0.75rem 1rem; border-radius: 0.75rem; border: 1px solid #e2e8f0; background: #f8fafc;",
                div { style: "display: flex; gap: 0.35rem; align-items: center;",
                    span { style: "font-size: 0.72rem; font-weight: 600; color: #475569;", "File:" }
                    button {
                        r#type: "button",
                        style: if file_idx() == 0 { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                        onclick: move |_| file_idx.set(0),
                        "src/router.rs"
                    }
                    button {
                        r#type: "button",
                        style: if file_idx() == 1 { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                        onclick: move |_| file_idx.set(1),
                        "Cargo.toml"
                    }
                }
                div { style: "display: flex; gap: 0.35rem; align-items: center;",
                    span { style: "font-size: 0.72rem; font-weight: 600; color: #475569;", "Mode:" }
                    button {
                        r#type: "button",
                        style: if mode() == DiffMode::Split { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                        onclick: move |_| mode.set(DiffMode::Split),
                        "Split"
                    }
                    button {
                        r#type: "button",
                        style: if mode() == DiffMode::Unified { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                        onclick: move |_| mode.set(DiffMode::Unified),
                        "Unified"
                    }
                }
            }

            div { style: "font-size: 0.72rem; color: #64748b; display: flex; gap: 0.75rem;",
                span { "LCS Summary:" }
                span { "{context_count} context" }
                span { style: "color: #059669;", "+{added_count} added" }
                span { style: "color: #dc2626;", "-{removed_count} removed" }
            }

            Diff {
                original,
                modified,
                mode: Some(mode()),
                on_mode_change: move |next: DiffMode| mode.set(next),
                aria_label: format!("Diff for {title}"),
                DiffHeader {
                    DiffTitle { "{title}" }
                    DiffStats {}
                    DiffModeToggle {}
                }
                DiffBody {}
            }

            Diff {
                original: "color: #334155;\nfont-size: 13px;\npadding: 8px;".to_string(),
                modified: "color: #0f172a;\nfont-size: 14px;\npadding: 8px;\nborder-radius: 6px;".to_string(),
                default_mode: DiffMode::Unified,
                aria_label: "Uncontrolled unified CSS diff".to_string(),
                DiffHeader {
                    DiffTitle { "styles/card.css (default_mode: Unified)" }
                    DiffStats {}
                    DiffModeToggle {}
                }
                DiffBody {}
            }
        }
    }
}
