(module
  (import "env" "log" (func $log (param i32)))
  (memory (export "memory") 1 1)
  (global (export "abi") i32 (i32.const 1))
  (func (export "spin") (result i32)
    (loop $l
      (br $l))
    (i32.const 0))
  (func (export "log_then_spin") (result i32)
    (call $log (i32.const 1))
    (loop $l
      (br $l))
    (i32.const 0)))
