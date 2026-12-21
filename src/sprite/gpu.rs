//! Mode 0 renderer commands at the sprite/GL compatibility boundary.

use std::{num::NonZeroU32, sync::OnceLock};

use super::{
    MAX_DRAW_QUADS, SpriteBatchEvent, SpriteBatchMaterial, SpriteBatchTextureState,
    SpriteBatchVertex, SpriteBatches, SpriteTexture,
};

const ARRAY_BUFFER: u32 = 34962;
const ELEMENT_ARRAY_BUFFER: u32 = 34963;
const STATIC_DRAW: u32 = 35044;
const STREAM_DRAW: u32 = 35040;
const TRIANGLES: u32 = 4;
const UNSIGNED_SHORT: u32 = 5123;
const STRIDE: usize = 20;

/// The three interleaved attributes consumed by a sprite draw. For client
/// data, offsets are relative to the supplied slice, never host pointers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attribute {
    pub index: u32,
    pub size: u32,
    pub data_type: u32,
    pub normalized: bool,
    pub stride: usize,
    pub offset: usize,
}

fn attributes(base: usize) -> [Attribute; 3] {
    [(0, 2, 5126, 0), (1, 2, 5126, 8), (2, 4, 5121, 16)].map(|(index, size, data_type, offset)| {
        Attribute {
            index,
            size,
            data_type,
            normalized: index == 2,
            stride: STRIDE,
            offset: base + offset,
        }
    })
}

/// A byte offset into a currently bound buffer, or client data to stage.
/// WebGL cannot draw from client memory directly; the backend must stage it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Data<'a> {
    BufferOffset(usize),
    Client(&'a [u8]),
}

/// Ordered mode 0 commands. Targets, usages, types, and primitives are GL enums.
/// Begin/End and material commands represent legacy state handling, not raw GL calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command<'a> {
    Begin,
    BindBuffer {
        target: u32,
        buffer: Option<NonZeroU32>,
    },
    BufferData {
        target: u32,
        bytes: &'a [u8],
        usage: u32,
    },
    BindTexture(SpriteTexture),
    Apply(SpriteBatchMaterial),
    DrawElements {
        mode: u32,
        count: usize,
        index_type: u32,
        indices: Data<'a>,
        vertices: Data<'a>,
        attributes: [Attribute; 3],
    },
    DrawArrays {
        mode: u32,
        first: usize,
        count: usize,
        vertices: &'a [u8],
        attributes: [Attribute; 3],
    },
    Reset(SpriteBatchMaterial),
    End,
}

/// A synchronous renderer sink. Buffer IDs must remain valid in the same GL
/// context across flushes; the backend owns their deletion. Client slices and
/// uploads must be consumed or copied before `command` returns.
pub trait Backend {
    fn create_buffer(&mut self, target: u32) -> Option<NonZeroU32>;
    fn texture_state(&mut self, texture: SpriteTexture) -> SpriteBatchTextureState;
    fn command(&mut self, command: Command<'_>);
}

#[derive(Debug, Default)]
pub(super) struct Buffers {
    vertex: Option<NonZeroU32>,
    index: Option<NonZeroU32>,
    buffered: bool,
    bytes: Vec<u8>,
}

impl SpriteBatches {
    /// Drain one batch with WAT 470 mode 0 upload and draw preparation.
    /// Only gate `1` selects indexed drawing. If either buffer is unavailable,
    /// use client indices and vertices rather than changing topology.
    pub fn flush_gpu(&mut self, handle: u32, index_gate: u8, backend: &mut impl Backend) {
        if let Some(batch) = self.batches.get_mut(&handle) {
            let indexed = index_gate == 1;
            batch.flush_events(
                indexed,
                backend,
                Backend::texture_state,
                |backend, buffers, event| {
                    buffers.emit(backend, indexed, event);
                },
            );
        }
    }

    /// Forget cached IDs after backend deletion or context loss. Keeps queued sprites.
    pub fn invalidate_gpu_buffers(&mut self) {
        for batch in self.batches.values_mut() {
            batch.gpu_buffers.vertex = None;
            batch.gpu_buffers.index = None;
            batch.gpu_buffers.buffered = false;
        }
    }
}

fn quad_indices() -> &'static [u8] {
    static INDICES: OnceLock<Vec<u8>> = OnceLock::new();
    // The original 16,384-quad table reaches u16::MAX without wrapping.
    INDICES.get_or_init(|| {
        (0..=u16::MAX / 4)
            .flat_map(|quad| [0, 1, 2, 0, 2, 3].map(|i| (quad * 4 + i).to_le_bytes()))
            .flatten()
            .collect()
    })
}

