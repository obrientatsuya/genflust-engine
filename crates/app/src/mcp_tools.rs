//! Implementação das tools MCP (workflows) sobre o mesmo core do CLI.

use api::{EngineError, Value};
use serde_json::Value as Json;

use super::mcp_backend::McpHost;
use crate::Project;

impl McpHost {
    pub(super) fn tool_cycle(
        &mut self,
        args: &Json,
        budget: usize,
        full: bool,
    ) -> Result<String, EngineError> {
        let mut events = events::EventBus::default();
        let (errors, _) = crate::check::collect_check(&self.root, &mut events, self.seed)?;
        if !errors.is_empty() {
            let value = error_table(&errors);
            return Ok(self.format_value("errors", &value, budget, full));
        }
        let specs = parse_expects(args);
        let frames = args
            .get("frames")
            .and_then(Json::as_u64)
            .unwrap_or(60)
            .max(1);
        let out = self.root.join("out/mcp-cycle.png");
        let failures = crate::testcmd::collect(&self.root, &specs, frames, Some(&out))?;
        if failures.is_empty() {
            if let Some(session) = self.session.as_mut() {
                let _ = session.project.hot_reload();
            }
            return Ok("cycle: ok\n".into());
        }
        let rows: Vec<Vec<Value>> = failures
            .iter()
            .map(|f| {
                vec![
                    Value::s(&f.test),
                    Value::i(f.frame as i64),
                    Value::s(&f.expected),
                    Value::s(&f.actual),
                ]
            })
            .collect();
        let table = Value::table(
            vec![
                "test".into(),
                "frame".into(),
                "expected".into(),
                "actual".into(),
            ],
            rows,
        );
        Ok(self.format_value("failed", &table, budget, full))
    }

    pub(super) fn tool_observe(
        &mut self,
        args: &Json,
        budget: usize,
        full: bool,
    ) -> Result<String, EngineError> {
        let view = args.get("view").and_then(Json::as_str).unwrap_or("state");
        match view {
            "state" => {
                let filter = args.get("filter").and_then(Json::as_str);
                let state_full = args.get("full").and_then(Json::as_bool).unwrap_or(false);
                let value = crate::state::value(&self.root, self.seed, filter, state_full)?;
                Ok(self.format_value("state", &value, budget, full))
            }
            "ascii" => {
                let frames = args
                    .get("frames")
                    .and_then(Json::as_u64)
                    .unwrap_or(1)
                    .max(1);
                let mut project = Project::build(&self.root, self.seed)?;
                project.run_frames(frames)?;
                let text = crate::ascii::render(project.framebuffer(), project.palette());
                let lines = Value::table(
                    vec!["line".into()],
                    text.lines().map(|line| vec![Value::s(line)]).collect(),
                );
                let value = Value::map(vec![
                    ("view".into(), Value::s("ascii")),
                    ("lines".into(), lines),
                ]);
                Ok(self.format_value("ascii", &value, budget, full))
            }
            "screenshot" => {
                let frames = args
                    .get("frames")
                    .and_then(Json::as_u64)
                    .unwrap_or(1)
                    .max(1);
                let mut project = Project::build(&self.root, self.seed)?;
                project.run_frames(frames)?;
                let out = self.root.join("out/mcp-shot.png");
                project.save_png(&out)?;
                let value = Value::map(vec![
                    ("file".into(), Value::s("out/mcp-shot.png")),
                    ("width".into(), Value::i(project.framebuffer().width as i64)),
                    (
                        "height".into(),
                        Value::i(project.framebuffer().height as i64),
                    ),
                    (
                        "hash".into(),
                        Value::s(format!("{:016x}", project.frame_hash)),
                    ),
                ]);
                Ok(self.format_value("screenshot", &value, budget, full))
            }
            "filmstrip" => {
                let frames = parse_frames(args);
                let out = self.root.join("out/mcp-filmstrip.png");
                crate::filmstrip::run(&self.root, self.seed, Some(&frames), &out, false, None)?;
                let value = Value::map(vec![
                    ("file".into(), Value::s("out/mcp-filmstrip.png")),
                    (
                        "frames".into(),
                        Value::s(
                            frames
                                .iter()
                                .map(u64::to_string)
                                .collect::<Vec<_>>()
                                .join(","),
                        ),
                    ),
                ]);
                Ok(self.format_value("filmstrip", &value, budget, full))
            }
            other => Err(EngineError::new(
                "E144",
                format!("view desconhecida: {other}"),
                "use view = state|ascii|screenshot|filmstrip",
            )),
        }
    }

    pub(super) fn tool_why(
        &mut self,
        args: &Json,
        budget: usize,
        full: bool,
    ) -> Result<String, EngineError> {
        let question = args
            .get("question")
            .and_then(Json::as_str)
            .ok_or_else(|| EngineError::new("E144", "why exige question", "passe question"))?;
        let frames = args
            .get("frames")
            .and_then(Json::as_u64)
            .unwrap_or(1)
            .max(1);
        let mut project = Project::build(&self.root, self.seed)?;
        project.run_frames(frames)?;
        let value = crate::why::collect_value(&project, &self.root, question)?;
        Ok(self.format_value("why", &value, budget, full))
    }

    pub(super) fn tool_eval(
        &mut self,
        args: &Json,
        budget: usize,
        full: bool,
    ) -> Result<String, EngineError> {
        let code = args
            .get("code")
            .and_then(Json::as_str)
            .ok_or_else(|| EngineError::new("E144", "eval exige code", "passe code em Luau"))?;
        let frames = args.get("frames").and_then(Json::as_u64).unwrap_or(0);
        let session = self.session()?;
        if frames > 0 {
            session.project.run_frames(frames)?;
        }
        let value = session.project.eval(code)?;
        Ok(self.format_value("eval", &value, budget, full))
    }
}

use super::mcp_tools_util::{error_table, parse_expects, parse_frames};
