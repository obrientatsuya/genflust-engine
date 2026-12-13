//! Suíte de contrato dos traits de fronteira (ENGINE_VISION2 §3.4).
//!
//! As mesmas asserções rodam contra fakes e implementações de referência
//! (#21): trocar o backend não pode mudar o contrato observável. A suíte é
//! test-only — não entra no binário da engine.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use api::{AssetLoader, AudioSink, Command, InputSource, Renderer, Sprite};

/// Contrato de `Renderer`: mesma entrada = mesmo hash; ordem importa; o PNG
/// é criado (inclusive o diretório) e falha de escrita vira erro estruturado.
pub fn renderer_contract<R: Renderer>(mut make: impl FnMut() -> R) {
    let sprites = [Sprite::solid(2, 2, 3)];
    let scene = [
        Command::Clear { color: 1 },
        Command::Rect {
            x: 0,
            y: 0,
            w: 2,
            h: 2,
            color: 2,
        },
    ];
    let reordered = [
        Command::Rect {
            x: 0,
            y: 0,
            w: 2,
            h: 2,
            color: 2,
        },
        Command::Clear { color: 1 },
    ];

    let mut first = make();
    let mut second = make();
    first.draw(&scene, &sprites).expect("draw");
    second.draw(&scene, &sprites).expect("draw");
    assert_eq!(
        first.frame_hash(),
        second.frame_hash(),
        "mesma cena deve produzir o mesmo hash"
    );

    // Redesenhar a mesma cena não muda o resultado (R7/R9).
    let stable = first.frame_hash();
    first.draw(&scene, &sprites).expect("draw");
    assert_eq!(stable, first.frame_hash(), "hash deve ser estável");

    // A ordem dos comandos é parte do contrato, não um detalhe do backend.
    second.draw(&reordered, &sprites).expect("draw");
    assert_ne!(
        first.frame_hash(),
        second.frame_hash(),
        "ordem dos comandos deve ser observável"
    );

    let dir = temp_dir("renderer");
    let png = dir.join("nested/frame.png");
    first
        .save_png(&png)
        .expect("save_png cria o diretório quando falta");
    let written = std::fs::metadata(&png).expect("PNG deve existir");
    assert!(written.len() > 0, "PNG não pode ser vazio");

    let blocker = dir.join("blocker");
    std::fs::write(&blocker, b"x").expect("arquivo bloqueador");
    let bad = blocker.join("frame.png");
    let err = first
        .save_png(&bad)
        .expect_err("destino inválido deve falhar");
    assert!(!err.code.is_empty(), "erro precisa de code estável");

    std::fs::remove_dir_all(dir).ok();
}

/// Contrato de `AssetLoader`: nome ausente resolve para placeholder estável;
/// placeholder nunca vira asset real; índice fora do catálogo é `None`.
pub fn asset_loader_contract<L: AssetLoader>(make: impl FnOnce() -> L) {
    let mut loader = make();
    assert!(loader.sprites().is_empty(), "suíte espera catálogo vazio");
    assert!(loader.sprite(0).is_none());
    assert!(loader.resolve("hero").is_none());

    let (first, label) = loader.resolve_or_placeholder("hero");
    assert_eq!(label.as_deref(), Some("hero"));
    assert!(
        loader.resolve("hero").is_none(),
        "placeholder não é asset real"
    );
    assert!(loader.sprite(first).is_some());

    let (again, label) = loader.resolve_or_placeholder("hero");
    assert_eq!(first, again, "placeholder tem índice estável");
    assert_eq!(label.as_deref(), Some("hero"));
    assert_eq!(loader.sprites().len(), 1, "placeholder é criado uma vez");
    assert!(loader.sprite(u32::MAX).is_none());
}

/// Contrato de `InputSource`: `down`/`pressed` não têm efeito; `axis` devolve
/// -1, 0 ou 1 e a tecla positiva vence quando ambas estão pressionadas.
pub fn input_contract<I: InputSource>(input: &I, key: &str, pressed: &str, released: &str) {
    assert!(input.down(key));
    assert!(input.pressed(pressed), "pressed vale no frame da transição");
    assert!(
        input.released(released),
        "released vale no frame da transição"
    );
    assert_eq!(input.axis("missing_neg", key), 1.0);
    assert_eq!(input.axis(key, "missing_pos"), -1.0);
    assert_eq!(input.axis("missing_neg", "missing_pos"), 0.0);

    // Consultas são puras: o estado não muda entre chamadas.
    assert!(input.down(key));
    assert!(input.pressed(pressed));
    assert!(input.released(released));
}

/// Contrato de `AudioSink`: efeitos válidos sempre aceitos; `stop_all` não
/// falha e pode ser chamado sem nenhum efeito pendente.
pub fn audio_contract<A: AudioSink>(audio: &mut A) {
    audio.play("coin", 0.5).expect("efeito válido");
    audio.stop_all();
    audio.stop_all();
}

fn temp_dir(tag: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "genflust-contract-{}-{tag}-{n}",
        std::process::id()
    ));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}