fn pack(bytes: &mut Vec<u8>, vertices: &[SpriteBatchVertex]) {
    bytes.clear();
    bytes.reserve(vertices.len() * STRIDE);
    for vertex in vertices {
        for value in vertex.xyuv {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes.extend_from_slice(&vertex.color.to_le_bytes());
    }
}

fn bind(backend: &mut impl Backend, target: u32, buffer: Option<NonZeroU32>) {
    backend.command(Command::BindBuffer { target, buffer });
}

fn unbind(backend: &mut impl Backend) {
    bind(backend, ARRAY_BUFFER, None);
    bind(backend, ELEMENT_ARRAY_BUFFER, None);
}

impl Buffers {
    fn emit(&mut self, backend: &mut impl Backend, indexed: bool, event: SpriteBatchEvent<'_>) {
        let command = match event {
            SpriteBatchEvent::Begin { vertices } => {
                backend.command(Command::Begin);
                self.buffered = false;
                if !indexed {
                    return;
                }
                if self.vertex.is_none() {
                    self.vertex = backend.create_buffer(ARRAY_BUFFER);
                }
                if self.index.is_none() {
                    self.index = backend.create_buffer(ELEMENT_ARRAY_BUFFER);
                    if self.index.is_some() {
                        bind(backend, ELEMENT_ARRAY_BUFFER, self.index);
                        backend.command(Command::BufferData {
                            target: ELEMENT_ARRAY_BUFFER,
                            bytes: quad_indices(),
                            usage: STATIC_DRAW,
                        });
                    }
                }
                pack(&mut self.bytes, vertices);
                self.buffered = self.vertex.is_some() && self.index.is_some();
                if self.buffered {
                    bind(backend, ELEMENT_ARRAY_BUFFER, self.index);
                    bind(backend, ARRAY_BUFFER, self.vertex);
                    backend.command(Command::BufferData {
                        target: ARRAY_BUFFER,
                        bytes: &self.bytes,
                        usage: STREAM_DRAW,
                    });
                } else {
                    unbind(backend);
                }
                return;
            }
            SpriteBatchEvent::Bind(texture) => Command::BindTexture(texture),
            SpriteBatchEvent::Apply(material) => Command::Apply(material),
            SpriteBatchEvent::Reset(material) => Command::Reset(material),
            SpriteBatchEvent::DrawIndexed {
                first_vertex,
                index_count,
            } => {
                debug_assert!(index_count <= MAX_DRAW_QUADS * 6);
                let base = first_vertex * STRIDE;
                let (vertices, indices, attribute_base) = if self.buffered {
                    (Data::BufferOffset(base), Data::BufferOffset(0), base)
                } else {
                    let len = index_count / 6 * 4 * STRIDE;
                    (
                        Data::Client(&self.bytes[base..base + len]),
                        Data::Client(&quad_indices()[..index_count * 2]),
                        0,
                    )
                };
                Command::DrawElements {
                    mode: TRIANGLES,
                    count: index_count,
                    index_type: UNSIGNED_SHORT,
                    indices,
                    vertices,
                    attributes: attributes(attribute_base),
                }
            }
            SpriteBatchEvent::DrawTriangles(vertices) => {
                pack(&mut self.bytes, vertices);
                Command::DrawArrays {
                    mode: TRIANGLES,
                    first: 0,
                    count: vertices.len(),
                    vertices: &self.bytes,
                    attributes: attributes(0),
                }
            }
            SpriteBatchEvent::End => {
                if self.buffered {
                    unbind(backend);
                }
                Command::End
            }
        };
        backend.command(command);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprite::{
        AtlasSprite, FastAtlasContext, SpriteDispatch, SpriteDispatchTarget, SpriteDraw,
    };

    #[derive(Default)]
    struct Recorder {
        create: Vec<u32>,
        uploads: Vec<(u32, u32, Vec<u8>)>,
        draws: Vec<(usize, usize)>,
        allow_buffers: bool,
        client: Vec<Vec<u8>>,
    }

    impl Backend for Recorder {
        fn create_buffer(&mut self, target: u32) -> Option<NonZeroU32> {
            self.create.push(target);
            NonZeroU32::new(if self.allow_buffers { target } else { 0 })
        }

        fn texture_state(&mut self, _: SpriteTexture) -> SpriteBatchTextureState {
            SpriteBatchTextureState {
                texture_id: 7,
                texture_name_len: 0,
                flags: 0,
            }
        }

        fn command(&mut self, command: Command<'_>) {
            match command {
                Command::BufferData {
                    target,
                    usage,
                    bytes,
                } => self.uploads.push((target, usage, bytes.to_vec())),
                Command::DrawElements {
                    mode,
                    count,
                    index_type,
                    indices,
                    vertices,
                    attributes,
                } => {
                    assert_eq!((mode, count, index_type), (4, 6, 5123));
                    assert_eq!(
                        attributes.map(|a| (a.size, a.data_type, a.normalized, a.stride)),
                        [
                            (2, 5126, false, 20),
                            (2, 5126, false, 20),
                            (4, 5121, true, 20)
                        ]
                    );
                    match (indices, vertices) {
                        (Data::BufferOffset(0), Data::BufferOffset(base)) => {
                            assert_eq!(attributes.map(|a| a.offset), [base, base + 8, base + 16]);
                            self.draws.push((base, count));
                        }
                        (Data::Client(indices), Data::Client(vertices)) => {
                            assert_eq!(indices, [0, 0, 1, 0, 2, 0, 0, 0, 2, 0, 3, 0]);
                            assert_eq!(attributes.map(|a| a.offset), [0, 8, 16]);
                            self.client.push(vertices.to_vec());
                        }
                        _ => panic!("mixed indexed sources"),
                    }
                }
                Command::DrawArrays {
                    mode,
                    first,
                    count,
                    vertices,
                    attributes,
                } => {
                    assert_eq!((mode, first, count), (4, 0, 6));
                    assert_eq!(attributes.map(|a| a.offset), [0, 8, 16]);
                    self.client.push(vertices.to_vec());
                }
                _ => {}
            }
        }
    }

    fn submit(batches: &mut SpriteBatches, texture: u32) {
        let result = batches.submit(
            SpriteDraw {
                atlas: AtlasSprite {
                    position: [1.0, 2.0],
                    scale: [1.0; 2],
                    cell_size: [4.0; 2],
                    cell: [0, 0],
                    inset: 0,
                    flip: [false; 2],
                    image_size: [8; 2],
                    texture_size: [8; 2],
                    anchor: 0,
                },
                pivot: [0.0; 2],
                degrees: 0.0,
                color: 0x1234_56ff,
            },
            FastAtlasContext {
                texture_id: 7,
                texture_name_len: 0,
                max_y: 100.0,
                blend_mode: 0,
                texture_flags: 0,
                snap_gate: 0,
                grid: [[1; 2]; 2],
            },
            SpriteDispatchTarget {
                explicit_batch: (7, 0),
                default_batch: (0, 0),
                immediate_is_4789: false,
            },
            NonZeroU32::new(texture).unwrap(),
        );
        assert!(matches!(result, SpriteDispatch::AtlasBatch { .. }));
    }

    #[test]
    fn uploads_queued_geometry_and_reuses_buffer_ids() {
        let mut batches = SpriteBatches::default();
        let mut backend = Recorder {
            allow_buffers: true,
            ..Recorder::default()
        };
        batches.flush_gpu(7, 1, &mut backend);
        assert!(backend.create.is_empty());
        submit(&mut batches, 1);
        submit(&mut batches, 2);
        batches.flush_gpu(7, 1, &mut backend);
        assert_eq!(backend.create, [34962, 34963]);
        assert_eq!(backend.draws, [(0, 6), (80, 6)]);
        let (target, usage, bytes) = &backend.uploads[0];
        assert_eq!((*target, *usage, bytes.len()), (34963, 35044, 196608));
        assert_eq!(
            &bytes[bytes.len() - 12..],
            &[252, 255, 253, 255, 254, 255, 252, 255, 254, 255, 255, 255]
        );
        let (target, usage, bytes) = &backend.uploads[1];
        assert_eq!((*target, *usage, bytes.len()), (34962, 35040, 160));
        assert_eq!(
            &bytes[..20],
            &[
                0, 0, 128, 63, 0, 0, 0, 64, 0, 0, 0, 0, 0, 0, 128, 63, 0x56, 0x34, 0x12, 0xff
            ]
        );
        submit(&mut batches, 1);
        batches.flush_gpu(7, 1, &mut backend);
        batches.flush_gpu(7, 1, &mut backend);
        assert_eq!(backend.create.len(), 2);
        assert_eq!(backend.uploads.len(), 3);
        assert_eq!(backend.uploads[2].2.len(), 80);

        submit(&mut batches, 2);
        batches.invalidate_gpu_buffers();
        batches.flush_gpu(7, 1, &mut backend);
        assert_eq!(backend.create.len(), 4);
        assert_eq!(backend.uploads.len(), 5);
    }

    #[test]
    fn distinguishes_client_indices_from_expanded_triangles() {
        let mut batches = SpriteBatches::default();
        let mut backend = Recorder::default();
        submit(&mut batches, 1);
        batches.flush_gpu(7, 1, &mut backend);
        submit(&mut batches, 1);
        batches.flush_gpu(7, 2, &mut backend);
        assert_eq!(backend.create, [34962, 34963]);
        assert!(backend.uploads.is_empty());
        let [indexed, expanded] = backend.client.as_slice() else {
            panic!("expected two client draws")
        };
        assert_eq!(indexed.len(), 80);
        let expected = [0, 1, 2, 0, 2, 3]
            .into_iter()
            .flat_map(|i| &indexed[i * 20..i * 20 + 20])
            .copied()
            .collect::<Vec<_>>();
        assert_eq!(*expanded, expected);
    }
}
