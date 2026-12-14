use super::*;

fn lint_text(source: &str) -> Vec<String> {
    let mut errors = Vec::new();
    lint_source("main.luau", source, &mut errors);
    errors.into_iter().map(|e| e.code.to_string()).collect()
}

#[test]
fn catches_update_allocation_and_draw_table() {
    let codes = lint_text(
        "function update(dt)\n  local t = {1}\nend\nfunction draw()\n  local u = {2}\nend\n",
    );
    assert!(codes.contains(&"E060".to_string()));
    assert!(codes.contains(&"E061".to_string()));
}

#[test]
fn catches_missing_dt_global_nan() {
    let codes = lint_text("score = 1\nfunction update()\n  local x = 0/0\nend\n");
    assert!(codes.contains(&"E062".to_string()));
    assert!(codes.contains(&"E063".to_string()));
    assert!(codes.contains(&"E064".to_string()));
}

#[test]
fn catches_unknown_api_function_with_suggestion() {
    let codes = lint_text(
        "function update(dt)\n  gfx.rectt(0, 0, 1, 1, 2)\nend\nfunction draw() gfx.clear(0) end\n",
    );
    assert_eq!(codes, vec!["E066"]);
    let mut errors = Vec::new();
    lint_source(
        "main.luau",
        "function update(dt)\n  gfx.rectt(0, 0, 1, 1, 2)\nend\n",
        &mut errors,
    );
    assert!(errors[0].fix.contains("rect"), "{}", errors[0].fix);
}

#[test]
fn allows_payload_table_and_clean_script() {
    let codes = lint_text(
        "local M = {}\nfunction update(dt)\n  if dt > 0 then\n    evt.emit(\"x\", { a = 1 })\n  end\nend\nfunction draw()\n  gfx.clear(0)\nend\nreturn M\n",
    );
    assert!(codes.is_empty(), "codes: {codes:?}");
}
