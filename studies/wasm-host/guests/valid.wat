(module
  (import "env" "log" (func $log (param i32)))
  (memory (export "memory") 1 1)
  (global (export "abi") i32 (i32.const 1))
  (func (export "run") (param $x i32) (result i32)
    (i32.store (i32.const 8) (local.get $x))
    (call $log (i32.add (local.get $x) (i32.const 7)))
    (i32.mul (i32.load (i32.const 8)) (i32.const 2))))
