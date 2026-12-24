#![allow(unpredictable_function_pointer_comparisons)]

use crate::components::{
    self,
    avatar::{AvatarImageSize, ImageAvatar},
    badge::{Badge, BadgeStyle, BadgeVariant, VerifiedIcon},
    button::{Button, ButtonVariant},
    checkbox::Checkbox,
    color_picker::ColorPicker,
    combobox::{Combobox, ComboboxEmpty, ComboboxOption},
    drag_and_drop_list::DragAndDropList,
    input::Input,
    item::{
        Item, ItemContent, ItemDescription, ItemMedia, ItemMediaVariant, ItemTitle, ItemVariant,
    },
    label::Label,
    progress::Progress,
    radio_group::{RadioGroup, RadioItem},
    slider::Slider,
    switch::Switch,
    tabs::{TabContent, TabList, TabTrigger, Tabs},
    textarea::{Textarea, TextareaVariant},
    toggle_group::{ToggleGroup, ToggleItem},
};
use dioxus::prelude::*;
use dioxus_icons::lucide::{Pause, Play, SkipBack, SkipForward};
use std::time::Duration;
use web_time::Instant;

pub(crate) struct MasonryEntry {
    pub(crate) component: fn() -> Element,
    pub(crate) popout: bool,
}

pub(crate) const BLOCKS: &[MasonryEntry] = &[
    MasonryEntry {
        component: BlockSignIn,
        popout: false,
    },
    MasonryEntry {
        component: BlockProfile,
        popout: false,
    },
    MasonryEntry {
        component: BlockStats,
        popout: false,
    },
    MasonryEntry {
        component: BlockInbox,
        popout: false,
    },
    MasonryEntry {
        component: BlockTasks,
        popout: false,
    },
    MasonryEntry {
        component: BlockNotifications,
        popout: false,
    },
    MasonryEntry {
        component: BlockPlayer,
        popout: false,
    },
    MasonryEntry {
        component: BlockCommand,
        popout: true,
    },
    MasonryEntry {
        component: BlockComposer,
        popout: false,
    },
    MasonryEntry {
        component: BlockPricing,
        popout: false,
    },
    MasonryEntry {
        component: BlockFilters,
        popout: false,
    },
    MasonryEntry {
        component: BlockColorPalette,
        popout: true,
    },
    MasonryEntry {
        component: BlockTabs,
        popout: false,
    },
    MasonryEntry {
        component: BlockSchedule,
        popout: false,
    },
];

#[component]
pub(crate) fn MasonryCard(component: fn() -> Element, #[props(default)] popout: bool) -> Element {
    let Comp = component;
    let class = if popout {
        "dx-widget-card dx-widget-card-popout"
    } else {
        "dx-widget-card"
    };
    rsx! {
        div { class,
            Comp {}
        }
    }
}

