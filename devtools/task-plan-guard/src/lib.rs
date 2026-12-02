//! Decision logic of the task-plan guard: a one-for-one port of the former
//! `task-plan-only.mjs`. Pure: nothing is read from disk.
//!
//! Implementers may read only `docs/plans/tasks/`. Everything else under
//! `docs/plans/` is blocked for Read/Edit/Write/NotebookEdit; Glob, Grep and
//! Bash are blocked when they name the project-plans marker, and Grep also when
//! its search root would sweep `docs/plans/` without excluding markdown.

use std::path::Path;

use serde_json::Value;

const PLANS: &str = "docs/plans";
const ALLOWED: &str = "docs/plans/tasks";
/// Path fragments that, named anywhere in a Glob, Grep or Bash argument,
/// block the call: the project plans and the archive of landed plans.
const FORBIDDEN_MARKERS: [&str; 2] = ["plans/project", "plans/archive"];

/// The only subagent roles the guard applies to, matched exactly against the
/// hook input's `agent_type`.
pub const GUARDED_AGENTS: [&str; 2] = ["implementer", "ui-implementer"];

/// The outcome of one tool call.
#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    Allow,
    /// Block, with the full text to print on stderr.
    Block(String),
}

impl Decision {
    #[must_use]
    pub fn exit_code(&self) -> u8 {
        match self {
            Decision::Allow => 0,
            Decision::Block(_) => 2,
        }
    }
}

/// Decide on one hook invocation, using the host platform's path rules.
///
/// `process_cwd` goes through `to_string_lossy`, and the caller treats a
/// non-UTF-8 `CLAUDE_PROJECT_DIR` as unset. Both only affect the fallback
/// root, and mirror the JS script's string handling of paths.
#[must_use]
pub fn decide(input: &str, env_project_dir: Option<&str>, process_cwd: &Path) -> Decision {
    decide_with(input, env_project_dir, process_cwd, cfg!(windows))
}

/// [`decide`] with the Windows behaviour (case-insensitive, `win32` path
/// resolution) chosen explicitly, so tests cover both on every platform.
#[must_use]
pub fn decide_with(
    input: &str,
    env_project_dir: Option<&str>,
    process_cwd: &Path,
    win: bool,
) -> Decision {
    let cleaned = replace_lone_surrogates(input.trim());
    let Ok(parsed) =
        serde_json::from_str::<Value>(if cleaned.is_empty() { "{}" } else { &cleaned })
    else {
        return Decision::Allow; // unreadable hook input: a guardrail fails open
    };
    let Value::Object(obj) = &parsed else {
        return Decision::Allow; // the script would throw (exit 1): not a block
    };
    let guarded = matches!(
        obj.get("agent_type"),
        Some(Value::String(a)) if GUARDED_AGENTS.contains(&a.as_str())
    );
    if !guarded {
        return Decision::Allow; // not one of the two roles: never block
    }
    let process_cwd = process_cwd.to_string_lossy();
    let tool = match obj.get("tool_name") {
        Some(Value::String(s)) => s.as_str(),
        _ => "",
    };
    let empty = Value::Null;
    let ti = obj
        .get("tool_input")
        .filter(|v| !v.is_null())
        .unwrap_or(&empty);
    let input_cwd = obj.get("cwd").filter(|v| truthy(v)).map(js_string);
    let root_src = env_project_dir
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or_else(|| input_cwd.clone())
        .unwrap_or_else(|| process_cwd.to_string());
    let root = normalize(&root_src, win);
    let cwd = normalize(&input_cwd.unwrap_or_else(|| root.clone()), win);
    let ctx = Ctx {
        root,
        cwd,
        process_cwd: process_cwd.to_string(),
        win,
    };

    match check(&ctx, tool, ti) {
        Some(reason) => Decision::Block(format!(
            "Blocked: {reason}\nImplementers read only the task plan named in their prompt \
             (under {ALLOWED}/). If that plan is missing something you need, stop \
             and report the gap instead of looking for it in a project plan.\n"
        )),
        None => Decision::Allow,
    }
}

/// One trace line (without the newline): `<agent_type>\t<agent_id>\t<tool_name>\t<allow|block>`,
/// with `-` for an absent or non-string field. Unreadable input traces as dashes.
#[must_use]
pub fn trace_line(input: &str, decision: &Decision) -> String {
    let parsed = serde_json::from_str::<Value>(&replace_lone_surrogates(input.trim())).ok();
    let get = |key: &str| {
        parsed
            .as_ref()
            .and_then(|v| v.get(key))
            .and_then(Value::as_str)
            .map_or("-", |s| s)
            .replace(['\t', '\n', '\r'], " ")
    };
    let verdict = match decision {
        Decision::Allow => "allow",
        Decision::Block(_) => "block",
    };
    format!(
        "{}\t{}\t{}\t{verdict}",
        get("agent_type"),
        get("agent_id"),
        get("tool_name")
    )
}

