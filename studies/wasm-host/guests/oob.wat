(module
  (import "env" "log" (func $log (param i32)))
  (memory (export "memory") 1 1)
  (global (export "abi") i32 (i32.const 1))
  (func (export "run") (param i32) (result i32)
    (call $log (local.get 0))
    (i32.load (i32.const 70000))))
