//! Headless code/text diff viewer primitive (`Diff::Root`, `Header`, `Title`, `Stats`,
//! `ModeToggle`, `Body`) with pure-Rust LCS line diffing and Unified/Split modes.

use crate::{data_flag, use_controlled};
use dioxus_core::prelude::*;

/// Display mode for [`Body`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DiffMode {
    /// Single-column unified diff (`+` / `-` lines interleaved).
    #[default]
    Unified,
    /// Two-column side-by-side comparison.
    Split,
}

impl DiffMode {
    /// Returns the `data-mode` attribute string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Unified => "unified",
            Self::Split => "split",
        }
    }
}

/// Classification of a single computed diff line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffLineKind {
    /// Unchanged context line.
    Context,
    /// Line present only in the modified text.
    Added,
    /// Line present only in the original text.
    Removed,
}

impl DiffLineKind {
    /// Returns the `data-kind` attribute string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Context => "context",
            Self::Added => "added",
            Self::Removed => "removed",
        }
    }

    /// Returns the classic diff prefix character (`' '`, `'+'`, `'-'`).
    pub fn prefix(&self) -> char {
        match self {
            Self::Context => ' ',
            Self::Added => '+',
            Self::Removed => '-',
        }
    }

    /// Returns a screen-reader label prefix for added and removed lines.
    pub fn aria_prefix(&self) -> Option<&'static str> {
        match self {
            Self::Context => None,
            Self::Added => Some("Added line"),
            Self::Removed => Some("Removed line"),
        }
    }
}

/// A single computed line entry in a diff.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffLine {
    /// Change classification.
    pub kind: DiffLineKind,
    /// One-based line number in the original text, if applicable.
    pub old_line: Option<usize>,
    /// One-based line number in the modified text, if applicable.
    pub new_line: Option<usize>,
    /// Line text content.
    pub text: String,
}

const MAX_LCS_CELLS: usize = 250_000;

