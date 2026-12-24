use dioxus::prelude::*;
use dioxus_components::attachment::{
    AttachmentItem, AttachmentList, AttachmentMeta, AttachmentName, AttachmentPreview,
    AttachmentProgress, AttachmentRemove, AttachmentStatus,
};

#[derive(Clone, PartialEq)]
struct FileEntry {
    id: usize,
    name: String,
    kind: &'static str,
    size: String,
    status: AttachmentStatus,
    progress: f64,
}

fn seed_files() -> Vec<FileEntry> {
    vec![
        FileEntry {
            id: 1,
            name: "architecture-spec.pdf".to_string(),
            kind: "PDF",
            size: "1.4 MB".to_string(),
            status: AttachmentStatus::Ready,
            progress: 100.0,
        },
        FileEntry {
            id: 2,
            name: "walkthrough.mp4".to_string(),
            kind: "MP4",
            size: "14.2 MB".to_string(),
            status: AttachmentStatus::Uploading,
            progress: 62.0,
        },
        FileEntry {
            id: 3,
            name: "tokens-export.json".to_string(),
            kind: "JSON",
            size: "84 KB".to_string(),
            status: AttachmentStatus::Pending,
            progress: 0.0,
        },
        FileEntry {
            id: 4,
            name: "raw-capture.mov".to_string(),
            kind: "MOV",
            size: "48.0 MB".to_string(),
            status: AttachmentStatus::Error,
            progress: 18.0,
        },
    ]
}

const BTN_STYLE: &str = "padding: 0.25rem 0.65rem; border-radius: 0.375rem; border: 1px solid #cbd5e1; background: #ffffff; color: #0f172a; font-size: 0.72rem; font-weight: 500; cursor: pointer;";
const BTN_ACTIVE_STYLE: &str = "padding: 0.25rem 0.65rem; border-radius: 0.375rem; border: 1px solid #0f172a; background: #0f172a; color: #ffffff; font-size: 0.72rem; font-weight: 600; cursor: pointer;";

#[component]
pub fn Demo() -> Element {
    let mut files = use_signal(seed_files);
    let mut next_id = use_signal(|| 5usize);
    let mut lock_remove = use_signal(|| false);

    let snapshot = files();
    let pending_cnt = snapshot
        .iter()
        .filter(|f| f.status == AttachmentStatus::Pending)
        .count();
    let uploading_cnt = snapshot
        .iter()
        .filter(|f| f.status == AttachmentStatus::Uploading)
        .count();
    let ready_cnt = snapshot
        .iter()
        .filter(|f| f.status == AttachmentStatus::Ready)
        .count();
    let error_cnt = snapshot
        .iter()
        .filter(|f| f.status == AttachmentStatus::Error)
        .count();

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem; width: 100%; max-width: 40rem; padding: 1.25rem; border-radius: 0.75rem; border: 1px solid #e2e8f0; background: #f8fafc;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div {
                    h3 { style: "margin: 0; font-size: 0.9rem; font-weight: 600; color: #0f172a;",
                        "Attachment Upload Queue"
                    }
                    p { style: "margin: 0.15rem 0 0; font-size: 0.72rem; color: #64748b;",
                        "Pending: {pending_cnt} · Uploading: {uploading_cnt} · Ready: {ready_cnt} · Error: {error_cnt}"
                    }
                }
                div { style: "display: flex; flex-wrap: wrap; gap: 0.35rem;",
                    button {
                        r#type: "button",
                        style: BTN_ACTIVE_STYLE,
                        onclick: move |_| {
                            files.with_mut(|list| {
                                for item in list.iter_mut() {
                                    match item.status {
                                        AttachmentStatus::Pending => {
                                            item.status = AttachmentStatus::Uploading;
                                            item.progress = 20.0;
                                        }
                                        AttachmentStatus::Uploading => {
                                            item.progress = (item.progress + 20.0).min(100.0);
                                            if item.progress >= 100.0 {
                                                item.status = AttachmentStatus::Ready;
                                            }
                                        }
                                        AttachmentStatus::Ready | AttachmentStatus::Error => {}
                                    }
                                }
                            });
                        },
                        "Advance +20%"
                    }
                    button {
                        r#type: "button",
                        style: BTN_STYLE,
                        onclick: move |_| {
                            let id = next_id();
                            next_id.set(id + 1);
                            files.with_mut(|list| {
                                list.push(FileEntry {
                                    id,
                                    name: format!("snapshot-{id}.png"),
                                    kind: "PNG",
                                    size: "620 KB".to_string(),
                                    status: AttachmentStatus::Pending,
                                    progress: 0.0,
                                });
                            });
                        },
                        "+ Add File"
                    }
                    button {
                        r#type: "button",
                        style: if lock_remove() { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                        onclick: move |_| lock_remove.toggle(),
                        if lock_remove() { "Remove: Locked" } else { "Remove: Enabled" }
                    }
                    button {
                        r#type: "button",
                        style: BTN_STYLE,
                        onclick: move |_| files.set(seed_files()),
                        "Reset"
                    }
                }
            }

            AttachmentList { aria_label: "Upload queue attachments".to_string(),
                for entry in snapshot {
                    {
                        let item_id = entry.id;
                        let status = entry.status;
                        let status_label = match status {
                            AttachmentStatus::Pending => "Queued",
                            AttachmentStatus::Uploading => "Uploading",
                            AttachmentStatus::Ready => "Complete",
                            AttachmentStatus::Error => "Failed — exceeds limit",
                        };
                        rsx! {
                            AttachmentItem { key: "att-{item_id}", status,
                                AttachmentPreview { "{entry.kind}" }
                                div { style: "display: flex; flex: 1; flex-direction: column; gap: 0.2rem; min-width: 0;",
                                    AttachmentName { "{entry.name}" }
                                    AttachmentMeta { "{entry.size} · {status_label}" }
                                    if matches!(status, AttachmentStatus::Uploading | AttachmentStatus::Error) {
                                        AttachmentProgress {
                                            value: entry.progress,
                                            aria_label: format!("Upload progress for {}", entry.name),
                                        }
                                    }
                                }
                                if status == AttachmentStatus::Error {
                                    button {
                                        r#type: "button",
                                        style: BTN_STYLE,
                                        onclick: move |_| {
                                            files.with_mut(|list| {
                                                if let Some(f) = list.iter_mut().find(|x| x.id == item_id) {
                                                    f.status = AttachmentStatus::Uploading;
                                                    f.progress = 25.0;
                                                }
                                            });
                                        },
                                        "Retry"
                                    }
                                }
                                AttachmentRemove {
                                    disabled: lock_remove(),
                                    aria_label: format!("Remove {}", entry.name),
                                    on_remove: move |_| {
                                        files.with_mut(|list| list.retain(|x| x.id != item_id));
                                    },
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
