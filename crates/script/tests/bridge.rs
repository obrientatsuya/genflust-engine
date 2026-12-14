//! #11: protótipo de ponte Rust↔Luau. O teste normal prova que buffers
//! existem e transitam bytes nos dois sentidos; o benchmark `#[ignore]` mede
//! FFI por chamada vs `buffer.readf32` vs tabela e o custo de cópia.

use std::hint::black_box;
use std::time::{Duration, Instant};

use mlua::Lua;

const ENTITIES: usize = 100_000;
const READS: u32 = 100_000;

#[test]
fn buffer_prototype_roundtrip() {
    let lua = Lua::new();
    let data: Vec<u8> = (0..16u32).flat_map(|i| (i as f32).to_le_bytes()).collect();
    let buf = lua.create_buffer(&data).unwrap();
    let raw = buf.read_bytes::<4>(8);
    assert_eq!(f32::from_le_bytes(raw), 2.0);
    buf.write_bytes(12, &7.0f32.to_le_bytes());
    lua.globals().set("buf", buf).unwrap();
    let value: f32 = lua.load("return buffer.readf32(buf, 12)").eval().unwrap();
    assert_eq!(value, 7.0);
}

#[test]
#[ignore]
fn bench_bridge_candidate() {
    let lua = Lua::new();
    let values: Vec<f32> = (0..ENTITIES).map(|i| (i % 1000) as f32).collect();
    let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
    lua.globals()
        .set("buf", lua.create_buffer(&bytes).unwrap())
        .unwrap();

    let ffi_values = values.clone();
    let ffi = lua
        .create_function(move |_, index: usize| {
            Ok(*ffi_values.get(index % ffi_values.len()).unwrap_or(&0.0))
        })
        .unwrap();
    lua.globals().set("ffi", ffi).unwrap();

    let table = lua.create_table_with_capacity(ENTITIES, 0).unwrap();
    for (index, value) in values.iter().enumerate() {
        table.set(index + 1, *value).unwrap();
    }
    lua.globals().set("tab", table).unwrap();

    let scripts = [
        format!(
            "local sum = 0.0; for i = 1, {READS} do sum = sum + ffi((i - 1) % {ENTITIES}) end; return sum"
        ),
        format!(
            "local sum = 0.0; for i = 1, {READS} do sum = sum + buffer.readf32(buf, ((i - 1) % {ENTITIES}) * 4) end; return sum"
        ),
        format!(
            "local sum = 0.0; for i = 1, {READS} do sum = sum + tab[((i - 1) % {ENTITIES}) + 1] end; return sum"
        ),
    ];
    let results = scripts.map(|source| {
        let function = lua.load(source).into_function().unwrap();
        let _: f64 = function.call(()).unwrap();
        let mut samples = Vec::with_capacity(5);
        for _ in 0..5 {
            let start = Instant::now();
            let _: f64 = function.call(()).unwrap();
            samples.push(start.elapsed());
        }
        samples.sort();
        samples[2].as_nanos() as f64 / f64::from(READS)
    });

    const COPY_BYTES: usize = 64 * 1024;
    const COPIES: u32 = 200;
    let payload = vec![0x5au8; COPY_BYTES];
    let start = Instant::now();
    for _ in 0..COPIES {
        let buffer = lua.create_buffer(black_box(payload.as_slice())).unwrap();
        black_box(&buffer);
    }
    let create = start.elapsed();
    let destination = lua.create_buffer_with_capacity(COPY_BYTES).unwrap();
    let start = Instant::now();
    for _ in 0..COPIES {
        destination.write_bytes(0, black_box(payload.as_slice()));
    }
    let write = start.elapsed();
    let start = Instant::now();
    for _ in 0..COPIES {
        black_box(destination.to_vec());
    }
    let read = start.elapsed();
    let mib = |duration: Duration| {
        (COPY_BYTES as f64 * f64::from(COPIES) / duration.as_secs_f64()) / (1024.0 * 1024.0)
    };

    println!(
        "bridge bench: ffi {:.1} ns/op, buffer.readf32 {:.1} ns/op, table {:.1} ns/op; \
         64KiB create {:.3} ms ({:.0} MiB/s), write {:.3} ms ({:.0} MiB/s), to_vec {:.3} ms ({:.0} MiB/s)",
        results[0],
        results[1],
        results[2],
        create.as_secs_f64() * 1000.0 / f64::from(COPIES),
        mib(create),
        write.as_secs_f64() * 1000.0 / f64::from(COPIES),
        mib(write),
        read.as_secs_f64() * 1000.0 / f64::from(COPIES),
        mib(read),
    );
}
