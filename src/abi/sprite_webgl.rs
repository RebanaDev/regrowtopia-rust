//! Jembatan sinkron mode 0; hanya build `sprite-webgl` mengimpor fungsi host.

use std::{cell::RefCell, num::NonZeroU32};

use crate::sprite::{
    FastAtlasColor, FastAtlasContext, SpriteBatchTextureState, SpriteBatches, SpriteDispatch,
    SpriteDispatchTarget, SpriteDraw, SpriteTexture,
    gpu::{Attribute, Backend, Command, Data},
};

thread_local! {
    static BATCHES: RefCell<SpriteBatches> = RefCell::default();
}

// Opcode dan format argumen harus cocok dengan web/sprite-webgl.mjs.
#[repr(u32)]
#[derive(Clone, Copy)]
enum Op {
    CreateBuffer,
    TextureState,
    Begin,
    BindBuffer,
    BufferData,
    BindTexture,
    Apply,
    StageVertices,
    StageIndices,
    Attribute,
    DrawElements,
    DrawArrays,
    Reset,
    End,
}

#[link(wasm_import_module = "sprite_webgl")]
unsafe extern "C" {
    fn dispatch(op: u32, a: usize, b: usize, c: usize, d: usize, e: usize, f: usize) -> u32;
}

fn host(op: Op, [a, b, c, d, e, f]: [usize; 6]) -> u32 {
    // SAFETY: Host hanya membaca slice atau menulis area keluaran selama panggilan
    // sinkron, dan tidak masuk kembali ke ekspor antrean.
    unsafe { dispatch(op as u32, a, b, c, d, e, f) }
}

fn emit(op: Op, args: &[usize]) {
    let mut words = [0; 6];
    words[..args.len()].copy_from_slice(args);
    host(op, words);
}

fn attributes(values: [Attribute; 3]) {
    for attr in values {
        emit(
            Op::Attribute,
            &[
                attr.index as usize,
                attr.size as usize,
                attr.data_type as usize,
                usize::from(attr.normalized),
                attr.stride,
                attr.offset,
            ],
        );
    }
}

fn stage(op: Op, bytes: &[u8]) {
    emit(op, &[bytes.as_ptr().addr(), bytes.len()]);
}

struct WebGl;

impl Backend for WebGl {
    fn create_buffer(&mut self, target: u32) -> Option<NonZeroU32> {
        NonZeroU32::new(host(Op::CreateBuffer, [target as usize, 0, 0, 0, 0, 0]))
    }

    fn texture_state(&mut self, texture: SpriteTexture) -> SpriteBatchTextureState {
        let mut state = [2_000_000_000i32, 0, 0];
        host(
            Op::TextureState,
            [
                texture.get() as usize,
                state.as_mut_ptr().addr(),
                0,
                0,
                0,
                0,
            ],
        );
        SpriteBatchTextureState {
            texture_id: state[0],
            texture_name_len: state[1],
            flags: state[2] as u8,
        }
    }

    fn command(&mut self, command: Command<'_>) {
        match command {
            Command::Begin => emit(Op::Begin, &[]),
            Command::BindBuffer { target, buffer } => emit(
                Op::BindBuffer,
                &[target as usize, buffer.map_or(0, NonZeroU32::get) as usize],
            ),
            Command::BufferData {
                target,
                bytes,
                usage,
            } => emit(
                Op::BufferData,
                &[
                    target as usize,
                    bytes.as_ptr().addr(),
                    bytes.len(),
                    usage as usize,
                ],
            ),
            Command::BindTexture(texture) => emit(Op::BindTexture, &[texture.get() as usize]),
            Command::Apply(mat) | Command::Reset(mat) => emit(
                if matches!(command, Command::Apply(_)) {
                    Op::Apply
                } else {
                    Op::Reset
                },
                &[
                    mat.texture.get() as usize,
                    mat.blend_mode as usize,
                    mat.color as usize,
                ],
            ),
            Command::DrawElements {
                mode,
                count,
                index_type,
                indices,
                vertices,
                attributes: attrs,
            } => {
                if let Data::Client(bytes) = vertices {
                    stage(Op::StageVertices, bytes);
                }
                let offset = match indices {
                    Data::BufferOffset(offset) => offset,
                    Data::Client(bytes) => {
                        stage(Op::StageIndices, bytes);
                        0
                    }
                };
                // Offset simpul sudah disertakan di setiap Attribute oleh flush_gpu.
                attributes(attrs);
                emit(
                    Op::DrawElements,
                    &[mode as usize, count, index_type as usize, offset],
                );
            }
            Command::DrawArrays {
                mode,
                first,
                count,
                vertices,
                attributes: attrs,
            } => {
                stage(Op::StageVertices, vertices);
                attributes(attrs);
                emit(Op::DrawArrays, &[mode as usize, first, count]);
            }
            Command::End => emit(Op::End, &[]),
        }
    }
}

/// Antrekan dispatch atlas untuk batch dan objek tekstur nonnol. Hasil 1 berarti
/// geometri masuk antrean; 0 berarti tidak masuk. Tidak mengeksekusi jalur virtual.
#[unsafe(no_mangle)]
pub extern "C" fn sprite_webgl_submit(
    batch: u32,
    texture: u32,
    x: f32,
    y: f32,
    sx: f32,
    sy: f32,
    cw: f32,
    ch: f32,
    column: i32,
    row: i32,
    inset: i32,
    flips: u32,
    iw: i32,
    ih: i32,
    tw: i32,
    th: i32,
    anchor: i32,
    px: f32,
    py: f32,
    degrees: f32,
    color: u32,
    texture_id: i32,
    texture_name_len: i32,
    max_y: f32,
    blend_mode: i32,
    texture_flags: u32,
    snap: u32,
    batch_snap: u32,
    pixels_x: i32,
    pixels_y: i32,
    units_x: i32,
    units_y: i32,
) -> u32 {
    let Some(texture) = NonZeroU32::new(texture).filter(|_| batch != 0) else {
        return 0;
    };
    let draw = SpriteDraw {
        atlas: super::sprite_input(
            [x, y],
            [sx, sy],
            [cw, ch],
            [column, row],
            [inset, anchor],
            flips,
            [[iw, ih], [tw, th]],
        ),
        pivot: [px, py],
        degrees,
        color,
    };
    let context = FastAtlasContext {
        texture_id,
        texture_name_len,
        max_y,
        blend_mode,
        texture_flags: texture_flags as u8,
        snap_gate: snap as u8,
        grid: [[pixels_x, pixels_y], [units_x, units_y]],
    };
    let target = SpriteDispatchTarget {
        explicit_batch: (batch, batch_snap as u8),
        default_batch: (0, 0),
        immediate_is_4789: false,
    };
    let result = BATCHES.with_borrow_mut(|batches| batches.submit(draw, context, target, texture));
    u32::from(
        matches!(result, SpriteDispatch::AtlasBatch { .. })
            || matches!(result, SpriteDispatch::Fast(quad) if matches!(quad.color, FastAtlasColor::Batch(_))),
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn sprite_webgl_flush(batch: u32, index_gate: u32) {
    BATCHES.with_borrow_mut(|batches| batches.flush_gpu(batch, index_gate as u8, &mut WebGl));
}
