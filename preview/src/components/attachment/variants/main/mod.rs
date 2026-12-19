use dioxus::prelude::*;
use dioxus_components::attachment::{
    AttachmentItem, AttachmentList, AttachmentMeta, AttachmentName, AttachmentPreview,
    AttachmentProgress, AttachmentRemove, AttachmentStatus,
};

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

    rsx! {
        div { class: "w-full max-w-lg rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Upload Queue" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Track file uploads, live progress, and removable attachments."
                    }
                }
                div { class: "flex items-center gap-2",
                    span { class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 text-[11px] font-medium text-foreground-muted",
                        "{files().len()} files"
                    }
                    if files().len() < 2 {
                        button {
                            r#type: "button",
                            class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 text-[11px] font-medium text-foreground hover:bg-surface-hover",
                            onclick: move |_| files.set(default_files()),
                            "Restore"
                        }
                    }
                }
            }
            AttachmentList {
                for (idx , (name , size , status , pct)) in files().into_iter().enumerate() {
                    AttachmentItem { key: "{name}", status,
                        AttachmentPreview { "FILE" }
                        div { class: "flex flex-1 flex-col gap-1",
                            AttachmentName { "{name}" }
                            AttachmentMeta { "{size}" }
                            if status == AttachmentStatus::Uploading {
                                AttachmentProgress { value: pct }
                            }
                        }
                        AttachmentRemove {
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
