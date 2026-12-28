//! What [`super::early`] saves in RAM while a list of pipelines is made, and
//! what its reads cost, without the title.
//!
//! The counts are those of two starts in the logs of a PC with 16 GB: one whose
//! warm manifest was there and one after an update, without it. The code is
//! random bytes in a file, read as the shader cache's entries are. The logs do
//! not say which pipelines share a shader, so each start is made twice: with
//! those that share one next to each other, and in random order, the worst for
//! an early release. No driver or translator runs.
//!
//! `cargo test -p larp-gpu --lib -- --ignored --exact pipeline::make::early_cost::held_while_loading --nocapture`

use std::cell::Cell;
use std::fs::File;
use std::os::windows::fs::FileExt;
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use super::super::shed_tests::translated;
use super::super::{Shader, Translated};
use super::early::Idle;
use super::{Pending, early};

struct Start {
    name: &'static str,
    /// Shaders whose code is read, and its size in all.
    shaders: usize,
    mb: usize,
    /// Pipelines that read it.
    pipelines: usize,
}

const STARTS: [Start; 2] = [
    Start { name: "with the finished list", shaders: 7050, mb: 350, pipelines: 7489 },
    Start { name: "first after an update", shaders: 14790, mb: 523, pipelines: 102_811 },
];

const POOL: usize = 64 << 20;

struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// The code of shader `i`: 1 to 2 times half the mean, from a place of its own.
fn code(pool: &File, start: &Start, i: usize) -> Vec<u8> {
    let mean = (start.mb << 20) / start.shaders;
    let mut bytes = vec![0; mean / 2 + Random(i as u64 * 7919 + 1).below(mean + 1)];
    let at = Random(i as u64 * 104_729 + 3).below(POOL - bytes.len());
    let mut done = 0;
    while done < bytes.len() {
        done += pool.seek_read(&mut bytes[done..], (at + done) as u64).unwrap();
    }
    // Two shaders are never the same.
    bytes[..8].copy_from_slice(&(i as u64).to_le_bytes());
    bytes
}

/// The most held, the most private memory in RAM over that before, how often a
/// shed one was read again, and the seconds taken.
fn run(pool: &File, start: &Start, shuffled: bool, early: bool) -> (u64, u64, u64, f64) {
    let shaders: Vec<Arc<Shader>> = (0..start.shaders)
        .map(|i| {
            let mut shader = super::super::shed_tests::shader("pixel", &(i as u64).to_le_bytes(), None, None);
            shader.translated = OnceLock::new();
            Arc::new(shader)
        })
        .collect();
    let mut random = Random(0x9e37_79b9_7f4a_7c15);
    let mut order: Vec<usize> = (0..start.pipelines).map(|i| i * start.shaders / start.pipelines).collect();
    if shuffled {
        for i in (1..order.len()).rev() {
            order.swap(i, random.below(i + 1));
        }
    }
    let list: Vec<Pending> = order.iter().map(|&i| Pending::new(vec![shaders[i].clone()], None)).collect();
    if early {
        list.iter().for_each(early::queued);
    }
    let probe = |container: &[u8], _: bool| {
        Some(code(pool, start, u64::from_le_bytes(container.try_into().unwrap()) as usize))
    };
    let shed = |shader: &Shader| shader.shed_all_if_safe_with(true, &probe);
    let (idle, held, again) = (Idle::new(), Cell::new(0u64), Cell::new(0u64));
    let (mut most, mut most_ram) = (0, 0);
    let before = crate::host::private_resident();
    let began = Instant::now();
    for (n, (p, &i)) in list.iter().zip(&order).enumerate() {
        let mut read = false;
        let t: &Translated = shaders[i]
            .translated
            .get_or_init(|| {
                read = true;
                Some(translated(code(pool, start, i), false))
            })
            .as_ref()
            .unwrap();
        let bytes = t.dxil.lock().unwrap().clone();
        if read {
            held.set(held.get() + bytes.as_ref().unwrap().len() as u64);
        }
        if bytes.is_none() {
            again.set(again.get() + 1);
            std::hint::black_box(code(pool, start, i));
        }
        most = most.max(held.get());
        drop(bytes);
        if n % 256 == 0 {
            most_ram = most_ram.max(crate::host::private_resident().saturating_sub(before));
        }
        idle.made(p);
        held.set(held.get() - idle.shed(shed).1);
    }
    most_ram = most_ram.max(crate::host::private_resident().saturating_sub(before));
    // The shed at the end, which both have.
    for shader in &shaders {
        held.set(held.get() - shed(shader).1);
    }
    assert_eq!(held.get(), 0);
    (most, most_ram, again.get(), began.elapsed().as_secs_f64())
}

#[test]
#[ignore = "reads up to 4 GB from a 64 MB file of its own and prints what is held in RAM"]
fn held_while_loading() {
    let path = std::env::temp_dir().join(format!("fireball-early-cost-{}", std::process::id()));
    let mut random = Random(42);
    let bytes: Vec<u8> = (0..POOL / 8).flat_map(|_| (random.below(usize::MAX) as u64).to_le_bytes()).collect();
    std::fs::write(&path, bytes).unwrap();
    let pool = File::open(&path).unwrap();
    println!("{:24} {:10} {:7} {:>8} {:>8} {:>10} {:>7}", "start", "sharing", "release", "held MB", "RAM MB", "read again", "s");
    for start in &STARTS {
        for shuffled in [false, true] {
            for early in [false, true, true, false] {
                let (held, ram, again, s) = run(&pool, start, shuffled, early);
                println!(
                    "{:24} {:10} {:7} {:8} {:8} {again:10} {s:7.2}",
                    start.name,
                    if shuffled { "random" } else { "together" },
                    if early { "early" } else { "at end" },
                    held >> 20,
                    ram >> 20,
                );
            }
        }
    }
    drop(pool);
    std::fs::remove_file(path).unwrap();
}
