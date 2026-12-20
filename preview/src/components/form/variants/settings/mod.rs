use dioxus::prelude::*;
use dioxus_components::{Fieldset, Form};
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::input::Input;
use dioxus_components::label::Label;
use dioxus_components::switch::Switch;
use dioxus_components::textarea::{Textarea, TextareaVariant};

#[derive(Clone, PartialEq)]
struct SettingsSnapshot {
    display_name: String,
    slug: String,
    bio: String,
    role: &'static str,
    release_alerts: bool,
    weekly_digest: bool,
    audit_logs: bool,
}

impl Default for SettingsSnapshot {
    fn default() -> Self {
        Self {
            display_name: "Ahsan Malik".into(),
            slug: "dioxus-studio".into(),
            bio: "Building cross-platform Rust UI primitives for web, desktop, and Blitz.".into(),
            role: "Maintainer",
            release_alerts: true,
            weekly_digest: false,
            audit_logs: true,
        }
    }
}

#[component]
pub fn Demo() -> Element {
    let mut saved = use_signal(SettingsSnapshot::default);
    let mut draft = use_signal(SettingsSnapshot::default);
    let mut slug_err = use_signal(|| None::<&'static str>);
    let mut saved_notice = use_signal(|| false);

    let is_dirty = draft() != saved();
    let bio_len = draft().bio.chars().count();

    rsx! {
        div { class: "w-full max-w-xl rounded-xl border border-border bg-surface p-6 shadow-sm",
            div { class: "mb-4 flex flex-wrap items-center justify-between gap-2",
                div {
                    h3 { class: "m-0 text-base font-semibold text-foreground",
                        "Workspace & Notification Settings"
                    }
                    p { class: "mt-0.5 mb-0 text-xs text-foreground-muted",
                        "Combines `Form::*`, `Fieldset::*`, `Textarea`, and `Switch` with live dirty-state tracking."
                    }
                }
                if is_dirty {
                    span { class: "rounded-full border border-[var(--dx-accent)] bg-[var(--dx-accent-soft)] px-2.5 py-0.5 font-mono text-[11px] font-semibold text-[var(--dx-accent)]",
                        "Unsaved changes"
                    }
                }
            }

            Form::Root {
                novalidate: true,
                onsubmit: move |evt: FormEvent| {
                    evt.prevent_default();
                    let slug = draft().slug;
                    let valid_slug = !slug.is_empty()
                        && slug
                            .chars()
                            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
                    if !valid_slug {
                        slug_err.set(Some("Slug must use lowercase letters, digits, or hyphens only."));
                        saved_notice.set(false);
                        return;
                    }
                    slug_err.set(None);
                    saved.set(draft());
                    saved_notice.set(true);
                },

                Fieldset::Root {
                    Fieldset::Legend { "Workspace Profile" }

                    div { class: "grid grid-cols-1 gap-3 sm:grid-cols-2",
                        Form::Field {
                            Label { html_for: "settings-name", "Display name" }
                            Input {
                                id: "settings-name",
                                value: draft().display_name,
                                oninput: move |e: FormEvent| {
                                    draft.with_mut(|d| d.display_name = e.value());
                                    saved_notice.set(false);
                                },
                            }
                        }
                        Form::Field { invalid: slug_err().is_some(),
                            Label { html_for: "settings-slug", "Workspace slug" }
                            Input {
                                id: "settings-slug",
                                value: draft().slug,
                                oninput: move |e: FormEvent| {
                                    draft.with_mut(|d| d.slug = e.value());
                                    slug_err.set(None);
                                    saved_notice.set(false);
                                },
                            }
                            if let Some(msg) = slug_err() {
                                Form::Message { error: true, "{msg}" }
                            }
                        }
                    }

                    Form::Field {
                        div { class: "flex items-center justify-between",
                            Label { html_for: "settings-bio", "Bio" }
                            span { class: "font-mono text-[11px] text-foreground-muted",
                                "{bio_len} / 160"
                            }
                        }
                        Textarea {
                            id: "settings-bio",
                            variant: TextareaVariant::Default,
                            value: draft().bio,
                            oninput: move |e: FormEvent| {
                                let clipped: String = e.value().chars().take(160).collect();
                                draft.with_mut(|d| d.bio = clipped);
                                saved_notice.set(false);
                            },
                        }
                    }

                    Form::Field {
                        span { class: "text-xs font-medium text-foreground", "Default member role" }
                        div { class: "flex flex-wrap gap-1.5",
                            for role in ["Admin", "Maintainer", "Viewer"] {
                                button {
                                    key: "{role}",
                                    r#type: "button",
                                    class: if draft().role == role {
                                        "rounded-md border border-[var(--dx-accent)] bg-[var(--dx-accent-soft)] px-3 py-1 text-xs font-semibold text-[var(--dx-accent)]"
                                    } else {
                                        "rounded-md border border-border bg-surface-subtle px-3 py-1 text-xs font-medium text-foreground-muted hover:text-foreground"
                                    },
                                    onclick: move |_| {
                                        draft.with_mut(|d| d.role = role);
                                        saved_notice.set(false);
                                    },
                                    "{role}"
                                }
                            }
                        }
                    }
                }

                Fieldset::Root {
                    Fieldset::Legend { "Notifications & Security" }

                    div { class: "flex flex-col gap-3",
                        div { class: "flex items-center justify-between gap-4",
                            div {
                                p { class: "m-0 text-xs font-medium text-foreground", "Release alerts" }
                                p { class: "m-0 text-[11px] text-foreground-muted", "Notify when a new crate version publishes." }
                            }
                            Switch {
                                checked: draft().release_alerts,
                                aria_label: "Toggle release alerts",
                                on_checked_change: move |v| {
                                    draft.with_mut(|d| d.release_alerts = v);
                                    saved_notice.set(false);
                                },
                            }
                        }
                        div { class: "flex items-center justify-between gap-4",
                            div {
                                p { class: "m-0 text-xs font-medium text-foreground", "Weekly digest" }
                                p { class: "m-0 text-[11px] text-foreground-muted", "Summary of PRs, accessibility checks, and usage." }
                            }
                            Switch {
                                checked: draft().weekly_digest,
                                aria_label: "Toggle weekly digest",
                                on_checked_change: move |v| {
                                    draft.with_mut(|d| d.weekly_digest = v);
                                    saved_notice.set(false);
                                },
                            }
                        }
                        div { class: "flex items-center justify-between gap-4",
                            div {
                                p { class: "m-0 text-xs font-medium text-foreground", "Security audit stream" }
                                p { class: "m-0 text-[11px] text-foreground-muted", "Record role updates and API token rotations." }
                            }
                            Switch {
                                checked: draft().audit_logs,
                                aria_label: "Toggle security audit stream",
                                on_checked_change: move |v| {
                                    draft.with_mut(|d| d.audit_logs = v);
                                    saved_notice.set(false);
                                },
                            }
                        }
                    }
                }

                Form::Actions {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        disabled: !is_dirty,
                        onclick: move |_| {
                            draft.set(saved());
                            slug_err.set(None);
                            saved_notice.set(false);
                        },
                        "Discard"
                    }
                    Button {
                        r#type: "submit",
                        disabled: !is_dirty,
                        "Save changes"
                    }
                }

                if saved_notice() {
                    p {
                        class: "m-0 rounded-lg border border-border bg-surface-subtle px-3 py-2 text-xs font-medium text-[var(--secondary-success-color)]",
                        role: "status",
                        "Settings saved for @{saved().slug}."
                    }
                }
            }
        }
    }
}