#[component]
fn BlockSignIn() -> Element {
    let mut status = use_signal(|| None::<&'static str>);
    rsx! {
        div { style: "display: grid; gap: 0.3rem; margin-bottom: 1.1rem;",
            h3 { style: "margin: 0; font-size: 1.05rem; font-weight: 660; color: var(--secondary-color-3);", "Welcome back" }
            p { style: "margin: 0; color: var(--secondary-color-5); font-size: 0.85rem;", "Sign in to your workspace." }
        }
        div { style: "display: grid; gap: 0.75rem; margin-bottom: 1rem;",
            div { style: "display: grid; gap: 0.35rem;",
                Label { html_for: "blk-signin-email", "Email" }
                Input { id: "blk-signin-email", r#type: "email", placeholder: "you@example.com" }
            }
            div { style: "display: grid; gap: 0.35rem;",
                div { style: "display: flex; align-items: center;",
                    Label { html_for: "blk-signin-pw", "Password" }
                    span { style: "margin-left: auto; font-size: 0.78rem; color: var(--secondary-color-5); text-decoration: underline; text-underline-offset: 3px;",
                        "Forgot?"
                    }
                }
                Input { id: "blk-signin-pw", r#type: "password", placeholder: "••••••••" }
            }
        }
        div { style: "display: grid; gap: 0.5rem;",
            Button {
                style: "width: 100%;",
                onclick: move |_| status.set(Some("Signed in to workspace")),
                "Sign in"
            }
            Button {
                variant: ButtonVariant::Outline,
                style: "width: 100%;",
                onclick: move |_| status.set(Some("Google OAuth ready")),
                "Continue with Google"
            }
            if let Some(msg) = status() {
                span { style: "font-size: 0.78rem; color: var(--dx-accent); text-align: center;", "{msg}" }
            }
        }
    }
}

#[component]
fn BlockProfile() -> Element {
    let mut following = use_signal(|| false);
    rsx! {
        div { style: "display: flex; align-items: center; gap: 0.75rem;",
            ImageAvatar {
                size: AvatarImageSize::Medium,
                src: "https://avatar.vercel.sh/avery-lin",
                alt: "Avery Lin",
                aria_label: "Avatar",
                "AL"
            }
            div { style: "flex: 1; display: grid; gap: 0.1rem; min-width: 0;",
                div { style: "display: flex; align-items: center; gap: 0.4rem;",
                    span { style: "font-weight: 600; color: var(--secondary-color-3);", "Avery Lin" }
                    Badge {
                        variant: BadgeVariant::Secondary,
                        style: "padding: 0.15rem 0.3rem; background-color: var(--dx-accent); color: var(--dx-accent-fg);",
                        VerifiedIcon {}
                    }
                }
                span { style: "color: var(--secondary-color-5); font-size: 0.85rem;", "@averylin" }
            }
            Button {
                variant: if following() { ButtonVariant::Primary } else { ButtonVariant::Outline },
                onclick: move |_| {
                    let next = !following();
                    following.set(next);
                },
                if following() { "Following" } else { "Follow" }
            }
        }
        p { style: "margin: 1.1rem 0 0; color: var(--secondary-color-5); font-size: 0.9rem; line-height: 1.55;",
            "Building UI primitives that ship to web, desktop, and mobile. Mostly Rust, mostly weekends."
        }
        div { style: "display: flex; gap: 0.35rem; margin-top: 0.85rem; flex-wrap: wrap;",
            Badge { variant: BadgeVariant::Outline, "Rust" }
            Badge { variant: BadgeVariant::Outline, "WebAssembly" }
            Badge { variant: BadgeVariant::Outline, "UI" }
        }
    }
}

#[component]
fn BlockStats() -> Element {
    rsx! {
        div { style: "display: grid; gap: 0.45rem;",
            p { style: "margin: 0; color: var(--secondary-color-5); font-size: 0.74rem; text-transform: uppercase; letter-spacing: 0.1em; font-weight: 600;",
                "Active users · 30d"
            }
            div { style: "display: flex; align-items: baseline; gap: 0.6rem;",
                span { style: "font-size: 2rem; font-weight: 720; color: var(--secondary-color-3); line-height: 1.1;",
                    "24,815"
                }
                Badge {
                    variant: BadgeVariant::Success,
                    surface: BadgeStyle::Soft,
                    "+12.4%"
                }
            }
        }
        div { style: "margin-top: 1rem;",
            Progress {
                value: 68.0,
                aria_label: "Toward Q2 target",
                style: "width: 100%;",
            }
        }
        p { style: "margin: 0.65rem 0 0; color: var(--secondary-color-5); font-size: 0.82rem;",
            "On track for the 36k Q2 target."
        }
    }
}

#[component]
fn BlockNotifications() -> Element {
    rsx! {
        div { style: "display: grid; gap: 0.3rem; margin-bottom: 1rem;",
            h3 { style: "margin: 0; font-size: 1rem; font-weight: 660; color: var(--secondary-color-3);", "Notifications" }
            p { style: "margin: 0; color: var(--secondary-color-5); font-size: 0.85rem;", "Pick what we ping you about." }
        }
        div { style: "display: grid; gap: 0.95rem;",
            NotificationRow { id: "blk-notif-comments", name: "Comments", description: "Replies on your posts", default_on: true }
            NotificationRow { id: "blk-notif-mentions", name: "Mentions", description: "When someone @'s you", default_on: true }
            NotificationRow { id: "blk-notif-weekly", name: "Weekly digest", description: "A Monday morning recap", default_on: false }
            NotificationRow { id: "blk-notif-updates", name: "Product updates", description: "New features and releases", default_on: false }
        }
    }
}

#[component]
fn NotificationRow(id: String, name: String, description: String, default_on: bool) -> Element {
    let mut checked = use_signal(|| default_on);
    rsx! {
        div { style: "display: flex; align-items: center; gap: 0.75rem;",
            div { style: "flex: 1; display: grid; gap: 0.1rem; min-width: 0;",
                span { style: "font-weight: 540; font-size: 0.92rem; color: var(--secondary-color-3);", "{name}" }
                span { style: "color: var(--secondary-color-5); font-size: 0.8rem;", "{description}" }
            }
            Switch {
                id: "{id}",
                checked: checked(),
                aria_label: "{name}",
                on_checked_change: move |v| checked.set(v),
            }
        }
    }
}

#[component]
fn BlockPlayer() -> Element {
    const TRACKS: &[(&str, &str, f64)] = &[
        ("Midnight City", "M83 · Hurry Up, We're Dreaming", 212.0),
        ("Wait", "M83 · Hurry Up, We're Dreaming", 343.0),
        ("Intro", "M83 · feat. Zola Jesus", 262.0),
    ];
    const TRACK_DURATION_SECONDS: f64 = 212.0;
    const TRACK_START_SECONDS: f64 = 84.0;

    let mut track_idx = use_signal(|| 0usize);
    let mut playing = use_signal(|| true);
    let mut progress_seconds = use_signal(|| Some(TRACK_START_SECONDS));
    let (track_title, track_subtitle, track_duration) = TRACKS[track_idx() % TRACKS.len()];
    let current_time = use_memo(move || format_track_time(progress_seconds().unwrap_or(0.0)));
    let duration_time = format_track_time(track_duration);

    use_future(move || async move {
        let mut last_tick = None;

        loop {
            dioxus_timers::sleep(Duration::from_millis(100)).await;
            let now = Instant::now();
            let elapsed_seconds = last_tick
                .replace(now)
                .map(|last| now.duration_since(last).as_secs_f64().min(0.25))
                .unwrap_or(0.0);

            if !playing() {
                continue;
            }

            let current = progress_seconds().unwrap_or(0.0);
            let next = if current >= TRACK_DURATION_SECONDS {
                0.0
            } else {
                (current + elapsed_seconds).min(TRACK_DURATION_SECONDS)
            };
            progress_seconds.set(Some(next));
        }
    });

    rsx! {
        div { style: "display: flex; gap: 0.85rem; align-items: center;",
            img {
                src: "https://avatar.vercel.sh/midnight-city",
                alt: "Midnight City album art",
                width: "64",
                height: "64",
                style: "width: 64px; height: 64px; border-radius: 0.45rem; object-fit: cover; flex-shrink: 0; box-shadow: 0 6px 18px -8px rgba(0,0,0,0.35);",
            }
            div { style: "flex: 1; min-width: 0;",
                p { style: "margin: 0; font-weight: 600; color: var(--secondary-color-3); overflow: hidden; text-overflow: ellipsis; white-space: nowrap;",
                    "{track_title}"
                }
                p { style: "margin: 0.15rem 0 0; color: var(--secondary-color-5); font-size: 0.85rem; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;",
                    "{track_subtitle}"
                }
            }
        }
        div { style: "margin-top: 1.1rem;",
            Slider {
                horizontal: true,
                min: 0.0,
                max: TRACK_DURATION_SECONDS,
                step: 1.0,
                value: progress_seconds,
                on_value_change: move |value| progress_seconds.set(Some(value)),
                label: "Track progress",
            }
            div { style: "display: flex; justify-content: space-between; margin-top: 0.45rem; color: var(--secondary-color-5); font-size: 0.78rem;",
                span { "{current_time}" }
                span { "{duration_time}" }
            }
        }
        div { style: "display: flex; align-items: center; justify-content: center; gap: 0.5rem; margin-top: 0.6rem;",
            Button {
                variant: ButtonVariant::Ghost,
                aria_label: "Previous",
                onclick: move |_| {
                    let next = (track_idx() + TRACKS.len() - 1) % TRACKS.len();
                    track_idx.set(next);
                    progress_seconds.set(Some(0.0));
                },
                SkipBack { size: "18", fill: "currentColor", stroke_width: "1.5" }
            }
            Button {
                aria_label: "Play or pause",
                onclick: move |_| { let v = !playing(); playing.set(v); },
                if playing() {
                    Pause { size: "18", fill: "currentColor", stroke_width: "1.5" }
                } else {
                    Play { size: "18", fill: "currentColor", stroke_width: "1.5" }
                }
            }
            Button {
                variant: ButtonVariant::Ghost,
                aria_label: "Next",
                onclick: move |_| {
                    let next = (track_idx() + 1) % TRACKS.len();
                    track_idx.set(next);
                    progress_seconds.set(Some(0.0));
                },
                SkipForward { size: "18", fill: "currentColor", stroke_width: "1.5" }
            }
        }
    }
}

fn format_track_time(seconds: f64) -> String {
    let seconds = if seconds.is_finite() { seconds } else { 0.0 };
    let seconds = seconds.max(0.0).floor() as u64;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

#[component]
fn BlockPricing() -> Element {
    let mut started = use_signal(|| false);
    rsx! {
        div { style: "display: flex; align-items: center; gap: 0.5rem; margin-bottom: 0.6rem;",
            h3 { style: "margin: 0; font-size: 1rem; font-weight: 660; color: var(--secondary-color-3);", "Team" }
            Badge { variant: BadgeVariant::Secondary, "Most popular" }
        }
        div { style: "display: flex; align-items: baseline; gap: 0.3rem; margin-bottom: 0.55rem;",
            span { style: "font-size: 2.4rem; font-weight: 720; color: var(--secondary-color-3); line-height: 1;", "$12" }
            span { style: "color: var(--secondary-color-5);", "/ seat / mo" }
        }
        p { style: "margin: 0 0 1rem; color: var(--secondary-color-5); font-size: 0.86rem; line-height: 1.55;",
            "Everything in Pro, plus shared workspaces and audit logs."
        }
        ul { style: "list-style: none; padding: 0; margin: 0 0 1rem; display: grid; gap: 0.55rem; color: var(--secondary-color-4); font-size: 0.88rem;",
            for feature in ["Unlimited projects", "Role-based access", "SSO + SAML", "Priority support"] {
                li { style: "display: flex; align-items: center; gap: 0.55rem;",
                    svg {
                        width: "16",
                        height: "16",
                        view_box: "0 0 24 24",
                        fill: "none",
                        stroke: "var(--highlight-color-tertiary)",
                        stroke_width: "2.5",
                        "aria-hidden": "true",
                        polyline { points: "20 6 9 17 4 12" }
                    }
                    "{feature}"
                }
            }
        }
        Button {
            style: "width: 100%;",
            onclick: move |_| started.set(true),
            if started() { "14-day trial active ✓" } else { "Start free trial" }
        }
    }
}

#[component]
fn BlockFilters() -> Element {
    let mut applied = use_signal(|| 0u32);
    rsx! {
        div { style: "display: grid; gap: 0.3rem; margin-bottom: 1rem;",
            h3 { style: "margin: 0; font-size: 1rem; font-weight: 660; color: var(--secondary-color-3);", "Filter results" }
            p { style: "margin: 0; color: var(--secondary-color-5); font-size: 0.85rem;", "Narrow down what's shown below." }
        }
        div { style: "display: grid; gap: 1.1rem;",
            div { style: "display: grid; gap: 0.45rem;",
                span { style: "color: var(--secondary-color-5); font-size: 0.78rem; font-weight: 600; text-transform: uppercase; letter-spacing: 0.08em;",
                    "Status"
                }
                RadioGroup { default_value: "active".to_string(),
                    RadioItem { value: "active".to_string(), index: 0usize, "Active" }
                    RadioItem { value: "draft".to_string(), index: 1usize, "Drafts" }
                    RadioItem { value: "archived".to_string(), index: 2usize, "Archived" }
                }
            }
            div { style: "display: grid; gap: 0.45rem;",
                span { style: "color: var(--secondary-color-5); font-size: 0.78rem; font-weight: 600; text-transform: uppercase; letter-spacing: 0.08em;",
                    "Tags"
                }
                div { style: "display: grid; gap: 0.4rem;",
                    for tag in [("ft-design", "Design", true), ("ft-eng", "Engineering", false), ("ft-research", "Research", false)] {
                        div { style: "display: flex; align-items: center; gap: 0.55rem;",
                            Checkbox {
                                id: tag.0,
                                name: tag.0,
                                default_checked: if tag.2 { dioxus_primitives::Checkbox::CheckboxState::Checked } else { dioxus_primitives::Checkbox::CheckboxState::Unchecked },
                                aria_label: tag.1,
                            }
                            Label { html_for: tag.0, "{tag.1}" }
                        }
                    }
                }
            }
            Button {
                style: "width: 100%; margin-top: 0.2rem;",
                onclick: move |_| applied += 1,
                if applied() == 0 { "Apply filters" } else { "Filters applied ({applied})" }
            }
        }
    }
}

#[component]
fn BlockColorPalette() -> Element {
    use dioxus_primitives::ColorPicker::Color;
    use palette::{encoding, Hsv, IntoColor};

    let mut color = use_signal(|| -> Hsv<encoding::Srgb, f64> {
        Color::new(124, 58, 237).into_format::<f64>().into_color()
    });

    rsx! {
        div { style: "display: grid; gap: 0.3rem; margin-bottom: 1.1rem;",
            h3 { style: "margin: 0; font-size: 1rem; font-weight: 660; color: var(--secondary-color-3);", "Theme accent" }
            p { style: "margin: 0; color: var(--secondary-color-5); font-size: 0.85rem;", "Tune the accent that shows up across the workspace." }
        }
        ColorPicker {
            label: "Theme accent color",
            color: color(),
            on_color_change: move |c| color.set(c),
        }
    }
}

#[component]
fn BlockTabs() -> Element {
    let members: &[(&str, &str, &str, &str)] = &[
        ("Avery Lin", "Eng lead", "online", "AL"),
        ("Casey Park", "Design", "away", "CP"),
        ("Robin Hayes", "PM", "offline", "RH"),
    ];
    let activity: &[(&str, &str, &str)] = &[
        ("Casey", "shipped v2.4.1", "12m ago"),
        ("Avery", "opened PR #482", "1h ago"),
        ("Robin", "moved 4 tasks", "3h ago"),
    ];
    rsx! {
        div { style: "display: grid; gap: 0.3rem; margin-bottom: 1.1rem;",
            h3 { style: "margin: 0; font-size: 1rem; font-weight: 660; color: var(--secondary-color-3);", "Workspace" }
            p { style: "margin: 0; color: var(--secondary-color-5); font-size: 0.85rem;", "Team activity at a glance." }
        }
        Tabs {
            default_value: "members".to_string(),
            horizontal: true,
            width: "100%",
            TabList {
                TabTrigger { value: "members".to_string(), index: 0usize, "Members" }
                TabTrigger { value: "activity".to_string(), index: 1usize, "Activity" }
                TabTrigger { value: "files".to_string(), index: 2usize, "Files" }
            }
            TabContent { index: 0usize, value: "members".to_string(),
                div { style: "display: grid; gap: 0.85rem;",
                    for member in members.iter() {
                        div { style: "display: flex; align-items: center; gap: 0.7rem;",
                            ImageAvatar {
                                size: AvatarImageSize::Small,
                                src: "https://avatar.vercel.sh/{member.0}",
                                alt: "{member.0}",
                                aria_label: "{member.0}",
                                "{member.3}"
                            }
                            div { style: "flex: 1; min-width: 0;",
                                div { style: "font-weight: 540; color: var(--secondary-color-3); font-size: 0.9rem;", "{member.0}" }
                                div { style: "color: var(--secondary-color-5); font-size: 0.78rem;", "{member.1}" }
                            }
                            span {
                                style: match member.2 {
                                    "online" => "width: 0.55rem; height: 0.55rem; border-radius: 999px; background-color: rgb(34,197,94);",
                                    "away" => "width: 0.55rem; height: 0.55rem; border-radius: 999px; background-color: rgb(234,179,8);",
                                    _ => "width: 0.55rem; height: 0.55rem; border-radius: 999px; background-color: var(--primary-color-6);",
                                },
                            }
                        }
                    }
                }
            }
            TabContent { index: 1usize, value: "activity".to_string(),
                div { style: "display: grid; gap: 0.85rem;",
                    for entry in activity.iter() {
                        div { style: "display: flex; align-items: baseline; gap: 0.45rem; font-size: 0.88rem;",
                            span { style: "font-weight: 600; color: var(--secondary-color-3);", "{entry.0}" }
                            span { style: "color: var(--secondary-color-5);", "{entry.1}" }
                            span { style: "margin-left: auto; color: var(--secondary-color-5); font-size: 0.78rem; white-space: nowrap;", "{entry.2}" }
                        }
                    }
                }
            }
            TabContent { index: 2usize, value: "files".to_string(),
                div { style: "display: grid; gap: 0.6rem; color: var(--secondary-color-4); font-size: 0.88rem;",
                    div { style: "display: flex; align-items: center; gap: 0.5rem;",
                        span { style: "font-family: monospace; color: var(--secondary-color-5);", "/" }
                        span { "Roadmap Q2.md" }
                        Badge { variant: BadgeVariant::Outline, style: "margin-left: auto;", "Draft" }
                    }
                    div { style: "display: flex; align-items: center; gap: 0.5rem;",
                        span { style: "font-family: monospace; color: var(--secondary-color-5);", "/" }
                        span { "Brand guidelines.pdf" }
                    }
                    div { style: "display: flex; align-items: center; gap: 0.5rem;",
                        span { style: "font-family: monospace; color: var(--secondary-color-5);", "/" }
                        span { "Onboarding deck.key" }
                    }
                }
            }
        }
    }
}

#[component]
fn BlockSchedule() -> Element {
    rsx! {
        div { style: "display: flex; align-items: center; gap: 0.6rem; margin-bottom: 0.85rem;",
            div { style: "flex: 1;",
                h3 { style: "margin: 0; font-size: 1rem; font-weight: 660; color: var(--secondary-color-3);", "Schedule" }
                p { style: "margin: 0; color: var(--secondary-color-5); font-size: 0.85rem;", "Pick a day for the standup." }
            }
            Badge { variant: BadgeVariant::Outline, "May 2026" }
        }
        div { style: "display: grid; justify-items: center;",
            components::calendar::variants::main::Demo {}
        }
    }
}

#[component]
fn BlockCommand() -> Element {
    let mut query = use_signal(String::new);
    let workspaces: &[(&str, &str)] = &[
        ("acme", "Acme Inc."),
        ("orbit", "Orbit Studio"),
        ("nimbus", "Nimbus Labs"),
        ("strata", "Strata Health"),
        ("vela", "Vela Robotics"),
        ("riverstone", "Riverstone Capital"),
    ];
    rsx! {
        div { style: "display: grid; gap: 0.3rem; margin-bottom: 1rem;",
            h3 { style: "margin: 0; font-size: 1rem; font-weight: 660; color: var(--secondary-color-3);", "Switch workspace" }
            p { style: "margin: 0; color: var(--secondary-color-5); font-size: 0.85rem;", "Jump between projects your team owns." }
        }
        Combobox::<String> {
            query: Some(query()),
            on_query_change: move |next| query.set(next),
            placeholder: "Search workspaces...",
            aria_label: "Switch workspace",
            list_aria_label: "Workspaces",
            ComboboxEmpty { "No workspaces match." }
            for (i , (value , label)) in workspaces.iter().enumerate() {
                ComboboxOption::<String> {
                    index: i,
                    value: value.to_string(),
                    text_value: label.to_string(),
                    "{label}"
                }
            }
        }
    }
}

#[component]
fn BlockInbox() -> Element {
    let messages: &[(&str, &str, &str)] = &[
        ("Sarah Chen", "Left 3 comments on the auth flow", "2m"),
        ("Marcus Wright", "Roadmap sync notes attached", "1h"),
        ("Lena Park", "Refactored the sidebar layout", "4h"),
    ];
    rsx! {
        div { style: "display: flex; align-items: center; gap: 0.55rem; margin-bottom: 0.85rem;",
            div { style: "flex: 1;",
                h3 { style: "margin: 0; font-size: 1rem; font-weight: 660; color: var(--secondary-color-3);", "Inbox" }
                p { style: "margin: 0; color: var(--secondary-color-5); font-size: 0.85rem;", "3 new conversations." }
            }
            Badge { variant: BadgeVariant::Secondary, "3" }
        }
        div { style: "display: grid; gap: 0.5rem;",
            for (sender , preview , time) in messages.iter() {
                Item { variant: ItemVariant::Outline,
                    ItemMedia { variant: ItemMediaVariant::Icon,
                        ImageAvatar {
                            size: AvatarImageSize::Small,
                            src: "https://avatar.vercel.sh/{sender}",
                            alt: "{sender}",
                            aria_label: "{sender}",
                            "{sender.chars().next().unwrap_or('?')}"
                        }
                    }
                    ItemContent {
                        ItemTitle { "{sender}" }
                        ItemDescription { "{preview}" }
                    }
                    ItemContent { flex: "none",
                        ItemDescription { "{time}" }
                    }
                }
            }
        }
    }
}

#[component]
fn BlockTasks() -> Element {
    let tasks: &[(&str, &str, &str, &str)] = &[
        ("LNC-128", "Ship Q2 product roadmap", "Today", "AL"),
        ("LNC-142", "Redesign onboarding flow", "Apr 24", "CP"),
        ("LNC-147", "Audit payment webhook logs", "Apr 29", "RH"),
        ("LNC-151", "Draft changelog for v2.4", "May 02", "AL"),
    ];
    let items: Vec<Element> = tasks
        .iter()
        .map(|t| {
            rsx! {
                div { key: "{t.0}", style: "display: flex; align-items: center; gap: 0.75rem; min-width: 0;",
                    div { style: "flex: 1; min-width: 0; display: grid; gap: 0.2rem;",
                        div { style: "color: var(--secondary-color-3); font-size: 0.9rem; font-weight: 540; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;",
                            "{t.1}"
                        }
                        div { style: "display: flex; align-items: center; gap: 0.45rem; color: var(--secondary-color-5); font-size: 0.78rem;",
                            span { style: "font-family: monospace;", "{t.0}" }
                            span { style: "width: 3px; height: 3px; border-radius: 999px; background-color: var(--primary-color-7);" }
                            span { "{t.2}" }
                        }
                    }
                    ImageAvatar {
                        size: AvatarImageSize::Small,
                        src: "https://avatar.vercel.sh/{t.3}",
                        alt: "{t.3}",
                        aria_label: "Assignee {t.3}",
                        "{t.3}"
                    }
                }
            }
        })
        .collect();

    rsx! {
        div { style: "display: flex; align-items: center; gap: 0.55rem; margin-bottom: 1.1rem;",
            div { style: "flex: 1;",
                h3 { style: "margin: 0; font-size: 1rem; font-weight: 660; color: var(--secondary-color-3);", "Launch priorities" }
                p { style: "margin: 0; color: var(--secondary-color-5); font-size: 0.85rem;", "Drag to reorder — top is highest priority." }
            }
            Badge { variant: BadgeVariant::Outline, "4 active" }
        }
        DragAndDropList { items }
    }
}

#[component]
fn BlockComposer() -> Element {
    let mut composer_status = use_signal(|| None::<&'static str>);
    let mut draft = use_signal(|| {
        "Big thanks to the team for landing the new roadmap view — looks great!".to_string()
    });
    rsx! {
        div { style: "display: flex; align-items: center; gap: 0.65rem; margin-bottom: 1rem;",
            ImageAvatar {
                size: AvatarImageSize::Small,
                src: "https://avatar.vercel.sh/avery-lin",
                alt: "Avery Lin",
                aria_label: "Avery Lin",
                "AL"
            }
            div { style: "flex: 1; display: grid; gap: 0.1rem;",
                span { style: "font-weight: 600; color: var(--secondary-color-3); font-size: 0.9rem;", "Reply to roadmap thread" }
                span { style: "color: var(--secondary-color-5); font-size: 0.78rem;", "Posting as @averylin · #product" }
            }
        }
        Textarea {
            variant: TextareaVariant::Default,
            value: draft,
            oninput: move |e: FormEvent| draft.set(e.value()),
            placeholder: "Share an update…",
            style: "width: 100%; min-height: 5.5rem; resize: vertical;",
        }
        div { style: "display: flex; align-items: center; gap: 0.55rem; margin-top: 0.85rem;",
            ToggleGroup { horizontal: true, allow_multiple_pressed: true, aria_label: "Text formatting",
                ToggleItem { index: 0usize, aria_label: "Bold",
                    b { "B" }
                }
                ToggleItem { index: 1usize, aria_label: "Italic",
                    i { "I" }
                }
                ToggleItem { index: 2usize, aria_label: "Underline",
                    u { "U" }
                }
            }
            div { style: "margin-left: auto; display: flex; gap: 0.45rem; align-items: center;",
                if let Some(msg) = composer_status() {
                    span { style: "font-size: 0.75rem; color: var(--dx-accent);", "{msg}" }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| composer_status.set(Some("Saved")),
                    "Save draft"
                }
                Button {
                    onclick: move |_| {
                        draft.set(String::new());
                        composer_status.set(Some("Posted"));
                    },
                    "Post"
                }
            }
        }
    }
}
