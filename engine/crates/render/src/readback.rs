use crate::{Output, RenderError};

/// RGBA8 sRGB target for snapshots and browser compositor diagnostics.
pub struct ReadbackTarget {
    size: wgpu::Extent3d,
    stride: u32,
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    buffer: wgpu::Buffer,
}

impl ReadbackTarget {
    pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

    pub fn new(device: &wgpu::Device, width: u32, height: u32) -> Result<Self, RenderError> {
        let limit = device.limits().max_texture_dimension_2d;
        if width == 0 || height == 0 || width > limit || height > limit {
            return Err(RenderError::Invalid(
                "readback dimensions exceed device limits",
            ));
        }
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let alignment = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let stride = (width * 4).div_ceil(alignment) * alignment;
        let bytes = u64::from(stride) * u64::from(height);
        if bytes > device.limits().max_buffer_size {
            return Err(RenderError::Invalid(
                "readback buffer exceeds device limits",
            ));
        }
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("offscreen readback color"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: Self::FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("offscreen readback buffer"),
            size: bytes,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Ok(Self {
            size,
            stride,
            texture,
            view,
            buffer,
        })
    }

    pub fn output(&self) -> Output<'_> {
        Output {
            view: &self.view,
            width: self.size.width,
            height: self.size.height,
        }
    }

    /// Request the next image. The host waits for the callback before reusing this target.
    pub fn read(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        callback: impl FnOnce(Result<Vec<u8>, wgpu::BufferAsyncError>) + Send + 'static,
    ) {
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            self.texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &self.buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.stride),
                    rows_per_image: Some(self.size.height),
                },
            },
            self.size,
        );
        queue.submit([encoder.finish()]);
        let buffer = self.buffer.clone();
        let stride = self.stride as usize;
        let row = self.size.width as usize * 4;
        buffer
            .clone()
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                callback(result.map(|()| {
                    let data = buffer.slice(..).get_mapped_range();
                    let mut pixels = Vec::with_capacity(data.len() / stride * row);
                    for line in data.chunks_exact(stride) {
                        pixels.extend_from_slice(&line[..row]);
                    }
                    drop(data);
                    buffer.unmap();
                    pixels
                }));
            });
    }
}
