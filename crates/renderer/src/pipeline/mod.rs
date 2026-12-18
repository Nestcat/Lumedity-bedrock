use tracing::info;

const TRIANGLE_SHADER: &str = r#"
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec3<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOutput {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>( 0.0,  0.7),
        vec2<f32>(-0.7, -0.6),
        vec2<f32>( 0.7, -0.6),
    );
    var colors = array<vec3<f32>, 3>(
        vec3<f32>(1.0, 0.0, 0.0),
        vec3<f32>(0.0, 1.0, 0.0),
        vec3<f32>(0.0, 0.0, 1.0),
    );

    var out: VertexOutput;
    out.position = vec4<f32>(positions[index], 0.0, 1.0);
    out.color = colors[index];
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(in.color, 1.0);
}
"#;

pub fn create_triangle_pipeline(device: &wgpu::Device) -> wgpu::RenderPipeline {
    create_triangle_pipeline_for_format(device, wgpu::TextureFormat::Rgba8Unorm)
}

pub fn create_triangle_pipeline_for_format(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("Lumedity Triangle Shader"),
        source: wgpu::ShaderSource::Wgsl(TRIANGLE_SHADER.into()),
    });

    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("Lumedity Triangle Pipeline"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    });

    info!("Triangle render pipeline: CREATED");
    pipeline
}

pub fn test_triangle(device: &wgpu::Device, queue: &wgpu::Queue) -> bool {
    use std::sync::mpsc;

    const WIDTH: u32 = 64;
    const HEIGHT: u32 = 64;
    // RGBA8: 64 × 4 = 256 byte per baris.
    const ROW_BYTES: u32 = WIDTH * 4;

    let pipeline = create_triangle_pipeline(device);

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Triangle Test Texture"),
        size: wgpu::Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });

    let view = texture.create_view(&Default::default());

    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Triangle Test Readback"),
        size: u64::from(ROW_BYTES) * u64::from(HEIGHT),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("Triangle Test Encoder"),
    });

    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Triangle Test Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });

        pass.set_pipeline(&pipeline);
        pass.draw(0..3, 0..1);
    }

    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(ROW_BYTES),
                rows_per_image: Some(HEIGHT),
            },
        },
        wgpu::Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
    );

    queue.submit(Some(encoder.finish()));

    let (tx, rx) = mpsc::channel();
    readback
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |result| {
            let _ = tx.send(result);
        });

    if let Err(error) = device.poll(wgpu::PollType::Wait {
        submission_index: None,
        timeout: None,
    }) {
        tracing::warn!("Triangle poll failed: {error}");
        return false;
    }

    match rx.recv() {
        Ok(Ok(())) => {}
        other => {
            tracing::warn!("Triangle mapping failed: {other:?}");
            return false;
        }
    }

    let passed = match readback.slice(..).get_mapped_range() {
        Ok(data) => {
            let center = ((HEIGHT / 2) * ROW_BYTES + (WIDTH / 2) * 4) as usize;
            let center_pixel = &data[center..center + 4];
            let corner_pixel = &data[0..4];

            info!("Triangle center RGBA: {:?}", center_pixel);
            info!("Triangle corner RGBA: {:?}", corner_pixel);

            let center_colored = center_pixel[..3].iter().any(|&v| v > 0);
            let corner_black = corner_pixel == [0, 0, 0, 255];

            if center_colored && corner_black {
                info!("TRIANGLE PIXEL TEST: PASSED");
                true
            } else {
                tracing::warn!("TRIANGLE PIXEL TEST: FAILED");
                false
            }
        }

        Err(error) => {
            tracing::warn!("Triangle readback failed: {error}");
            false
        }
    };

    readback.unmap();

    passed
}
