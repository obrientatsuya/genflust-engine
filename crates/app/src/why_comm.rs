//! Diagnóstico de comunicação e relações (`why no-message/no-event/relation`):
//! filas pendentes, controlador/on_message, assinantes de evento e sockets.

use crate::Project;
use crate::suggest;
use crate::why::{Cause, entity_names, resolve_subject};

pub(crate) fn message_or_event(
    project: &Project,
    words: &[String],
) -> Result<Vec<Cause>, api::EngineError> {
    let is_event = words
        .iter()
        .any(|w| matches!(w.as_str(), "event" | "evento" | "no-event"));
    let declared = crate::why_audio::extract_names(project.root_path());
    let mut causes = Vec::new();
    let bus = project.bus.lock().expect("poisoned");
    if is_event {
        let event = words
            .iter()
            .find(|w| !matches!(w.as_str(), "why" | "no-event" | "event" | "evento" | "not"))
            .cloned()
            .unwrap_or_default();
        let pending = bus.pending_events().iter().any(|e| e.name == event);
        if pending {
            causes.push(Cause::new(
                format!("evento '{event}' ainda na fila"),
                "evt.emit entrega no início do próximo tick",
                "rode mais um frame (run --frames N) para entregar",
            ));
        }
        drop(bus);
        let world = project.world.lock().expect("poisoned");
        let subscribers: Vec<String> = world
            .controllers()
            .into_iter()
            .filter(|(_, cfg)| cfg.events.iter().any(|n| n == &event))
            .map(|(e, _)| world.name(e).ok().flatten().unwrap_or("?").to_string())
            .collect();
        drop(world);
        if subscribers.is_empty() {
            let hint = suggest::suggestion_owned(&event, &declared.all);
            causes.push(Cause::new(
                format!("nenhum controlador assina o evento '{event}'"),
                "controller.events não contém o nome",
                if hint.is_empty() {
                    "adicione o evento em events = [\"...\"] do controlador".into()
                } else {
                    format!("{hint}; ou adicione events no controller")
                },
            ));
        }
        if !declared.emitted_events.contains(&event) {
            let hint = suggest::suggestion_owned(&event, &declared.all);
            causes.push(Cause::new(
                format!("evento '{event}' não é emitido em nenhum script"),
                "nenhum evt.emit/declaração com esse nome",
                if hint.is_empty() {
                    "emita com evt.emit(\"nome\", {...})".into()
                } else {
                    format!("{hint}; emita com evt.emit")
                },
            ));
        }
        if causes.is_empty() {
            causes.push(Cause::new(
                format!("evento '{event}' está emitido e assinado"),
                format!("assinantes: {}", subscribers.join(", ")),
                "rode no frame da emissão ou use --frames para inspecionar",
            ));
        }
        return Ok(causes);
    }
    let entity_token = words
        .iter()
        .find(|w| resolve_subject(project, w).is_ok())
        .cloned();
    let Some(token) = entity_token else {
        let names = entity_names(project);
        let target = words
            .iter()
            .find(|w| {
                !matches!(
                    w.as_str(),
                    "why" | "message" | "mensagem" | "no-message" | "not"
                )
            })
            .cloned()
            .unwrap_or_default();
        let hint = suggest::suggestion_owned(&target, &names);
        return Ok(vec![Cause::new(
            format!("destino removido ou inexistente: '{target}'"),
            format!("entidades ativas: {}", names.join(", ")),
            if hint.is_empty() {
                "revalide com ent.alive antes de msg.send".into()
            } else {
                format!("{hint}; revalide com ent.alive antes de msg.send")
            },
        )]);
    };
    let target = resolve_subject(project, &token).expect("checked");
    let message = words
        .iter()
        .find(|w| {
            *w != &token
                && !matches!(
                    w.as_str(),
                    "why" | "message" | "mensagem" | "no-message" | "not"
                )
        })
        .cloned();
    let pending = bus
        .pending_messages()
        .iter()
        .any(|m| m.target == target && message.as_ref().is_none_or(|name| &m.name == name));
    if pending {
        causes.push(Cause::new(
            "mensagem ainda na fila para o próximo tick",
            "msg.send entrega no início do próximo tick",
            "rode mais um frame para entregar",
        ));
    }
    drop(bus);
    let world = project.world.lock().expect("poisoned");
    let Some(cfg) = world.controller(target).cloned() else {
        drop(world);
        causes.push(Cause::new(
            "destino sem controlador (mensagem descartada)",
            "entidade ativa sem [entities.controller]",
            "declare um controlador com on_message ou remova msg.send",
        ));
        return Ok(causes);
    };
    drop(world);
    let path = project
        .root_path()
        .join("controllers")
        .join(format!("{}.luau", cfg.module));
    match std::fs::read_to_string(&path) {
        Err(_) => causes.push(Cause::new(
            format!("controller '{}' não encontrado", cfg.module),
            format!("esperado {}", path.display()),
            format!("crie controllers/{}.luau", cfg.module),
        )),
        Ok(source) if !source.contains("on_message") => causes.push(Cause::new(
            format!("controller '{}' não define on_message", cfg.module),
            "callbacks sem on_message",
            "adicione function M.on_message(self, e, name, payload)",
        )),
        Ok(_) => {}
    }
    if let Some(name) = &message
        && !declared.messages.contains(name)
    {
        let hint = suggest::suggestion_owned(name, &declared.all);
        causes.push(Cause::new(
            format!("mensagem '{name}' não é enviada em nenhum script"),
            "nenhum msg.send com esse nome",
            if hint.is_empty() {
                "confira o nome em msg.send(destino, \"nome\", payload)".into()
            } else {
                format!("{hint}; confira o nome no msg.send")
            },
        ));
    }
    if causes.is_empty() {
        causes.push(Cause::new(
            "mensagem parece entregável",
            format!(
                "destino {} tem controller {} com on_message",
                target, cfg.module
            ),
            "rode no frame da emissão ou use --frames para inspecionar o envio",
        ));
    }
    Ok(causes)
}