/// Append `line` and a newline to the trace file. Write errors are ignored: the
/// trace never changes the guard's outcome.
pub fn append_trace(path: &Path, line: &str) {
    use std::io::Write;
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut f| writeln!(f, "{line}"));
}

/// `serde_json` rejects an unpaired surrogate escape (`\uD800`..`\uDFFF`) that
/// JS `JSON.parse` accepts. Replace each with `\uFFFD` so the call is still
/// judged; an escaped backslash followed by `uD800` stays literal text.
fn replace_lone_surrogates(s: &str) -> String {
    let hex4 = |t: &[char]| -> Option<u32> {
        if t.len() < 4 || !t[..4].iter().all(char::is_ascii_hexdigit) {
            return None;
        }
        u32::from_str_radix(&t[..4].iter().collect::<String>(), 16).ok()
    };
    let c: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < c.len() {
        if c[i] != '\\' || i + 1 >= c.len() {
            out.push(c[i]);
            i += 1;
            continue;
        }
        if c[i + 1] == 'u' {
            if let Some(n) = hex4(&c[i + 2..]) {
                if (0xD800..0xDC00).contains(&n) {
                    let low = (c.get(i + 6) == Some(&'\\') && c.get(i + 7) == Some(&'u'))
                        .then(|| hex4(&c[i + 8..]))
                        .flatten()
                        .filter(|l| (0xDC00..0xE000).contains(l));
                    if low.is_some() {
                        out.extend(&c[i..i + 12]);
                        i += 12;
                        continue;
                    }
                }
                if (0xD800..0xE000).contains(&n) {
                    out.push_str("\\uFFFD");
                    i += 6;
                    continue;
                }
            }
        }
        out.push(c[i]);
        out.push(c[i + 1]);
        i += 2;
    }
    out
}

/// Normalised project root and working directory, plus the platform flag.
pub struct Ctx {
    pub root: String,
    pub cwd: String,
    pub process_cwd: String,
    pub win: bool,
}

/// `ti.<key>`, treating null and absent alike (JS `undefined`/`??`).
fn field<'a>(ti: &'a Value, key: &str) -> Option<&'a Value> {
    ti.get(key).filter(|v| !v.is_null())
}

fn check(ctx: &Ctx, tool: &str, ti: &Value) -> Option<String> {
    match tool {
        "Read" | "Edit" | "Write" | "NotebookEdit" => {
            let p = field(ti, "file_path").or_else(|| field(ti, "notebook_path"))?;
            if truthy(p) && is_forbidden_file(ctx, &js_string(p)) {
                Some(format!("{tool} of {}", js_string(p)))
            } else {
                None
            }
        }
        "Glob" => forbidden_marker(field(ti, "pattern"), ctx.win)
            .or_else(|| forbidden_marker(field(ti, "path"), ctx.win))
            .map(|m| format!("Glob naming {m}")),
        "Grep" => {
            if let Some(m) = forbidden_marker(field(ti, "path"), ctx.win)
                .or_else(|| forbidden_marker(field(ti, "glob"), ctx.win))
            {
                return Some(format!("Grep naming {m}"));
            }
            let search = field(ti, "path").map_or_else(|| ctx.cwd.clone(), js_string);
            let search_root = rel(ctx, &search)?;
            if covers_plans(&search_root) && !excludes_markdown(ti) {
                let shown = if search_root.is_empty() {
                    "."
                } else {
                    &search_root
                };
                Some(format!(
                    "Grep over \"{shown}\" would search {PLANS}/. \
                     Scope it to a source directory (crates/, devtools/, ...), or set \
                     type (e.g. \"rust\", \"ts\") or a non-markdown glob"
                ))
            } else {
                None
            }
        }
        "Bash" => forbidden_marker(field(ti, "command"), ctx.win)
            .map(|m| format!("Bash command naming {m}")),
        _ => None,
    }
}

