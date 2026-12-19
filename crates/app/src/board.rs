//! Local task board adapter (ENG-05-12): reads Backlog.md task files
//! (`backlog/tasks/*.md` frontmatter) or a Markdown `BACKLOG.md`/`TASKS.md`
//! checklist and exposes deterministic kanban columns (plus latest session
//! result per matching task). Optional `--out` writes a Markdown kanban board.
use std::path::Path;

use api::{EngineError, Formatter, Value};

use crate::board_parse::{COLUMNS, Card, collect};

pub fn run(root: &Path, fmt: &dyn Formatter, out: Option<&Path>) -> Result<i32, EngineError> {
    let cards = collect(root);
    if let Some(path) = out {
        let markdown = render_markdown(&cards);
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|e| board_io(path, &e))?;
        }
        std::fs::write(path, markdown).map_err(|e| board_io(path, &e))?;
        println!("board: wrote {}", path.display());
        return Ok(0);
    }
    let counts: Vec<(usize, usize)> = COLUMNS
        .iter()
        .map(|col| (*col, cards.iter().filter(|c| c.column == *col).count()))
        .map(|(col, n)| (COLUMNS.iter().position(|c| *c == col).unwrap_or(0), n))
        .collect();
    let summary = Value::table(
        vec!["column".into(), "cards".into()],
        counts
            .iter()
            .map(|(idx, n)| vec![Value::s(COLUMNS[*idx]), Value::i(*n as i64)])
            .collect(),
    );
    let rows = cards
        .iter()
        .map(|c| {
            vec![
                Value::s(c.column),
                Value::s(&c.id),
                Value::s(&c.title),
                Value::s(&c.status),
                Value::s(&c.source),
                Value::s(&c.last),
            ]
        })
        .collect();
    let table = Value::table(
        vec![
            "column".into(),
            "id".into(),
            "title".into(),
            "status".into(),
            "source".into(),
            "last".into(),
        ],
        rows,
    );
    let value = Value::map(vec![("totals".into(), summary), ("cards".into(), table)]);
    print!("{}", fmt.format("board", &value));
    Ok(0)
}

fn render_markdown(cards: &[Card]) -> String {
    let mut out = String::from("# Kanban\n");
    for column in COLUMNS {
        let list: Vec<&Card> = cards.iter().filter(|c| c.column == column).collect();
        out.push_str(&format!("\n## {column} ({})\n\n", list.len()));
        for card in list {
            let last = if card.last == "-" {
                String::new()
            } else {
                format!(" - last: {}", card.last)
            };
            out.push_str(&format!(
                "- **{}** {} ({}) [{}]{}\n",
                card.id, card.title, card.source, card.status, last
            ));
        }
    }
    out
}

fn board_io(path: &Path, e: &std::io::Error) -> EngineError {
    EngineError::new(
        "E142",
        format!("could not write board {}: {e}", path.display()),
        "check the --out path permissions",
    )
}
