(module
  (import "env" "fs_write" (func $fs (param i32 i32)))
  (memory (export "memory") 1 1)
  (global (export "abi") i32 (i32.const 1))
  (func (export "run") (param $x i32) (result i32)
    (call $fs (local.get $x) (i32.const 1))
    (i32.const 0)))
