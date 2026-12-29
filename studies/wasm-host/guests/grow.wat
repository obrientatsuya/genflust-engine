(module
  (memory (export "memory") 1)
  (global (export "abi") i32 (i32.const 1))
  (func (export "grow") (param $pages i32) (result i32)
    (memory.grow (local.get $pages)))
  (func (export "run") (param i32) (result i32)
    (memory.grow (i32.const 100))))
