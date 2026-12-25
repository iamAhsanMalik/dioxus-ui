use dioxus::prelude::*;
use dioxus_components::attachment::AttachmentStatus;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
use dioxus_components::Attachment;

fn default_files() -> Vec<(String, String, AttachmentStatus, f64)> {
    vec![
        (
            "architecture.pdf".to_string(),
            "1.4 MB".to_string(),
            AttachmentStatus::Ready,
            100.0,
        ),
        (
            "recording.mp4".to_string(),
            "12.8 MB".to_string(),
            AttachmentStatus::Uploading,
            65.0,
        ),
    ]
}

#[component]
pub fn Demo() -> Element {
    let mut files = use_signal(default_files);
    let uploading = files()
        .iter()
        .filter(|(_, _, status, _)| *status == AttachmentStatus::Uploading)
        .count();

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 30rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                    span { class: "text-sm font-semibold text-foreground", "Attachment Queue" }
                    span { class: "font-mono text-xs tabular-nums text-foreground-muted",
                        "{files().len()} files · {uploading} uploading"
                    }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    disabled: files().len() >= 2,
                    onclick: move |_| files.set(default_files()),
                    "Restore"
                }
            }
            div { style: "min-height: 9rem;",
                Attachment::List {
                    for (idx , (name , size , status , pct)) in files().into_iter().enumerate() {
                        Attachment::Item { key: "{name}", status,
                            Attachment::Preview {
                                if name.ends_with(".pdf") {
                                    "PDF"
                                } else {
                                    "MP4"
                                }
                            }
                            div { style: "flex: 1; display: flex; flex-direction: column; gap: 0.25rem; min-width: 0;",
                                Attachment::Name { "{name}" }
                                Attachment::Meta { "{size}" }
                                if status == AttachmentStatus::Uploading {
                                    Attachment::Progress { value: pct }
                                }
                            }
                            Attachment::Remove {
                                aria_label: format!("Remove {name}"),
                                on_remove: move |_| {
                                    files.with_mut(|list| {
                                        if idx < list.len() {
                                            list.remove(idx);
                                        }
                                    });
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}
