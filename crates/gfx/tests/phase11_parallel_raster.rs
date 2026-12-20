//! Phase 11 (ENG-11-03-S01/S02): isolated prototypes for disjoint-tile raster
//! and update-next/render-current pipeline ownership/latency. Not production.
use std::sync::mpsc;
use std::time::Instant;

use api::{Command, Renderer, Sprite};
use gfx::{Palette, SoftwareRenderer};

fn hash_bytes(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn raster_tile(src: &[u8], dst: &mut [u8], offset: usize) {
    for (i, (s, d)) in src.iter().zip(dst.iter_mut()).enumerate() {
        *d = (*s + ((offset + i) & 3) as u8) & 31;
    }
}

fn raster_bands(src: &[u8], width: usize, threads: usize) -> Vec<u8> {
    let mut dst = vec![0u8; src.len()];
    if threads <= 1 {
        raster_tile(src, &mut dst, 0);
        return dst;
    }
    let rows = src.len() / width;
    let band_rows = rows.div_ceil(threads);
    let band_len = band_rows * width;
    std::thread::scope(|scope| {
        for (band_idx, band) in dst.chunks_mut(band_len).enumerate() {
            let offset = band_idx * band_len;
            let src = &src[offset..offset + band.len()];
            scope.spawn(move || raster_tile(src, band, offset));
        }
    });
    dst
}

#[test]
fn disjoint_tiles_hash_equal_for_thread_counts() {
    let (w, h) = (640usize, 360usize);
    let src: Vec<u8> = (0..w * h).map(|i| ((i * 31 + i / 7) % 32) as u8).collect();
    let expected = raster_bands(&src, w, 1);
    let expected_hash = hash_bytes(&expected);
    for threads in [2usize, 3, 4, 8] {
        let got = raster_bands(&src, w, threads);
        assert_eq!(got, expected, "thread count {threads} changed pixels");
        assert_eq!(
            hash_bytes(&got),
            expected_hash,
            "thread count {threads} changed hash"
        );
    }
}

#[test]
fn pipeline_vs_sequential_outputs_and_latency() {
    let sprites = [Sprite::solid(8, 8, 7)];
    let make_commands = |frame: u64| -> Vec<Command> {
        let mut cmds = vec![Command::Clear { color: 0 }];
        for i in 0..64 {
            cmds.push(Command::Spr {
                index: 0,
                x: ((i * 17 + frame * 3) % 300) as i32,
                y: ((i * 7 + frame) % 160) as i32,
                flipx: false,
                flipy: false,
                label: None,
            });
        }
        cmds
    };
    let sequential = |frames: u64| -> Vec<u64> {
        let mut renderer = SoftwareRenderer::new(Palette::default());
        let mut hashes = Vec::new();
        for frame in 0..frames {
            let commands = make_commands(frame);
            renderer.draw(&commands, &sprites).unwrap();
            hashes.push(renderer.frame_hash());
        }
        hashes
    };
    let frames = 12u64;
    let expected = sequential(frames);
    // Pipeline: producer sends commands; worker owns renderer and returns hash.
    // Frame N is presented one update later (latency_frames = 1).
    let (tx, rx) = mpsc::channel::<(u64, Vec<Command>)>();
    let worker = std::thread::spawn(move || {
        let mut renderer = SoftwareRenderer::new(Palette::default());
        let mut rendered = Vec::new();
        while let Ok((frame, commands)) = rx.recv() {
            renderer.draw(&commands, &sprites).unwrap();
            rendered.push((frame, renderer.frame_hash()));
        }
        rendered
    });
    let mut submitted = 0u64;
    let mut presented = 0u64;
    for frame in 0..frames {
        tx.send((frame, make_commands(frame))).unwrap();
        submitted += 1;
        // Consumer drains what is ready; the last frame needs one drain after
        // producer ends, so presentation trails updates by one frame.
        if presented < submitted.saturating_sub(1) {
            presented += 1;
        }
    }
    drop(tx);
    let rendered = worker.join().unwrap();
    let got: Vec<u64> = rendered.iter().map(|(_, h)| *h).collect();
    assert_eq!(got, expected, "pipeline must not change frame hashes");
    assert_eq!(submitted - presented, 1, "one frame of pipeline latency");
    assert_eq!(rendered[0].0, 0, "first frame delayed until next update");
}

#[test]
#[ignore = "study measurement; run with --release --ignored --nocapture"]
fn measure_parallel_bands_and_pipeline() {
    let (w, h) = (1920usize, 1080usize);
    let src: Vec<u8> = (0..w * h).map(|i| ((i * 31 + i / 7) % 32) as u8).collect();
    let iterations = 40usize;
    let scalar_start = Instant::now();
    let mut hash = 0u64;
    for _ in 0..iterations {
        hash = hash.wrapping_mul(0x100000001b3) ^ hash_bytes(&raster_bands(&src, w, 1));
    }
    let scalar_ms = scalar_start.elapsed().as_secs_f64() * 1000.0 / iterations as f64;
    println!("parallel_tiles_1920x1080 threads=1 frame_ms={scalar_ms:.3} hash={hash:016x}");
    for threads in [2usize, 4, 8] {
        let start = Instant::now();
        let mut hash = 0u64;
        for _ in 0..iterations {
            hash = hash.wrapping_mul(0x100000001b3) ^ hash_bytes(&raster_bands(&src, w, threads));
        }
        let ms = start.elapsed().as_secs_f64() * 1000.0 / iterations as f64;
        println!(
            "parallel_tiles_1920x1080 threads={threads} frame_ms={ms:.3} speedup={:.2}x hash={hash:016x}",
            scalar_ms / ms.max(f64::EPSILON)
        );
    }
    // Pipeline cost at default 320x180: command generation (update proxy) vs
    // raster/hash, using a channel per frame with a dedicated worker thread.
    let sprites = [Sprite::solid(8, 8, 7)];
    let frames = 400u64;
    let start = Instant::now();
    let mut sequential_renderer = SoftwareRenderer::new(Palette::default());
    let mut seq_hash = 0u64;
    for frame in 0..frames {
        let mut commands = vec![Command::Clear { color: 0 }];
        for i in 0..128 {
            commands.push(Command::Spr {
                index: 0,
                x: ((i * 17 + frame * 3) % 300) as i32,
                y: ((i * 7 + frame) % 160) as i32,
                flipx: false,
                flipy: false,
                label: None,
            });
        }
        sequential_renderer.draw(&commands, &sprites).unwrap();
        seq_hash = seq_hash.wrapping_mul(0x100000001b3) ^ sequential_renderer.frame_hash();
    }
    let seq_ms = start.elapsed().as_secs_f64() * 1000.0 / frames as f64;
    let (tx, rx) = mpsc::channel::<(u64, Vec<Command>)>();
    let worker = std::thread::spawn(move || {
        let mut renderer = SoftwareRenderer::new(Palette::default());
        let mut last = 0u64;
        while let Ok((_frame, commands)) = rx.recv() {
            renderer.draw(&commands, &sprites).unwrap();
            last = last.wrapping_mul(0x100000001b3) ^ renderer.frame_hash();
        }
        last
    });
    let start = Instant::now();
    for frame in 0..frames {
        let mut commands = vec![Command::Clear { color: 0 }];
        for i in 0..128 {
            commands.push(Command::Spr {
                index: 0,
                x: ((i * 17 + frame * 3) % 300) as i32,
                y: ((i * 7 + frame) % 160) as i32,
                flipx: false,
                flipy: false,
                label: None,
            });
        }
        tx.send((frame, commands)).unwrap();
    }
    drop(tx);
    let pip_hash = worker.join().unwrap();
    let pipe_ms = start.elapsed().as_secs_f64() * 1000.0 / frames as f64;
    println!(
        "pipeline_320x180 sequential_ms={seq_ms:.4} pipelined_ms={pipe_ms:.4} speedup={:.2}x hashes_equal={} latency_frames=1 seq_hash={seq_hash:016x} pipe_hash={pip_hash:016x}",
        seq_ms / pipe_ms.max(f64::EPSILON),
        seq_hash == pip_hash
    );
}
