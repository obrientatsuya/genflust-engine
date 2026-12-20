(module
  (memory (export "memory") 1 1)
  (global (export "abi") i32 (i32.const 2))
  (func (export "run") (param i32) (result i32)
    (i32.const 99)))