/// JS truthiness of a JSON value.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// JS `String(v)` for a JSON value.
fn js_string(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| {
                if x.is_null() {
                    String::new()
                } else {
                    js_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".into(),
        other => other.to_string(),
    }
}

/// A file is forbidden when it sits under `docs/plans/` but not under
/// `docs/plans/tasks/`.
#[must_use]
pub fn is_forbidden_file(ctx: &Ctx, p: &str) -> bool {
    match rel(ctx, p) {
        None => false,
        Some(r) => within(&r, PLANS) && !within(&r, ALLOWED),
    }
}

/// True when a search rooted at `r` would descend into `docs/plans/` beyond
/// `tasks/`.
#[must_use]
pub fn covers_plans(r: &str) -> bool {
    r.is_empty() || within(PLANS, r) || (within(r, PLANS) && !within(r, ALLOWED))
}

/// True when a Grep's `type` or `glob` restricts it to non-markdown files.
#[must_use]
pub fn excludes_markdown(ti: &Value) -> bool {
    let is_md = |ext: &str| {
        let l = ext.to_lowercase();
        l == "md" || l == "markdown"
    };
    if let Some(t) = field(ti, "type").filter(|v| truthy(v)) {
        return !is_md(&js_string(t));
    }
    if let Some(g) = field(ti, "glob").filter(|v| truthy(v)) {
        let exts: Vec<String> = glob_extensions(&js_string(g));
        return !exts.is_empty() && !exts.iter().any(|e| is_md(e));
    }
    false
}

/// Every `\.\{?([a-z0-9,]+)\}?` match (case-insensitive), split on commas.
fn glob_extensions(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    let in_class = |c: char| c.is_ascii_alphanumeric() || c == ',';
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '.' {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        if j < chars.len() && chars[j] == '{' {
            j += 1;
        }
        let start = j;
        while j < chars.len() && in_class(chars[j]) {
            j += 1;
        }
        if j == start {
            i += 1; // `{` (if any) cannot start the class either: no match here
            continue;
        }
        let group: String = chars[start..j].iter().collect();
        out.extend(group.split(',').map(str::to_owned));
        if j < chars.len() && chars[j] == '}' {
            j += 1;
        }
        i = j;
    }
    out
}

/// The first forbidden marker that `v`'s normalised form contains, when `v`
/// is a string.
#[must_use]
pub fn forbidden_marker(v: Option<&Value>, win: bool) -> Option<&'static str> {
    let Some(Value::String(s)) = v else {
        return None;
    };
    let n = normalize(s, win);
    FORBIDDEN_MARKERS.into_iter().find(|m| n.contains(m))
}

/// True when `v` is a string whose normalised form contains a forbidden marker.
#[must_use]
pub fn mentions_forbidden(v: Option<&Value>, win: bool) -> bool {
    forbidden_marker(v, win).is_some()
}

/// Repo-relative, forward-slashed path; `None` when outside the repository.
#[must_use]
pub fn rel(ctx: &Ctx, p: &str) -> Option<String> {
    let resolved = if ctx.win {
        resolve_win32(&ctx.cwd, p, &ctx.process_cwd)
    } else {
        resolve_posix(&[&ctx.cwd, p], &ctx.process_cwd)
    };
    let abs = normalize(&resolved, ctx.win);
    let r = relative_posix(&ctx.root, &abs, &ctx.process_cwd);
    if r.starts_with("..") || r.starts_with('/') {
        return None;
    }
    Some(r)
}

