//! Scene validation shared by runtime load, `engine check` and the editor.
//! Covers key/dependency rules, spatial cycles/sockets, logical references and
//! declared message routes (payload contract shared with `GameBus`).
use std::collections::BTreeSet;

use api::EngineError;

use super::Scene;

pub(super) fn validate_scene(scene: &Scene) -> Result<(), EngineError> {
    let mut seen: Vec<&str> = Vec::new();
    for entity in &scene.entities {
        if entity.key.trim().is_empty() {
            return Err(EngineError::new(
                "E014",
                "entidade de cena sem key",
                "toda entidade precisa de uma key única",
            ));
        }
        if seen.contains(&entity.key.as_str()) {
            return Err(EngineError::new(
                "E014",
                format!("chave duplicada na cena: {}", entity.key),
                "keys de entidade são únicas na cena",
            ));
        }
        seen.push(&entity.key);
        validate_components(entity)?;
        if let Some(controller) = &entity.controller
            && controller.module.trim().is_empty()
        {
            return Err(EngineError::new(
                "E034",
                format!("entidade {}: controller sem module", entity.key),
                "use [entities.controller] module = \"nome\"",
            ));
        }
        for (slot, target) in &entity.references {
            if slot.trim().is_empty() {
                return Err(EngineError::new(
                    "E038",
                    format!("entidade {}: referência lógica sem nome", entity.key),
                    "use owner, target ou equipped",
                ));
            }
            if !scene.entities.iter().any(|e| &e.key == target) {
                return Err(EngineError::new(
                    "E038",
                    format!(
                        "entidade {}: referência lógica '{slot}' aponta para inexistente: {target}",
                        entity.key
                    ),
                    "declare a entidade alvo ou remova [entities.references]",
                ));
            }
        }
        for message in &entity.messages {
            if !scene.entities.iter().any(|e| e.key == message.target) {
                return Err(EngineError::new(
                    "E019",
                    format!(
                        "entidade {}: mensagem '{}' aponta para destino inexistente: {}",
                        entity.key, message.name, message.target
                    ),
                    "declare a entidade destino ou ajuste [[entities.messages]]",
                ));
            }
            crate::validate_message(&message.name, &message.payload)?;
        }
        validate_spatial(scene, entity)?;
    }
    Ok(())
}

fn validate_components(entity: &super::SceneEntity) -> Result<(), EngineError> {
    let c = &entity.components;
    for (name, present) in [
        ("Sprite", c.sprite.is_some()),
        ("Collider", c.collider.is_some()),
        ("Velocity", c.velocity.is_some()),
    ] {
        if present && c.transform.is_none() {
            return Err(EngineError::new(
                "E013",
                format!("entidade {}: {name} exige Transform", entity.key),
                "adicione [entities.components.transform] à entidade",
            ));
        }
    }
    Ok(())
}

fn validate_spatial(scene: &Scene, entity: &super::SceneEntity) -> Result<(), EngineError> {
    let Some(parent_key) = &entity.parent else {
        if entity.socket.is_some() {
            return Err(EngineError::new(
                "E018",
                format!("entidade {}: socket exige parent", entity.key),
                "declare parent ou remova socket",
            ));
        }
        return Ok(());
    };
    if parent_key == &entity.key {
        return Err(EngineError::new(
            "E017",
            format!("entidade {} não pode ser pai de si mesma", entity.key),
            "escolha outro parent",
        ));
    }
    let Some(parent) = scene.entities.iter().find(|e| &e.key == parent_key) else {
        return Err(EngineError::new(
            "E018",
            format!("entidade {}: parent inexistente: {parent_key}", entity.key),
            "declare a entidade pai com a mesma key",
        ));
    };
    // Walk the parent chain to reject cycles before touching any state.
    let mut visited = BTreeSet::new();
    visited.insert(entity.key.as_str());
    let mut cursor = Some(parent);
    while let Some(node) = cursor {
        if !visited.insert(node.key.as_str()) {
            return Err(EngineError::new(
                "E017",
                format!("attach formaria ciclo de relações em {}", entity.key),
                "use um pai que ainda não dependa do filho",
            ));
        }
        cursor = node
            .parent
            .as_deref()
            .and_then(|key| scene.entities.iter().find(|e| e.key == key));
    }
    if let Some(socket) = &entity.socket
        && !parent.sockets.contains_key(socket)
    {
        return Err(EngineError::new(
            "E018",
            format!("entidade {}: socket inexistente: {socket}", entity.key),
            "declare o socket na entidade pai ou alinhe sem socket",
        ));
    }
    Ok(())
}
