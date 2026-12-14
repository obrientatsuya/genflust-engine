//! Tabelas de domínio da saída estruturada (ENGINE_VISION2 §4.5/§4.12):
//! o formatter só serializa; o schema nasce aqui.

use api::Value;

/// `errors[N]{code,file,line,msg,fix}`.
pub fn errors(rows: Vec<Vec<Value>>) -> Value {
    fields(&["code", "file", "line", "msg", "fix"], rows)
}

/// `missing_assets[N]{name}`.
pub fn missing_assets(names: &[String]) -> Value {
    let rows = names.iter().map(|name| vec![Value::s(name)]).collect();
    fields(&["name"], rows)
}

/// `events[N]{kind,tick,origin,sequence,payload}`.
pub fn events(rows: Vec<Vec<Value>>) -> Value {
    fields(&["kind", "tick", "origin", "sequence", "payload"], rows)
}

/// `entities[N]{id,name,tags,pos,vel,asset}`.
pub fn entities(rows: Vec<Vec<Value>>) -> Value {
    fields(&["id", "name", "tags", "pos", "vel", "asset"], rows)
}

/// `entities_full[N]{id,gen,lifecycle,name,tags,pos,vel,asset,controller,props}`.
pub fn entities_full(rows: Vec<Vec<Value>>) -> Value {
    fields(
        &[
            "id",
            "gen",
            "lifecycle",
            "name",
            "tags",
            "pos",
            "vel",
            "asset",
            "controller",
            "props",
        ],
        rows,
    )
}

fn fields(names: &[&str], rows: Vec<Vec<Value>>) -> Value {
    Value::table(names.iter().map(|name| (*name).to_string()).collect(), rows)
}

#[cfg(test)]
mod tests {
    use super::{entities, errors, missing_assets};
    use api::Value;

    #[test]
    fn schemas_are_stable() {
        let e = errors(vec![vec![
            Value::s("E001"),
            Value::s("main.luau"),
            Value::i(1),
            Value::s("msg"),
            Value::s("fix"),
        ]]);
        assert!(
            matches!(e, Value::Table { ref fields, .. } if fields.join(",") == "code,file,line,msg,fix")
        );

        let m = missing_assets(&["coin".to_string()]);
        assert!(matches!(m, Value::Table { ref fields, .. } if fields == &["name"]));

        let s = entities(vec![vec![
            Value::i(1),
            Value::s("player"),
            Value::s(""),
            Value::s("0,0"),
            Value::s("0,0"),
            Value::s(""),
        ]]);
        assert!(
            matches!(s, Value::Table { ref fields, .. } if fields.join(",") == "id,name,tags,pos,vel,asset")
        );
    }
}
