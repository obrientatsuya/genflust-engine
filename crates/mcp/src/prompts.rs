//! MCP workflow prompts (recipes): verifiable steps referencing only public
//! API/CLI surfaces and explicit optional-capability dependencies.
use serde_json::{Value, json};

pub fn prompts_json() -> Value {
    json!([
        {
            "name": "new-game",
            "description": "cria um jogo minimo jogavel e verifica com engine cycle",
            "arguments": [
                {"name": "name", "description": "nome do projeto", "required": true},
                {"name": "idea", "description": "mecanica principal", "required": false}
            ]
        },
        {
            "name": "fix-failing-test",
            "description": "diagnostica o teste que falha e corrige com o menor diff",
            "arguments": [
                {"name": "test", "description": "nome ou trecho da falha", "required": true}
            ]
        },
        {
            "name": "add-juice",
            "description": "adiciona feedback visual curto e verificavel sem tocar na arte",
            "arguments": [
                {"name": "effect", "description": "efeito desejado", "required": true}
            ]
        }
    ])
}

pub fn prompt_text(name: &str, args: &Value) -> Option<String> {
    let arg = |key: &str| {
        args.get(key)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    };
    let text = match name {
        "new-game" => {
            let idea = if arg("idea").is_empty() {
                "um jogo curto jogavel".to_string()
            } else {
                arg("idea")
            };
            format!(
                "Crie um jogo em um projeto limpo (engine new {}). Ideia: {}.\n\
                 1. Mantenha dados em TOML (engine.toml, scenes/*.toml com schema = 1 e [[entities]]) e logica em main.luau/controllers/<module>.luau (load/update(dt)/draw). Arte final fica por nome/placeholder (engine art todo).\n\
                 2. Use somente API publica documentada: gfx.clear/rect/rectb/spr/text/cam, input.down/pressed/axis, ent.new/each/kill, phys.overlap/sweep, msg.send, evt.emit, rnd/rnd_seed/log; consulte engine api e engine docs <funcao>.\n\
                 3. Dependencias opcionais sao explicitas: declare features = [\"juice\"] para juice.fx/shake/hitstop/tween/burst/squash e \"audio\" para snd.play em engine.toml; sem a feature a chamada falha (E146), nunca ignore.\n\
                 4. Verifique com engine check, engine test --expect \"player.x > 0 @frame 10\" e engine cycle ate cycle: ok.",
                arg("name"),
                idea
            )
        }
        "fix-failing-test" => format!(
            "Diagnostique e corrija a falha em '{}'.\n\
             1. Rode engine test (ou engine cycle) e leia failed[...]{{test,frame,expected,actual}} e o caminho do screenshot.\n\
             2. Rode engine why <entidade> <sintoma> para causas ranqueadas com fix, engine state --filter tag:<tag>|name:<key>|id:<n> para o estado e engine docs <funcao> para o contrato.\n\
             3. Faca o menor diff em TOML/Luau; nao altere PNG/bytecode nem mude expectativa sem justificar o comportamento correto.\n\
             4. Confirme com engine cycle ate cycle: ok.",
            arg("test")
        ),
        "add-juice" => format!(
            "Adicione o efeito de feedback '{}' sem gerar pixel art final.\n\
             1. Rode engine check e confirme features = [\"juice\"] em engine.toml (adicione se ausente); para som, adicione tambem \"audio\" e use snd.play apenas com essa feature.\n\
             2. Declare o efeito em vfx/<nome>.toml (schema = 1; [[emitter]], [curves.size|alpha|speed], [gradient] com indices 0..31 da paleta, [screen]/[tween]/[[sound]]) ou use as primitivas juice.shake/hitstop/tween/burst/squash.\n\
             3. Chame juice.fx(\"<nome>\", x, y) em update ou controlador.\n\
             4. Verifique com engine filmstrip --frames 0,10,20,30, engine check e engine cycle ate cycle: ok.",
            arg("effect")
        ),
        _ => return None,
    };
    Some(text)
}

pub fn validate_prompt_contract(registry_functions: &[String]) -> Result<(), String> {
    // Scan `module.fn` identifiers in recipes; known modules must reference a
    // function present in the schema registry (no missing-function recipes).
    let known_modules = [
        "gfx", "input", "ent", "phys", "msg", "evt", "juice", "snd", "scene",
    ];
    for name in ["new-game", "fix-failing-test", "add-juice"] {
        let text = prompt_text(
            name,
            &json!({"name": "demo", "idea": "x", "test": "t", "effect": "boom"}),
        )
        .unwrap_or_default();
        let chars: Vec<char> = text.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if chars[i].is_ascii_lowercase() {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_lowercase() || chars[i] == '_') {
                    i += 1;
                }
                let module: String = chars[start..i].iter().collect();
                if i + 1 < chars.len()
                    && chars[i] == '.'
                    && chars[i + 1].is_ascii_lowercase()
                    && known_modules.contains(&module.as_str())
                {
                    let fstart = i + 1;
                    let mut j = fstart;
                    while j < chars.len() && (chars[j].is_ascii_alphanumeric() || chars[j] == '_') {
                        j += 1;
                    }
                    let func: String = chars[fstart..j].iter().collect();
                    let qualified = format!("{module}.{func}");
                    if !registry_functions.iter().any(|f| f == &qualified) {
                        return Err(format!(
                            "prompt {name} references unknown function {qualified}"
                        ));
                    }
                }
                continue;
            }
            i += 1;
        }
    }
    Ok(())
}