#[must_use]
pub fn within(child: &str, parent: &str) -> bool {
    child == parent
        || child
            .strip_prefix(parent)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Forward slashes, no trailing slash; lower-cased on Windows, whose paths are
/// case-insensitive.
#[must_use]
pub fn normalize(p: &str, win: bool) -> String {
    let s = p.replace('\\', "/");
    let s = s.trim_end_matches('/');
    if win {
        s.to_lowercase()
    } else {
        s.to_owned()
    }
}

/// Collapse `.` and `..` segments (Node's `normalizeString`).
fn collapse(segments: impl Iterator<Item = String>, allow_above_root: bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for seg in segments {
        match seg.as_str() {
            "" | "." => {}
            ".." => {
                if out.last().is_some_and(|l| l != "..") {
                    out.pop();
                } else if allow_above_root {
                    out.push("..".into());
                }
            }
            _ => out.push(seg),
        }
    }
    out
}

/// Node `path.posix.resolve(...args)` (empty arguments skipped).
fn resolve_posix(args: &[&str], process_cwd: &str) -> String {
    let mut tail = String::new();
    let mut absolute = false;
    for arg in args
        .iter()
        .rev()
        .copied()
        .chain(std::iter::once(process_cwd))
    {
        if arg.is_empty() {
            continue;
        }
        tail = format!("{arg}/{tail}");
        if arg.starts_with('/') {
            absolute = true;
            break;
        }
    }
    let segs = collapse(tail.split('/').map(str::to_owned), !absolute);
    let joined = segs.join("/");
    if absolute {
        format!("/{joined}")
    } else if joined.is_empty() {
        ".".into()
    } else {
        joined
    }
}

/// Node `path.posix.relative(from, to)`.
fn relative_posix(from: &str, to: &str, process_cwd: &str) -> String {
    let from = resolve_posix(&[from], process_cwd);
    let to = resolve_posix(&[to], process_cwd);
    if from == to {
        return String::new();
    }
    let f: Vec<&str> = from.split('/').filter(|s| !s.is_empty()).collect();
    let t: Vec<&str> = to.split('/').filter(|s| !s.is_empty()).collect();
    let common = f.iter().zip(&t).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<&str> = vec![".."; f.len() - common];
    parts.extend(&t[common..]);
    parts.join("/")
}

fn is_sep(c: char) -> bool {
    c == '/' || c == '\\'
}

/// Node `win32.resolve` root parsing: (root end, device, is absolute).
fn win_root(p: &str) -> (usize, String, bool) {
    let c: Vec<char> = p.chars().collect();
    let len = c.len();
    let slice = |a: usize, b: usize| -> String { c[a..b].iter().collect() };
    if len == 0 {
        return (0, String::new(), false);
    }
    let mut root_end = 0;
    let mut device = String::new();
    let mut absolute = false;
    if is_sep(c[0]) {
        absolute = true;
        if len > 1 && is_sep(c[1]) {
            let mut j = 2;
            let mut last = j;
            while j < len && !is_sep(c[j]) {
                j += 1;
            }
            if j < len && j != last {
                let first = slice(last, j);
                last = j;
                while j < len && is_sep(c[j]) {
                    j += 1;
                }
                if j < len && j != last {
                    last = j;
                    while j < len && !is_sep(c[j]) {
                        j += 1;
                    }
                    if j == len {
                        device = format!("\\\\{first}\\{}", slice(last, len));
                        root_end = j;
                    } else if j != last {
                        device = format!("\\\\{first}\\{}", slice(last, j));
                        root_end = j;
                    }
                }
            }
        } else {
            root_end = 1;
        }
    } else if len > 1 && c[0].is_ascii_alphabetic() && c[1] == ':' {
        device = slice(0, 2);
        root_end = 2;
        if len > 2 && is_sep(c[2]) {
            absolute = true;
            root_end = 3;
        }
    }
    (root_end, device, absolute)
}

/// Node `path.win32.resolve(cwd, p)` (without the per-drive environment
/// variable lookup, which only matters for a bare drive-relative path).
fn resolve_win32(cwd: &str, p: &str, process_cwd: &str) -> String {
    let mut resolved_device = String::new();
    let mut resolved_tail = String::new();
    let mut resolved_absolute = false;
    let args = [cwd, p];
    for i in (-1_i32..2).rev() {
        let path: String = if i >= 0 {
            let a = args[usize::try_from(i).unwrap_or(0)];
            if a.is_empty() {
                continue;
            }
            a.to_owned()
        } else if resolved_device.is_empty() {
            process_cwd.to_owned()
        } else {
            let pc: Vec<char> = process_cwd.chars().collect();
            let same_drive = pc.len() >= 2
                && pc[..2].iter().collect::<String>().to_lowercase()
                    == resolved_device.to_lowercase();
            if !same_drive && pc.get(2) == Some(&'\\') {
                format!("{resolved_device}\\")
            } else {
                process_cwd.to_owned()
            }
        };
        let (root_end, device, absolute) = win_root(&path);
        if !device.is_empty()
            && !resolved_device.is_empty()
            && device.to_lowercase() != resolved_device.to_lowercase()
        {
            continue;
        }
        if resolved_device.is_empty() && !device.is_empty() {
            resolved_device = device;
        }
        if !resolved_absolute {
            let rest: String = path.chars().skip(root_end).collect();
            resolved_tail = format!("{rest}\\{resolved_tail}");
            resolved_absolute = absolute;
        }
        if resolved_absolute && !resolved_device.is_empty() {
            break;
        }
    }
    let segs = collapse(
        resolved_tail.split(['\\', '/']).map(str::to_owned),
        !resolved_absolute,
    );
    let tail = segs.join("\\");
    if resolved_absolute {
        format!("{resolved_device}\\{tail}")
    } else if !(resolved_device.clone() + &tail).is_empty() {
        format!("{resolved_device}{tail}")
    } else {
        ".".into()
    }
}