/// Computes a pure-Rust LCS line diff between `original` and `modified`.
/// Falls back to a linear line-by-line diff when `m * n > 250_000` to avoid OOM.
pub fn compute_line_diff(original: &str, modified: &str) -> Vec<DiffLine> {
    let a: Vec<&str> = original.lines().collect();
    let b: Vec<&str> = modified.lines().collect();
    let m = a.len();
    let n = b.len();

    if m.saturating_mul(n) > MAX_LCS_CELLS {
        let mut out = Vec::with_capacity(m.max(n));
        let min_len = m.min(n);
        for idx in 0..min_len {
            if a[idx] == b[idx] {
                out.push(DiffLine {
                    kind: DiffLineKind::Context,
                    old_line: Some(idx + 1),
                    new_line: Some(idx + 1),
                    text: a[idx].to_string(),
                });
            } else {
                out.push(DiffLine {
                    kind: DiffLineKind::Removed,
                    old_line: Some(idx + 1),
                    new_line: None,
                    text: a[idx].to_string(),
                });
                out.push(DiffLine {
                    kind: DiffLineKind::Added,
                    old_line: None,
                    new_line: Some(idx + 1),
                    text: b[idx].to_string(),
                });
            }
        }
        for (idx, line) in a.iter().enumerate().skip(min_len) {
            out.push(DiffLine {
                kind: DiffLineKind::Removed,
                old_line: Some(idx + 1),
                new_line: None,
                text: (*line).to_string(),
            });
        }
        for (idx, line) in b.iter().enumerate().skip(min_len) {
            out.push(DiffLine {
                kind: DiffLineKind::Added,
                old_line: None,
                new_line: Some(idx + 1),
                text: (*line).to_string(),
            });
        }
        return out;
    }

    let mut dp = vec![vec![0usize; n + 1]; m + 1];
    for i in (0..m).rev() {
        for j in (0..n).rev() {
            dp[i][j] = if a[i] == b[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }

    let mut out = Vec::with_capacity(m + n);
    let (mut i, mut j) = (0usize, 0usize);
    while i < m && j < n {
        if a[i] == b[j] {
            out.push(DiffLine {
                kind: DiffLineKind::Context,
                old_line: Some(i + 1),
                new_line: Some(j + 1),
                text: a[i].to_string(),
            });
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            out.push(DiffLine {
                kind: DiffLineKind::Removed,
                old_line: Some(i + 1),
                new_line: None,
                text: a[i].to_string(),
            });
            i += 1;
        } else {
            out.push(DiffLine {
                kind: DiffLineKind::Added,
                old_line: None,
                new_line: Some(j + 1),
                text: b[j].to_string(),
            });
            j += 1;
        }
    }
    while i < m {
        out.push(DiffLine {
            kind: DiffLineKind::Removed,
            old_line: Some(i + 1),
            new_line: None,
            text: a[i].to_string(),
        });
        i += 1;
    }
    while j < n {
        out.push(DiffLine {
            kind: DiffLineKind::Added,
            old_line: None,
            new_line: Some(j + 1),
            text: b[j].to_string(),
        });
        j += 1;
    }
    out
}

#[derive(Clone, Copy)]
struct DiffContext {
    lines: Memo<Vec<DiffLine>>,
    mode: Memo<DiffMode>,
    set_mode: Callback<DiffMode>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Original (left/before) text.
    pub original: ReadSignal<String>,

    /// Modified (right/after) text.
    pub modified: ReadSignal<String>,

    /// Controlled display mode (`Unified` or `Split`).
    #[props(default)]
    pub mode: ReadSignal<Option<DiffMode>>,

    /// Initial display mode when uncontrolled.
    #[props(default)]
    pub default_mode: DiffMode,

    /// Callback invoked when the display mode changes.
    #[props(default)]
    pub on_mode_change: Callback<DiffMode>,

    /// Accessible label for the diff region.
    #[props(default = "Code diff".to_string())]
    pub aria_label: String,

    /// Additional HTML attributes applied to the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Diff subcomponents (`Header`, `Title`, `Stats`, `ModeToggle`, `Body`).
    pub children: Element,
}

/// Root diff container computing and sharing line diffs across parts.
///
/// # Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Diff;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Diff::Root {
///             original: "let x = 1;\nlet y = 2;".to_string(),
///             modified: "let x = 1;\nlet y = 3;".to_string(),
///             Diff::Header {
///                 Diff::Title { "main.rs" }
///                 Diff::Stats {}
///                 Diff::ModeToggle {}
///             }
///             Diff::Body {}
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let (mode, set_mode) = use_controlled(props.mode, props.default_mode, props.on_mode_change);
    let lines = use_memo(move || compute_line_diff(&(props.original)(), &(props.modified)()));

    use_context_provider(|| DiffContext {
        lines,
        mode,
        set_mode,
    });

    rsx! {
        div {
            role: "region",
            aria_label: "{props.aria_label}",
            "data-diff-root": "",
            "data-mode": mode().as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Header`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderProps {
    /// Additional HTML attributes applied to the header bar.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Header subcomponents (`Title`, `Stats`, `ModeToggle`).
    pub children: Element,
}

/// Header toolbar above [`Body`].
#[component]
pub fn Header(props: HeaderProps) -> Element {
    rsx! {
        div {
            "data-diff-header": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Title`].
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// Additional HTML attributes applied to the title element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// File path or comparison title.
    pub children: Element,
}

/// File path or heading label inside [`Header`].
#[component]
pub fn Title(props: TitleProps) -> Element {
    rsx! {
        span {
            "data-diff-title": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Stats`].
#[derive(Props, Clone, PartialEq)]
pub struct StatsProps {
    /// Additional HTML attributes applied to the stats readout.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Compact additions/deletions summary (`+N -M`).
#[component]
pub fn Stats(props: StatsProps) -> Element {
    let ctx: DiffContext = use_context();
    let lines = (ctx.lines)();
    let added = lines
        .iter()
        .filter(|l| l.kind == DiffLineKind::Added)
        .count();
    let removed = lines
        .iter()
        .filter(|l| l.kind == DiffLineKind::Removed)
        .count();

    rsx! {
        div {
            "data-diff-stats": "",
            "data-added": "{added}",
            "data-removed": "{removed}",
            ..props.attributes,
            span { "data-diff-added": "", "+{added}" }
            span { "data-diff-removed": "", "-{removed}" }
        }
    }
}

/// Props for [`ModeToggle`].
#[derive(Props, Clone, PartialEq)]
pub struct ModeToggleProps {
    /// Additional HTML attributes applied to the toggle button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Button toggling between [`DiffMode::Unified`] and [`DiffMode::Split`].
#[component]
pub fn ModeToggle(props: ModeToggleProps) -> Element {
    let ctx: DiffContext = use_context();
    let current = (ctx.mode)();
    let next = match current {
        DiffMode::Unified => DiffMode::Split,
        DiffMode::Split => DiffMode::Unified,
    };
    let label = match current {
        DiffMode::Unified => "Split view",
        DiffMode::Split => "Unified view",
    };

    rsx! {
        button {
            r#type: "button",
            aria_pressed: if current == DiffMode::Split { "true" } else { "false" },
            "data-diff-mode-toggle": "",
            "data-split": data_flag(current == DiffMode::Split),
            onclick: move |_| ctx.set_mode.call(next),
            ..props.attributes,
            "{label}"
        }
    }
}

/// Props for [`Body`].
#[derive(Props, Clone, PartialEq)]
pub struct BodyProps {
    /// Additional HTML attributes applied to the diff table.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

fn pair_split_rows(lines: &[DiffLine]) -> Vec<(Option<&DiffLine>, Option<&DiffLine>)> {
    let mut rows = Vec::with_capacity(lines.len());
    let mut i = 0usize;
    while i < lines.len() {
        match lines[i].kind {
            DiffLineKind::Context => {
                rows.push((Some(&lines[i]), Some(&lines[i])));
                i += 1;
            }
            DiffLineKind::Removed => {
                let rem_start = i;
                while i < lines.len() && lines[i].kind == DiffLineKind::Removed {
                    i += 1;
                }
                let rem_end = i;
                let add_start = i;
                while i < lines.len() && lines[i].kind == DiffLineKind::Added {
                    i += 1;
                }
                let add_end = i;
                let rem_len = rem_end - rem_start;
                let add_len = add_end - add_start;
                let pairs = rem_len.max(add_len);
                for k in 0..pairs {
                    let left = if k < rem_len {
                        Some(&lines[rem_start + k])
                    } else {
                        None
                    };
                    let right = if k < add_len {
                        Some(&lines[add_start + k])
                    } else {
                        None
                    };
                    rows.push((left, right));
                }
            }
            DiffLineKind::Added => {
                rows.push((None, Some(&lines[i])));
                i += 1;
            }
        }
    }
    rows
}

/// Renders the computed diff lines in Unified or Split layout.
#[component]
pub fn Body(props: BodyProps) -> Element {
    let ctx: DiffContext = use_context();
    let lines = (ctx.lines)();
    let mode = (ctx.mode)();
    let split_rows = if mode == DiffMode::Split {
        pair_split_rows(&lines)
    } else {
        Vec::new()
    };

    rsx! {
        div {
            "data-diff-body": "",
            "data-mode": mode.as_str(),
            ..props.attributes,
            if mode == DiffMode::Unified {
                for (idx, line) in lines.iter().enumerate() {
                    {
                        let old_s = line.old_line.map(|n| n.to_string()).unwrap_or_default();
                        let new_s = line.new_line.map(|n| n.to_string()).unwrap_or_default();
                        let prefix = line.kind.prefix();
                        let aria_lbl = line
                            .kind
                            .aria_prefix()
                            .map(|p| format!("{p}: {}", line.text));
                        rsx! {
                            div {
                                key: "u-{idx}",
                                aria_label: aria_lbl,
                                "data-diff-line": "",
                                "data-kind": line.kind.as_str(),
                                span { "data-diff-ln": "", "{old_s}" }
                                span { "data-diff-ln": "", "{new_s}" }
                                span { "data-diff-prefix": "", "{prefix}" }
                                code { "data-diff-code": "", "{line.text}" }
                            }
                        }
                    }
                }
            } else {
                for (idx, (left, right)) in split_rows.iter().enumerate() {
                    {
                        let left_ln = left
                            .and_then(|l| l.old_line)
                            .map(|n| n.to_string())
                            .unwrap_or_default();
                        let right_ln = right
                            .and_then(|r| r.new_line)
                            .map(|n| n.to_string())
                            .unwrap_or_default();
                        let left_txt = left.map(|l| l.text.as_str()).unwrap_or("");
                        let right_txt = right.map(|r| r.text.as_str()).unwrap_or("");
                        let left_kind = match left.map(|l| l.kind) {
                            Some(DiffLineKind::Removed) => "removed",
                            _ => "context",
                        };
                        let right_kind = match right.map(|r| r.kind) {
                            Some(DiffLineKind::Added) => "added",
                            _ => "context",
                        };
                        let left_aria = left
                            .and_then(|l| l.kind.aria_prefix().map(|p| format!("{p}: {}", l.text)));
                        let right_aria = right
                            .and_then(|r| r.kind.aria_prefix().map(|p| format!("{p}: {}", r.text)));
                        rsx! {
                            div {
                                key: "s-{idx}",
                                "data-diff-split-row": "",
                                div {
                                    aria_label: left_aria,
                                    "data-diff-cell": "",
                                    "data-kind": left_kind,
                                    span { "data-diff-ln": "", "{left_ln}" }
                                    code { "data-diff-code": "", "{left_txt}" }
                                }
                                div {
                                    aria_label: right_aria,
                                    "data-diff-cell": "",
                                    "data-kind": right_kind,
                                    span { "data-diff-ln": "", "{right_ln}" }
                                    code { "data-diff-code": "", "{right_txt}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{compute_line_diff, DiffLineKind};

    #[test]
    fn lcs_line_diff_identifies_context_added_and_removed() {
        let diff = compute_line_diff("a\nb\nc", "a\nx\nc\nd");
        let added = diff
            .iter()
            .filter(|l| l.kind == DiffLineKind::Added)
            .count();
        let removed = diff
            .iter()
            .filter(|l| l.kind == DiffLineKind::Removed)
            .count();
        let context = diff
            .iter()
            .filter(|l| l.kind == DiffLineKind::Context)
            .count();
        assert_eq!((context, added, removed), (2, 2, 1));
    }
}
