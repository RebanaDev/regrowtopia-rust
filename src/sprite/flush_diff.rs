use super::*;
use std::{
    fmt::Write as _,
    io::Write as _,
    path::PathBuf,
    process::{Command, Stdio},
};

const COLOR: u32 = 0x8070_6050;
const OTHER: u32 = 0xfe12_3456;
const MISSING: i32 = 2_000_000_000;

fn texture(index: usize) -> SpriteTexture {
    SpriteTexture::new(1024 + u32::try_from(index).unwrap() * 128).unwrap()
}

type TextureFixture = (i32, u8, i32, i32);

fn hex(bytes: &[u8]) -> String {
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(encoded, "{byte:02x}").unwrap();
    }
    encoded
}

fn attributes(values: [gpu::Attribute; 3]) -> String {
    values
        .map(|a| {
            format!(
                "{},{},{},{},{},{}",
                a.index,
                a.size,
                a.data_type,
                u8::from(a.normalized),
                a.stride,
                a.offset
            )
        })
        .join(" ")
}

fn data(data: gpu::Data<'_>) -> String {
    match data {
        gpu::Data::BufferOffset(offset) => format!("offset:{offset}"),
        gpu::Data::Client(bytes) => hex(bytes),
    }
}

struct Trace<'a> {
    lines: &'a mut Vec<String>,
    textures: &'a [TextureFixture],
    allowed: u8,
}

impl gpu::Backend for Trace<'_> {
    fn create_buffer(&mut self, target: u32) -> Option<NonZeroU32> {
        self.lines.push(format!("create {target}"));
        let kind = if target == 34962 { 1 } else { 2 };
        NonZeroU32::new(if self.allowed & kind != 0 {
            100 + u32::from(kind)
        } else {
            0
        })
    }

    fn texture_state(&mut self, texture: SpriteTexture) -> SpriteBatchTextureState {
        self.lines.push(format!("state {texture}"));
        let i = ((texture.get() - 1024) / 128) as usize;
        let (texture_id, flags, _, texture_name_len) = self.textures[i];
        SpriteBatchTextureState {
            texture_id,
            flags,
            texture_name_len,
        }
    }

    fn command(&mut self, command: gpu::Command<'_>) {
        use gpu::Command::*;
        let material =
            |tag,
             SpriteBatchMaterial {
                 texture,
                 blend_mode,
                 color,
             }| { format!("{tag} {texture} {blend_mode} {color}") };
        self.lines.push(match command {
            Begin => "begin".to_owned(),
            BindTexture(t) => format!("bind {t}"),
            Apply(m) => material("apply", m),
            Reset(m) => material("reset", m),
            BindBuffer { target, buffer } => {
                format!("buffer {target} {}", buffer.map_or(0, NonZeroU32::get))
            }
            BufferData {
                target,
                bytes,
                usage,
            } => format!("upload {target} {usage} {}", hex(bytes)),
            DrawElements {
                mode,
                count,
                index_type,
                indices,
                vertices,
                attributes: layout,
            } => {
                format!(
                    "elements {mode} {count} {index_type} {} {} {}",
                    attributes(layout),
                    data(vertices),
                    data(indices)
                )
            }
            DrawArrays {
                mode,
                first,
                count,
                vertices,
                attributes: layout,
            } => {
                format!(
                    "arrays {mode} {first} {count} {} {}",
                    attributes(layout),
                    hex(vertices)
                )
            }
            End => "end".to_owned(),
        });
    }
}

