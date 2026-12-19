//! Server-side MCP workflows: typed step list composed from the same tool
//! dispatcher (observe/why/eval/snapshot/check/test). Each step keeps its own
//! ok/error result; cancellation stops immediately without losing prior steps.
use api::{EngineError, Value};
use serde_json::{Value as Json, json};

use crate::mcp_backend::McpHost;

#[derive(Debug, Clone)]
enum Op {
    Check,
    Test { frames: u64, expect: Vec<String> },
    Observe(Json),
    Why { question: String, frames: u64 },
    Eval { code: String, frames: u64 },
    Snapshot(Json),
    Cancel,
}

impl Op {
    fn parse(value: &Json) -> Result<Self, EngineError> {
        let op = value
            .get("op")
            .and_then(Json::as_str)
            .ok_or_else(|| invalid("workflow step exige op"))?;
        let frames = value.get("frames").and_then(Json::as_u64).unwrap_or(1);
        match op {
            "check" => Ok(Self::Check),
            "test" => Ok(Self::Test {
                frames: frames.clamp(1, 3600),
                expect: value
                    .get("expect")
                    .and_then(Json::as_str)
                    .map(|s| vec![s.to_string()])
                    .unwrap_or_default(),
            }),
            "observe" => Ok(Self::Observe(value.clone())),
            "why" => Ok(Self::Why {
                question: value
                    .get("question")
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_string(),
                frames: frames.clamp(1, 3600),
            }),
            "eval" => Ok(Self::Eval {
                code: value
                    .get("code")
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_string(),
                frames: frames.min(3600),
            }),
            "snapshot" => Ok(Self::Snapshot(value.clone())),
            "cancel" => Ok(Self::Cancel),
            other => Err(invalid(&format!("workflow op desconhecida: {other}"))),
        }
    }

    fn label(&self) -> &'static str {
        match self {
            Self::Check => "check",
            Self::Test { .. } => "test",
            Self::Observe(_) => "observe",
            Self::Why { .. } => "why",
            Self::Eval { .. } => "eval",
            Self::Snapshot(_) => "snapshot",
            Self::Cancel => "cancel",
        }
    }
}

fn invalid(msg: &str) -> EngineError {
    EngineError::new(
        "E144",
        msg,
        "use steps com op = check|test|observe|why|eval|snapshot|cancel",
    )
}

pub(super) fn run(
    host: &mut McpHost,
    args: &Json,
    budget: usize,
    full: bool,
) -> Result<String, EngineError> {
    let cancel = args.get("cancel").and_then(Json::as_bool).unwrap_or(false);
    let continue_on_error = args
        .get("continue_on_error")
        .and_then(Json::as_bool)
        .unwrap_or(false);
    let steps = args
        .get("steps")
        .and_then(Json::as_array)
        .ok_or_else(|| invalid("steps deve ser uma lista"))?;
    if steps.len() > 16 {
        return Err(invalid("workflow limitado a 16 passos"));
    }
    let parsed: Vec<Op> = steps.iter().map(Op::parse).collect::<Result<_, _>>()?;
    let mut rows: Vec<Vec<Value>> = Vec::new();
    let mut cancelled = cancel;
    let mut aborted = cancel;
    if cancel {
        rows.push(vec![
            Value::s("0"),
            Value::s("cancel"),
            Value::Bool(false),
            Value::s("E164"),
            Value::s("workflow cancelado antes de executar"),
        ]);
    }
    for (index, op) in parsed.iter().enumerate() {
        if aborted {
            break;
        }
        if matches!(op, Op::Cancel) {
            cancelled = true;
            rows.push(vec![
                Value::s((index + 1).to_string()),
                Value::s("cancel"),
                Value::Bool(false),
                Value::s("E164"),
                Value::s("cancelado pelo workflow"),
            ]);
            break;
        }
        let outcome = execute(host, op, budget, full);
        match outcome {
            Ok(output) => rows.push(vec![
                Value::s((index + 1).to_string()),
                Value::s(op.label()),
                Value::Bool(true),
                Value::s(""),
                Value::s(clip(&output, 120)),
            ]),
            Err(err) => {
                rows.push(vec![
                    Value::s((index + 1).to_string()),
                    Value::s(op.label()),
                    Value::Bool(false),
                    Value::s(format!("{}: {}", err.code, err.msg)),
                    Value::s(clip(&err.fix, 80)),
                ]);
                if !continue_on_error {
                    aborted = true;
                }
            }
        }
    }
    let table = Value::table(
        vec![
            "step".into(),
            "op".into(),
            "ok".into(),
            "error".into(),
            "output".into(),
        ],
        rows,
    );
    let value = Value::map(vec![
        ("cancelled".into(), Value::Bool(cancelled)),
        ("aborted".into(), Value::Bool(aborted)),
        ("steps".into(), table),
    ]);
    Ok(host.format_value("workflow", &value, budget, full))
}

fn execute(host: &mut McpHost, op: &Op, budget: usize, full: bool) -> Result<String, EngineError> {
    match op {
        Op::Check => {
            let mut events = events::EventBus::default();
            let (errors, _) = crate::check::collect_check(&host.root, &mut events, host.seed)?;
            if errors.is_empty() {
                Ok("ok".into())
            } else {
                let codes: Vec<String> = errors.iter().map(|e| e.code.to_string()).collect();
                Err(EngineError::new(
                    "E144",
                    format!("check falhou: {}", codes.join(",")),
                    errors[0].fix.clone(),
                ))
            }
        }
        Op::Test { frames, expect } => {
            let out = host.root.join("out/mcp-workflow.png");
            let failures =
                crate::testcmd::collect(&host.root, expect, *frames, Some(out.as_path()))?;
            if failures.is_empty() {
                Ok("ok".into())
            } else {
                let first = &failures[0];
                Err(EngineError::new(
                    "E144",
                    format!(
                        "{} failed at frame {}: expected {} actual {}",
                        first.test, first.frame, first.expected, first.actual
                    ),
                    "corrija o comportamento ou a expectativa",
                ))
            }
        }
        Op::Observe(step) => {
            let mut sub = step.clone();
            if sub.get("view").is_none() {
                sub["view"] = json!("state");
            }
            host.tool_observe(&sub, budget, full)
        }
        Op::Why { question, frames } => host.tool_why(
            &json!({"question": question, "frames": frames}),
            budget,
            full,
        ),
        Op::Eval { code, frames } => {
            host.tool_eval(&json!({"code": code, "frames": frames}), budget, full)
        }
        Op::Snapshot(step) => host.tool_snapshot(step, budget, full),
        Op::Cancel => Ok("cancelled".into()),
    }
}

fn clip(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
        out.push('~');
        out
    }
}
