use wasm_host_study::{
    GUEST_ABI2, GUEST_BIG_MEMORY, GUEST_FORBIDDEN, GUEST_GROW, GUEST_LOOP, GUEST_OOB, GUEST_VALID,
    GUEST_WASI, HostConfig, SandboxError, WasmHost,
};

#[test]
fn valid_guest_runs_with_real_wasmi_and_bounded_imports() {
    let host = WasmHost::new(HostConfig::default());
    let mut guest = host.instantiate(GUEST_VALID).unwrap();
    assert_eq!(guest.call_i32("run", 5).unwrap(), 10);
    assert_eq!(guest.log_calls(), 1);
    assert_eq!(guest.read_memory(8, 4).unwrap(), 5i32.to_le_bytes());
    assert_eq!(guest.memory_len(), Some(64 * 1024));
    assert!(guest.last_fuel_used() > 0);
    assert_eq!(guest.call_i32("run", -3).unwrap(), -6);
    assert_eq!(guest.log_calls(), 2);
    // Deterministic repeat across fresh instances.
    let mut other = host.instantiate(GUEST_VALID).unwrap();
    assert_eq!(other.call_i32("run", 5).unwrap(), 10);
    assert_eq!(other.log_calls(), 1);
}

#[test]
fn invalid_modules_and_forbidden_imports_cannot_touch_host() {
    let host = WasmHost::new(HostConfig::default());
    assert!(matches!(
        host.instantiate(b"not a wasm module"),
        Err(SandboxError::Compile(_))
    ));
    assert!(matches!(
        host.instantiate(b"\0asm\x01"),
        Err(SandboxError::Compile(_))
    ));
    assert!(matches!(
        host.instantiate(b"\0asm\x01\0\0\0"),
        Err(SandboxError::MissingAbi)
    ));
    assert!(matches!(
        host.instantiate(GUEST_FORBIDDEN),
        Err(SandboxError::Instantiate(_))
    ));
    assert!(matches!(
        host.instantiate(GUEST_WASI),
        Err(SandboxError::Instantiate(_))
    ));
    assert!(matches!(
        host.instantiate(GUEST_ABI2),
        Err(SandboxError::IncompatibleAbi(2))
    ));
}

#[test]
fn memory_limits_bounds_and_fuel_interrupt_guest() {
    let host = WasmHost::new(HostConfig::default());
    assert!(matches!(
        host.instantiate(GUEST_BIG_MEMORY),
        Err(SandboxError::Instantiate(_))
    ));

    let mut grow = host.instantiate(GUEST_GROW).unwrap();
    assert_eq!(grow.memory_len(), Some(64 * 1024));
    assert_eq!(grow.call_i32("grow", 1).unwrap(), 1);
    assert_eq!(grow.memory_len(), Some(128 * 1024));
    assert_eq!(
        grow.call_i32("grow", 1).unwrap(),
        -1,
        "host cap denies growth"
    );
    assert_eq!(grow.memory_len(), Some(128 * 1024));
    assert_eq!(
        grow.call_i32("run", 0).unwrap(),
        -1,
        "grow 100 pages denied"
    );
    assert_eq!(grow.memory_len(), Some(128 * 1024));

    let mut oob = host.instantiate(GUEST_OOB).unwrap();
    assert!(matches!(oob.call_i32("run", 1), Err(SandboxError::Trap(_))));
    assert_eq!(
        oob.log_calls(),
        1,
        "trap occurs at memory access after allowed log"
    );

    let mut looper = host.instantiate(GUEST_LOOP).unwrap();
    assert!(matches!(
        looper.call_no_args("spin"),
        Err(SandboxError::OutOfFuel)
    ));
    assert_eq!(looper.log_calls(), 0);
    assert!(matches!(
        looper.call_no_args("log_then_spin"),
        Err(SandboxError::OutOfFuel)
    ));
    assert_eq!(looper.log_calls(), 1, "only the bounded allowed call ran");
    assert!(looper.last_fuel_used() >= 1);
}
