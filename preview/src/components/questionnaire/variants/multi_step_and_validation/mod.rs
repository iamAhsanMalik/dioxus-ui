use dioxus::prelude::*;
use dioxus_components::questionnaire::QuestionnaireAnswers;
use dioxus_components::Questionnaire;

#[component]
pub fn Demo() -> Element {
    let mut active_step = use_signal(|| 0usize);
    let mut answers = use_signal(QuestionnaireAnswers::new);
    let mut submitted = use_signal(|| None::<String>);

    let format_answers = |map: &QuestionnaireAnswers| -> String {
        if map.is_empty() {
            return "None selected yet".to_string();
        }
        map.iter()
            .map(|(k, v)| format!("{k}: [{}]", v.join(", ")))
            .collect::<Vec<_>>()
            .join(" | ")
    };

    rsx! {
        div {
            id: "w3-questionnaire-container",
            class: "flex w-full max-w-lg flex-col gap-3 rounded-xl border border-border bg-surface-subtle p-5",

            Questionnaire::Root {
                aria_label: "Project onboarding questionnaire".to_string(),
                total_steps: 3usize,
                active_step: Some(active_step()),
                on_step_change: move |next| active_step.set(next),
                answers: Some(answers()),
                on_answers_change: move |next| answers.set(next),
                on_submit: move |final_answers: QuestionnaireAnswers| {
                    let summary = format_answers(&final_answers);
                    submitted.set(Some(summary));
                },
                Questionnaire::Header {
                    Questionnaire::Title { "Deployment Readiness" }
                    Questionnaire::Progress {}
                }
                Questionnaire::Description {
                    "Steps 1 and 2 are required before advancing. Step 3 is optional."
                }
                Questionnaire::Step {
                    index: 0,
                    question_id: "region".to_string(),
                    required: true,
                    Questionnaire::Question { "1. Primary hosting region (required)" }
                    Questionnaire::Option { value: "ap-southeast".to_string(), "Asia-Pacific (Singapore)" }
                    Questionnaire::Option { value: "eu-central".to_string(), "Europe (Frankfurt)" }
                    Questionnaire::Option { value: "us-east".to_string(), "US East (Virginia)" }
                }
                Questionnaire::Step {
                    index: 1,
                    question_id: "services".to_string(),
                    multi_select: true,
                    required: true,
                    Questionnaire::Question { "2. Select add-on services (required, multi-select)" }
                    Questionnaire::Option { value: "edge-cache".to_string(), "Edge Cache" }
                    Questionnaire::Option { value: "audit-log".to_string(), "Audit Logs" }
                    Questionnaire::Option { value: "sso".to_string(), "Enterprise SSO" }
                    Questionnaire::Option {
                        value: "legacy-vpn".to_string(),
                        disabled: true,
                        "Legacy VPN (Unavailable)"
                    }
                }
                Questionnaire::Step {
                    index: 2,
                    question_id: "schedule".to_string(),
                    required: false,
                    Questionnaire::Question { "3. Preferred maintenance window (optional)" }
                    Questionnaire::Option { value: "weeknights".to_string(), "Weeknights (02:00 UTC)" }
                    Questionnaire::Option { value: "weekends".to_string(), "Weekends (04:00 UTC)" }
                }
                Questionnaire::Navigation {
                    Questionnaire::Prev { "Back" }
                    Questionnaire::Next { "Next Step" }
                    Questionnaire::Submit { "Complete Setup" }
                }
            }

            div { class: "flex items-center justify-between gap-2 rounded-lg border border-border bg-surface px-3 py-2 text-xs text-foreground-muted",
                span {
                    id: "w3-questionnaire-live-summary",
                    "Step {active_step() + 1}/3 — {format_answers(&answers())}"
                }
                button {
                    id: "w3-questionnaire-reset",
                    r#type: "button",
                    class: "shrink-0 rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                    onclick: move |_| {
                        active_step.set(0);
                        answers.set(QuestionnaireAnswers::new());
                        submitted.set(None);
                    },
                    "Reset"
                }
            }

            if let Some(result) = submitted() {
                p {
                    id: "w3-questionnaire-result",
                    role: "status",
                    class: "m-0 rounded-lg border border-border bg-surface px-3 py-2 text-xs font-medium text-foreground",
                    "Submitted: {result}"
                }
            }
        }
    }
}
