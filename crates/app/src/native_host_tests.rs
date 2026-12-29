use super::*;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn register_enable_disable_cycle_orders_hooks_and_filters_l0() {
    let mut host = NativePluginHost::with_available(&["net"]);
    let b_on = Arc::new(AtomicUsize::new(0));
    let b_off = Arc::new(AtomicUsize::new(0));
    let a_on = Arc::new(AtomicUsize::new(0));
    let a_off = Arc::new(AtomicUsize::new(0));
    let clone_on = b_on.clone();
    let clone_off = b_off.clone();
    let a_on_hook = a_on.clone();
    let a_off_hook = a_off.clone();
    host.register(
        "b",
        &[],
        Some("net"),
        Some("# b\nl0 de b\n".into()),
        move || {
            clone_on.fetch_add(1, Ordering::SeqCst);
            Ok(())
        },
        move || {
            clone_off.fetch_add(1, Ordering::SeqCst);
            Ok(())
        },
    )
    .unwrap();
    host.register(
        "a",
        &["b"],
        Some("net"),
        Some("# a\nl0 de a\n".into()),
        move || {
            a_on_hook.fetch_add(1, Ordering::SeqCst);
            Ok(())
        },
        move || {
            a_off_hook.fetch_add(1, Ordering::SeqCst);
            Ok(())
        },
    )
    .unwrap();
    host.enable("a").unwrap();
    assert_eq!(host.active_names(), vec!["b", "a"]);
    assert_eq!(host.active_l0().len(), 2);
    assert_eq!(b_on.load(Ordering::SeqCst), 1);
    assert_eq!(a_on.load(Ordering::SeqCst), 1);
    assert_eq!(host.disable("b").unwrap_err().code, "E199");
    host.disable("a").unwrap();
    assert_eq!(host.active_names(), vec!["b"]);
    assert_eq!(host.active_l0().len(), 1, "L0 de inativo não aparece");
    assert_eq!(a_off.load(Ordering::SeqCst), 1);
    host.disable("b").unwrap();
    assert!(host.active_l0().is_empty());
    assert_eq!(b_off.load(Ordering::SeqCst), 1);
    host.enable("a").unwrap();
    assert_eq!(
        b_on.load(Ordering::SeqCst),
        2,
        "re-registro/re-enable chama hook de novo"
    );
    let names: Vec<String> = host
        .events()
        .iter()
        .filter_map(|e| match e {
            NativeLifecycleEvent::Activated(n) => Some(n.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(names, vec!["b", "a", "b", "a"]);
}

#[test]
fn invalid_l0_and_missing_feature_fail_explicitly() {
    let mut host = NativePluginHost::with_available(&[]);
    host.register("bad_l0", &[], None, Some("".into()), || Ok(()), || Ok(()))
        .unwrap();
    assert_eq!(host.enable("bad_l0").unwrap_err().code, "E197");
    assert_eq!(host.phase("bad_l0"), Some(NativePhase::Failed));
    assert!(!host.active_names().contains(&"bad_l0".to_string()));
    host.register("need_net", &[], Some("net"), None, || Ok(()), || Ok(()))
        .unwrap();
    assert_eq!(host.enable("need_net").unwrap_err().code, "E025");
    let mut failed = NativePluginHost::with_available(&[]);
    failed
        .register(
            "boom",
            &[],
            None,
            Some("# boom\nl0\n".into()),
            || Err("hook falhou".into()),
            || Ok(()),
        )
        .unwrap();
    assert_eq!(failed.enable("boom").unwrap_err().code, "E198");
}

#[test]
fn builtins_load_by_feature_and_active_l0_has_only_active_plugins() {
    let config = EngineConfig {
        name: "p".into(),
        features: vec!["net".into()],
        ..Default::default()
    };
    let host = NativePluginHost::load(&config, &["net"]).unwrap();
    let names = host.active_names();
    assert!(names.contains(&"net_udp".to_string()));
    assert!(names.contains(&"net_session".to_string()));
    assert!(!names.contains(&"math_q32".to_string()));
    let l0 = host.active_l0();
    assert!(l0.iter().any(|(n, _)| n == "net_udp"));
    assert!(!l0.iter().any(|(n, _)| n == "math_q32"));
    for name in [
        "net_udp",
        "net_rollback",
        "net_dht",
        "net_nat",
        "net_session",
    ] {
        NativePluginHost::validate_l0_for(name).unwrap();
    }
    assert!(validate_active_l0(&host).is_ok());
    let seen: BTreeSet<String> = l0.into_iter().map(|(n, _)| n).collect();
    assert!(seen.contains("net_dht") && seen.contains("net_nat"));
}
