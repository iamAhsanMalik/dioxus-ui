use dioxus::prelude::*;
use dioxus_components::editor::{
    count_lines, end_line_col, Editor, EditorBody, EditorGutter, EditorInput, EditorStatus,
    EditorToolbar,
};

const RUST_SNIPPET: &str = r#"use dioxus::prelude::*;

#[component]
pub fn Counter() -> Element {
    let mut count = use_signal(|| 0);

    rsx! {
        button {
            onclick: move |_| count += 1,
            "Count: {count}"
        }
    }
}"#;

const TS_SNIPPET: &str = r#"export interface SessionConfig {
  region: string;
  timeoutMs: number;
  retries: number;
}

export function createClient(cfg: SessionConfig) {
  return {
    endpoint: `https://${cfg.region}.api.dioxus.dev`,
    timeoutMs: cfg.timeoutMs,
  };
}"#;

const JSON_SNIPPET: &str = r#"{
  "name": "dioxus-ui",
  "version": "0.8.0",
  "features": {
    "zero_js_eval": true,
    "ssr": true
  }
}"#;

const BTN_STYLE: &str = "padding: 0.25rem 0.6rem; border-radius: 0.375rem; border: 1px solid #cbd5e1; background: #ffffff; color: #0f172a; font-size: 0.72rem; font-weight: 500; cursor: pointer;";
const BTN_ACTIVE_STYLE: &str = "padding: 0.25rem 0.6rem; border-radius: 0.375rem; border: 1px solid #0f172a; background: #0f172a; color: #ffffff; font-size: 0.72rem; font-weight: 600; cursor: pointer;";

#[component]
pub fn Demo() -> Element {
    let mut code = use_signal(|| RUST_SNIPPET.to_string());
    let mut language = use_signal(|| "rust".to_string());
    let mut read_only = use_signal(|| false);
    let mut tab_size = use_signal(|| 4usize);
    let mut filename = use_signal(|| "src/counter.rs".to_string());

    let lines = count_lines(&code());
    let (end_ln, end_col) = end_line_col(&code());

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.85rem; width: 100%; max-width: 48rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem; padding: 0.75rem 1rem; border-radius: 0.75rem; border: 1px solid #e2e8f0; background: #f8fafc;",
                div { style: "display: flex; flex-wrap: wrap; gap: 0.35rem; align-items: center;",
                    span { style: "font-size: 0.72rem; font-weight: 600; color: #475569;", "Language:" }
                    for (lbl, lang, file, snippet) in [
                        ("Rust", "rust", "src/counter.rs", RUST_SNIPPET),
                        ("TypeScript", "typescript", "src/client.ts", TS_SNIPPET),
                        ("JSON", "json", "manifest.json", JSON_SNIPPET),
                    ] {
                        button {
                            r#type: "button",
                            style: if language() == lang { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                            onclick: move |_| {
                                language.set(lang.to_string());
                                filename.set(file.to_string());
                                code.set(snippet.to_string());
                            },
                            "{lbl}"
                        }
                    }
                }
                div { style: "display: flex; flex-wrap: wrap; gap: 0.35rem; align-items: center;",
                    button {
                        r#type: "button",
                        style: if read_only() { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                        onclick: move |_| read_only.toggle(),
                        if read_only() { "Mode: Read-Only" } else { "Mode: Editable" }
                    }
                    button {
                        r#type: "button",
                        style: BTN_STYLE,
                        onclick: move |_| tab_size.set(if tab_size() == 4 { 2 } else { 4 }),
                        "Tab: {tab_size()} spaces"
                    }
                }
            }

            Editor {
                value: Some(code()),
                on_value_change: move |next: String| code.set(next),
                language: language(),
                read_only: read_only(),
                aria_label: "Interactive code editor playground".to_string(),
                EditorToolbar {
                    div { style: "display: flex; align-items: center; justify-content: space-between; width: 100%; gap: 0.5rem;",
                        span { style: "font-family: ui-monospace, monospace; font-size: 0.75rem; font-weight: 600;",
                            "{filename}"
                        }
                        div { style: "display: flex; gap: 0.35rem; align-items: center;",
                            span { style: "font-size: 0.7rem; color: #64748b;",
                                "{lines} lines · end ({end_ln}:{end_col})"
                            }
                            button {
                                r#type: "button",
                                style: BTN_STYLE,
                                disabled: read_only(),
                                onclick: move |_| {
                                    let indent = " ".repeat(tab_size());
                                    let indented = code()
                                        .lines()
                                        .map(|l| format!("{indent}{l}"))
                                        .collect::<Vec<_>>()
                                        .join("\n");
                                    code.set(indented);
                                },
                                "Indent"
                            }
                            button {
                                r#type: "button",
                                style: BTN_STYLE,
                                disabled: read_only(),
                                onclick: move |_| {
                                    let next = match language().as_str() {
                                        "typescript" => TS_SNIPPET,
                                        "json" => JSON_SNIPPET,
                                        _ => RUST_SNIPPET,
                                    };
                                    code.set(next.to_string());
                                },
                                "Reset"
                            }
                            button {
                                r#type: "button",
                                style: BTN_STYLE,
                                disabled: read_only(),
                                onclick: move |_| code.set(String::new()),
                                "Clear"
                            }
                        }
                    }
                }
                EditorBody {
                    EditorGutter {}
                    EditorInput {
                        aria_label: "Source code input".to_string(),
                        tab_size: tab_size(),
                    }
                }
                EditorStatus {}
            }
        }
    }
}
