Questionnaire guides users through single-select and multi-select clarifying steps with progress tracking and answer submission.

## Component Structure

```rust
Questionnaire {
    total_steps: 2usize,
    QuestionnaireHeader {
        QuestionnaireTitle { "Setup" }
        QuestionnaireProgress {}
    }
    QuestionnaireStep {
        index: 0,
        question_id: "target".to_string(),
        QuestionnaireQuestion { "Choose platform" }
        QuestionnaireOption { value: "web".to_string(), "Web" }
    }
    QuestionnaireNavigation {
        QuestionnairePrev {}
        QuestionnaireNext {}
        QuestionnaireSubmit {}
    }
}
```