#[test]
#[ignore = "requires Node.js, wat2wasm, and the original WAT; run by verify-wasm.mjs --original-wat"]
fn wat_470_mode_0_trace_matches_rust() {
    // Texture handles can share a GPU ID. The sentinel is reusable with a
    // nonempty inline or heap-backed name, but not with an empty name.
    // Live blend values intentionally differ from the queued values.
    let textures = [
        (7, 0x02, 31, 0),
        (7, 0x02, 32, 0),
        (8, 0x82, 33, 0),
        (MISSING, 0x02, 34, 0),
        (MISSING, 0x02, 35, 3),
        (MISSING, 0x02, 36, 30),
    ];
    // (Texture index, queued blend, quad count, first vertex color.)
    let boundaries = [
        (0, 2, 2, COLOR),
        (1, 2, 1, COLOR), // Same material; still binds and draws separately.
        (0, 2, 1, OTHER), // Only the first vertex color changes.
        (0, 1, 1, OTHER), // Blend changes on the same texture.
        (2, 1, 1, OTHER), // Only the high bit of the flags changes.
        (1, 1, 1, OTHER),
        (3, 1, 1, OTHER), // The next texture is missing.
        (4, 1, 1, OTHER), // The previous texture is missing.
        (5, 1, 1, OTHER), // Reuse across inline and heap-backed names.
        (1, 1, 1, OTHER),
    ];
    let at_limit = [(0, 2, 16_384, COLOR)];
    let chunks = [(1, 2, 1, COLOR), (0, 2, 16_385, COLOR), (1, 2, 1, COLOR)];
    // (Name, index gate, successful buffer creation mask, flush rounds, runs.)
    let scenes: [(_, _, _, _, &[_]); 12] = [
        ("empty-indexed", 1, 3, 1, &[]),
        ("empty-nonindexed", 0, 3, 1, &[]),
        ("transitions-indexed", 1, 3, 2, &boundaries),
        ("transitions-nonindexed", 2, 3, 1, &boundaries),
        ("at-limit-indexed", 1, 3, 1, &at_limit),
        ("at-limit-nonindexed", 0, 3, 1, &at_limit),
        ("split-indexed", 1, 3, 1, &chunks),
        ("split-nonindexed", 0, 3, 1, &chunks),
        ("split-client-indexed", 1, 0, 1, &chunks),
        ("only-vertex-then-retry", 1, 1, 2, &boundaries),
        ("only-index-then-retry", 1, 2, 2, &boundaries),
        ("neither-buffer-then-retry", 1, 0, 2, &boundaries),
    ];
    let mut input = String::new();
    let mut actual = Vec::new();
    for (name, gate, allowed, rounds, runs) in scenes {
        writeln!(input, "scene {name} {gate} {allowed}").unwrap();
        actual.push(format!("scene {name}"));
        for (i, (id, flags, live_blend, name_len)) in textures.into_iter().enumerate() {
            writeln!(
                input,
                "texture {} {id} {flags} {live_blend} {name_len}",
                texture(i)
            )
            .unwrap();
        }
        // Seed identical post-submit records. Other tests cover geometry and
        // coalescing on submit; this trace isolates flush.
        let mut batch = SpriteBatch::default();
        for &(i, blend_mode, quads, color) in runs {
            writeln!(input, "run {} {blend_mode} {quads} {color}", texture(i)).unwrap();
            batch.runs.push(SpriteBatchRun {
                texture: texture(i),
                blend_mode,
                vertex_count: quads * 4,
            });
            for v in 0..quads * 4 {
                let index = u32::try_from(batch.vertices.len()).unwrap();
                let xyuv =
                    [0, 1, 2, 3].map(|field| f32::from_bits(0x3f80_0000 ^ (index * 4 + field)));
                batch.vertices.push(SpriteBatchVertex {
                    xyuv,
                    color: color ^ u32::try_from(v / 4).unwrap(),
                });
            }
        }
        writeln!(input, "flush {rounds}").unwrap();
        let mut batches = SpriteBatches::default();
        let mut trace = Trace {
            lines: &mut actual,
            textures: &textures,
            allowed,
        };
        for round in 0..rounds {
            let queued = batches.batches.entry(7).or_default();
            queued
                .runs
                .extend(batch.runs.iter().map(|run| SpriteBatchRun { ..*run }));
            queued.vertices.extend_from_slice(&batch.vertices);
            if round > 0 {
                trace.allowed = 3;
            }
            batches.flush_gpu(7, gate, &mut trace);
            let drained = &batches.batches[&7];
            assert!(
                drained.runs.is_empty() && drained.vertices.is_empty(),
                "{name}"
            );
            let len = trace.lines.len();
            batches.flush_gpu(7, gate, &mut trace);
            assert_eq!(
                trace.lines.len(),
                len,
                "second flush must be silent: {name}"
            );
        }
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let wat = std::env::var_os("REGROWTOPIA_ORIGINAL_WAT")
        .map_or_else(|| root.join("../decompiled/regrowtopia.wat"), PathBuf::from);
    let mut oracle = Command::new("node")
        .arg(root.join("scripts/trace-sprite-flush.mjs"))
        .arg(wat)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("Node.js is required for the WAT 470 oracle");
    let mut stdin = oracle.stdin.take().unwrap();
    // Drain stdout while feeding stdin so large traces cannot block the two pipes.
    let (output, write_result) = std::thread::scope(|scope| {
        let writer = scope.spawn(move || stdin.write_all(input.as_bytes()));
        (oracle.wait_with_output().unwrap(), writer.join().unwrap())
    });
    assert!(
        output.status.success(),
        "WAT 470 oracle failed: {}",
        output.status
    );
    write_result.expect("could not send fixtures to the WAT 470 oracle");
    let oracle_text = String::from_utf8(output.stdout).unwrap();
    let expected = oracle_text.lines().collect::<Vec<_>>();
    let mut scene = "";
    for (i, (wat, rust)) in expected.iter().zip(&actual).enumerate() {
        if let Some(name) = wat.strip_prefix("scene ") {
            scene = name;
        }
        if *wat != rust {
            let offset = wat
                .bytes()
                .zip(rust.bytes())
                .position(|(a, b)| a != b)
                .unwrap_or(wat.len().min(rust.len()));
            let start = offset.saturating_sub(24);
            let excerpt = |line: &str| line[start..line.len().min(offset + 48)].to_owned();
            panic!(
                "WAT 470, {scene}, record {i}, byte {offset}: WAT {:?}, Rust {:?}",
                excerpt(wat),
                excerpt(rust)
            );
        }
    }
    assert_eq!(
        actual.len(),
        expected.len(),
        "WAT 470 trace length after {scene}"
    );
    let draws = actual
        .iter()
        .filter(|s| s.starts_with("elements ") || s.starts_with("arrays "))
        .count();
    let uploads = actual.iter().filter(|s| s.starts_with("upload ")).count();
    println!(
        "OK: WAT 470 mode 0, {} matching scenes ({draws} draws, {uploads} uploads; {} events total).",
        scenes.len(),
        actual.len() - scenes.len()
    );
}