pub(crate) fn relation(
    project: &Project,
    words: &[String],
) -> Result<Vec<Cause>, api::EngineError> {
    let token = words
        .iter()
        .find(|w| {
            !matches!(
                w.as_str(),
                "why"
                    | "relation"
                    | "relations"
                    | "relação"
                    | "relacoes"
                    | "relações"
                    | "attach"
                    | "detach"
                    | "socket"
                    | "parent"
                    | "not"
                    | "no"
                    | "sem"
            ) && resolve_subject(project, w).is_ok()
        })
        .cloned();
    let Some(token) = token else {
        let names = entity_names(project);
        let target = words.last().cloned().unwrap_or_default();
        let hint = suggest::suggestion_owned(&target, &names);
        return Ok(vec![Cause::new(
            format!("entidade não encontrada para relação: '{target}'"),
            format!("ativas: {}", names.join(", ")),
            if hint.is_empty() {
                "use key/tag da entidade".into()
            } else {
                format!("{hint}; use key/tag da entidade")
            },
        )]);
    };
    let entity = resolve_subject(project, &token).expect("checked");
    let world = project.world.lock().expect("poisoned");
    let mut causes = Vec::new();
    match world.parent_of(entity) {
        Some(parent) => {
            let parent_name = world
                .name(parent)
                .ok()
                .flatten()
                .unwrap_or("<sem nome>")
                .to_string();
            causes.push(Cause::new(
                "relação espacial presente",
                format!("{token} está anexada ao pai {parent_name}"),
                "use ent.detach(filho) para virar raiz mantendo a posição mundial",
            ));
            if let Some(socket) = words.iter().find(|w| world.socket(parent, w).is_some()) {
                causes.push(Cause::new(
                    "socket resolve no pai",
                    format!("socket '{socket}' encontrado em {parent_name}"),
                    "confira se o filho foi anexado com esse socket/alinhamento",
                ));
            }
        }
        None => {
            causes.push(Cause::new(
                "sem relação espacial (parent ausente)",
                format!("parent_of({token}) = None"),
                "declare parent/socket na cena ou use ent.attach(filho, pai, socket)",
            ));
            let children: Vec<String> = world
                .children(entity)
                .into_iter()
                .filter_map(|e| world.name(e).ok().flatten().map(str::to_string))
                .collect();
            if !children.is_empty() {
                causes.push(Cause::new(
                    "entidade é pai, não filha",
                    format!("filhos: {}", children.join(", ")),
                    "consulte a relação no filho correto",
                ));
            }
        }
    }
    Ok(causes)
}
