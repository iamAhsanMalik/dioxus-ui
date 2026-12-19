use dioxus::prelude::*;
use dioxus_components::avatar::{AvatarImageSize, ImageAvatar};
use dioxus_components::drag_and_drop_list::*;

#[derive(Clone, Copy)]
struct TaskView {
    code: &'static str,
    title: &'static str,
    status: &'static str,
    assignee: &'static str,
    avatar: &'static str,
    due: &'static str,
    urgent: bool,
}

const AVATARS: &[&str] = &[
    "https://avatars.githubusercontent.com/u/66571940?s=96&v=4",
    "https://avatars.githubusercontent.com/u/1007307?s=70&v=4",
    "https://avatars.githubusercontent.com/u/10237910?s=70&v=4",
];

const TASKS: &[TaskView] = &[
    TaskView {
        code: "LNC-128",
        title: "Ship Q2 product roadmap",
        status: "In progress",
        assignee: "JS",
        avatar: AVATARS[0],
        due: "Today",
        urgent: true,
    },
    TaskView {
        code: "LNC-142",
        title: "Redesign onboarding flow",
        status: "In review",
        assignee: "MP",
        avatar: AVATARS[1],
        due: "Apr 24",
        urgent: false,
    },
    TaskView {
        code: "LNC-147",
        title: "Audit payment webhook logs",
        status: "In progress",
        assignee: "KT",
        avatar: AVATARS[2],
        due: "Apr 29",
        urgent: false,
    },
    TaskView {
        code: "LNC-151",
        title: "Draft changelog for v2.4",
        status: "To do",
        assignee: "AR",
        avatar: AVATARS[0],
        due: "May 02",
        urgent: false,
    },
    TaskView {
        code: "LNC-156",
        title: "Migrate analytics to ClickHouse",
        status: "Blocked",
        assignee: "DL",
        avatar: AVATARS[1],
        due: "May 05",
        urgent: false,
    },
    TaskView {
        code: "LNC-160",
        title: "Archive legacy API endpoints",
        status: "Backlog",
        assignee: "SC",
        avatar: AVATARS[2],
        due: "Later",
        urgent: false,
    },
];

#[component]
pub fn Demo() -> Element {
    let items: Vec<Element> = TASKS.iter().map(|t| task_item(*t)).collect();

    rsx! {
        div { class: "mx-auto w-full max-w-md rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-baseline justify-between gap-4",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Launch priorities" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Drag or press Space / Enter + arrows to reorder."
                    }
                }
                span { class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 text-[11px] font-medium tabular-nums text-foreground-muted",
                    "6 active"
                }
            }
            div {
                DragAndDropList { items }
            }
        }
    }
}

fn task_item(t: TaskView) -> Element {
    let urgent_attr = if t.urgent { "true" } else { "false" };
    let avatar_label = format!("Assigned to {}", t.assignee);
    let due_class = if t.urgent {
        "font-medium text-foreground"
    } else {
        "text-foreground-muted"
    };

    rsx! {
        div { key: "{t.code}", class: "flex w-full min-w-0 items-center gap-3",
            div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                div { class: "truncate text-[13.5px] font-medium text-foreground", "{t.title}" }
                div { class: "flex items-center gap-1.5 text-[11.5px] tabular-nums text-foreground-muted",
                    span { class: "font-mono text-[10.5px] font-medium tracking-wide text-foreground-subtle",
                        "{t.code}"
                    }
                    span {
                        class: "h-0.5 w-0.5 shrink-0 rounded-full bg-border-strong",
                        aria_hidden: "true",
                    }
                    span { "{t.status}" }
                    span {
                        class: "h-0.5 w-0.5 shrink-0 rounded-full bg-border-strong",
                        aria_hidden: "true",
                    }
                    span { class: "{due_class}", "data-urgent": "{urgent_attr}", "{t.due}" }
                }
            }
            ImageAvatar {
                size: AvatarImageSize::Small,
                aria_label: "{avatar_label}",
                style: "user-select: none;",
                src: "{t.avatar}",
                alt: "{avatar_label}",
                "{t.assignee}"
            }
        }
    }
}
