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

fn encode(vertices: &[SpriteBatchVertex]) -> String {
    let mut bytes = String::with_capacity(vertices.len() * 40);
    for vertex in vertices {
        for word in vertex
            .xyuv
            .map(f32::to_bits)
            .into_iter()
            .chain([vertex.color])
        {
            for byte in word.to_le_bytes() {
                write!(bytes, "{byte:02x}").unwrap();
            }
        }
    }
    bytes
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
    let scenes: [(&str, u8, &[_]); 8] = [
        ("empty-indexed", 1, &[]),
        ("empty-nonindexed", 0, &[]),
        ("transitions-indexed", 1, &boundaries),
        ("transitions-nonindexed", 2, &boundaries), // The gate is exactly 1.
        ("at-limit-indexed", 1, &at_limit),
        ("at-limit-nonindexed", 0, &at_limit),
        ("split-indexed", 1, &chunks),
        ("split-nonindexed", 0, &chunks),
    ];
    let mut input = String::new();
    let mut actual = Vec::new();
    let mut state_reads = 0;
    let mut draws = 0;
    let mut binds = 0;
    let mut applies = 0;
    let mut resets = 0;
    for (name, gate, runs) in scenes {
        writeln!(input, "scene {name} {gate}").unwrap();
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
        input.push_str("flush\n");
        let mut batches = SpriteBatches {
            batches: BTreeMap::from([(7, batch)]),
        };
        let trace = std::cell::RefCell::new(&mut actual);
        batches.flush(
            7,
            gate == 1,
            |t| {
                trace.borrow_mut().push(format!("state {t}"));
                state_reads += 1;
                let i = usize::try_from((t.get() - 1024) / 128).unwrap();
                let (texture_id, flags, _, texture_name_len) = textures[i];
                SpriteBatchTextureState {
                    texture_id,
                    texture_name_len,
                    flags,
                }
            },
            |event| {
                let material =
                    |tag,
                     SpriteBatchMaterial {
                         texture,
                         blend_mode,
                         color,
                     }| { format!("{tag} {texture} {blend_mode} {color}") };
                let line = match event {
                    SpriteBatchEvent::Begin { vertices } => format!("begin {}", encode(vertices)),
                    SpriteBatchEvent::Bind(t) => {
                        binds += 1;
                        format!("bind {t}")
                    }
                    SpriteBatchEvent::Apply(m) => {
                        applies += 1;
                        material("apply", m)
                    }
                    SpriteBatchEvent::Reset(m) => {
                        resets += 1;
                        material("reset", m)
                    }
                    SpriteBatchEvent::DrawIndexed {
                        first_vertex,
                        index_count,
                    } => {
                        draws += 1;
                        format!("indexed {first_vertex} {index_count}")
                    }
                    SpriteBatchEvent::DrawTriangles(vertices) => {
                        draws += 1;
                        format!("triangles {} {}", vertices.len(), encode(vertices))
                    }
                    SpriteBatchEvent::End => "end".to_owned(),
                };
                trace.borrow_mut().push(line);
            },
        );
        let drained = &batches.batches[&7];
        assert!(
            drained.runs.is_empty() && drained.vertices.is_empty(),
            "{name}"
        );
        batches.flush(
            7,
            gate == 1,
            |_| panic!("second flush queried texture state: {name}"),
            |_| panic!("second flush emitted an event: {name}"),
        );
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
    println!(
        "OK: WAT 470 mode 0, {} matching scenes ({draws} draws, {binds} binds, {applies} applies, {resets} resets, {state_reads} state reads; {} events total).",
        scenes.len(),
        actual.len() - scenes.len()
    );
}
