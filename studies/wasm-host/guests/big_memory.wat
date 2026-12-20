(module
  (memory (export "memory") 8 8)
  (global (export "abi") i32 (i32.const 1))
  (func (export "run") (param i32) (result i32)
    (i32.const 0)))
