use dioxus::prelude::*;
use dioxus_components::checkbox::Checkbox;
use dioxus_primitives::Checkbox::CheckboxState;

#[component]
pub fn Demo() -> Element {
    let mut tos = use_signal(|| CheckboxState::Unchecked);
    let mut changelog = use_signal(|| CheckboxState::Checked);
    let mut security = use_signal(|| CheckboxState::Checked);

    let enabled_count = [tos(), changelog(), security()]
        .iter()
        .filter(|s| matches!(s, CheckboxState::Checked))
        .count();

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 28rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Account Preferences" }
                    span { class: "text-xs text-foreground-subtle",
                        "Toggle options via click or Spacebar."
                    }
                }
                span {
                    class: "font-mono text-xs text-foreground-muted",
                    style: "padding: 0.15rem 0.55rem; border-radius: 9999px; border: 1px solid var(--border, #334155); white-space: nowrap;",
                    "{enabled_count} of 3 active"
                }
            }

            div { style: "display: flex; flex-direction: column; gap: 0.65rem;",
                // Primary row (preserves exact Playwright anchor: aria_label = "Demo Checkbox", initially unchecked)
                div {
                    class: "rounded-lg border border-border bg-surface-subtle p-3",
                    style: "display: flex; align-items: flex-start; gap: 0.75rem;",
                    Checkbox {
                        name: "tos-check",
                        aria_label: "Demo Checkbox",
                        checked: tos(),
                        on_checked_change: move |next| tos.set(next),
                    }
                    div { style: "display: flex; flex-direction: column; gap: 0.15rem;",
                        span { class: "text-sm font-medium leading-none text-foreground",
                            "Accept terms and conditions"
                        }
                        span { class: "text-xs text-foreground-muted",
                            "You agree to our Terms of Service and Privacy Policy."
                        }
                    }
                }

                div {
                    class: "rounded-lg border border-border bg-surface-subtle p-3",
                    style: "display: flex; align-items: flex-start; gap: 0.75rem;",
                    Checkbox {
                        name: "changelog-check",
                        aria_label: "Product changelog emails",
                        checked: changelog(),
                        on_checked_change: move |next| changelog.set(next),
                    }
                    div { style: "display: flex; flex-direction: column; gap: 0.15rem;",
                        span { class: "text-sm font-medium leading-none text-foreground",
                            "Product changelog emails"
                        }
                        span { class: "text-xs text-foreground-muted",
                            "Weekly digest of new Dioxus UI primitives and releases."
                        }
                    }
                }

                div {
                    class: "rounded-lg border border-border bg-surface-subtle p-3",
                    style: "display: flex; align-items: flex-start; gap: 0.75rem;",
                    Checkbox {
                        name: "security-check",
                        aria_label: "Security alerts",
                        checked: security(),
                        on_checked_change: move |next| security.set(next),
                    }
                    div { style: "display: flex; flex-direction: column; gap: 0.15rem;",
                        span { class: "text-sm font-medium leading-none text-foreground",
                            "Security & billing alerts"
                        }
                        span { class: "text-xs text-foreground-muted",
                            "Instant notifications for token expiry or failed deploys."
                        }
                    }
                }
            }
        }
    }
}
