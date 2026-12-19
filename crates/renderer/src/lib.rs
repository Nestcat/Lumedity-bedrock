#[cfg(target_os = "android")]
pub mod android;
pub mod pipeline;

use std::sync::mpsc;

use tracing::{info, warn};

const COMPUTE_SHADER: &str = r#"
@group(0) @binding(0)
var<storage, read_write> output: array<u32>;

@compute @workgroup_size(1)
fn main() {
    output[0] = 123456789u;
}
"#;

pub async fn detect_adapters() -> String {
    let mut report = String::from("LUMEDITY GPU DETECTION\n\n");
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());

    info!("Scanning available GPU adapters...");

    let adapters = instance
        .enumerate_adapters(wgpu::Backends::VULKAN | wgpu::Backends::GL)
        .await;

    if adapters.is_empty() {
        warn!("No compatible GPU adapters found");
        report.push_str("No compatible GPU adapters found.\n");
        return report;
    }

    for (index, adapter) in adapters.iter().enumerate() {
        let gpu = adapter.get_info();

        info!("========== GPU Adapter {} ==========", index + 1);
        info!("Name: {}", gpu.name);
        info!("Backend: {:?}", gpu.backend);

        report.push_str(&format!(
            "Adapter: {}\nBackend: {:?}\n",
            gpu.name, gpu.backend
        ));

        let descriptor = wgpu::DeviceDescriptor {
            label: Some("Lumedity Bedrock Device"),
            ..Default::default()
        };

        let (device, queue) = match adapter.request_device(&descriptor).await {
            Ok(result) => result,
            Err(error) => {
                warn!("Device initialization failed: {}", error);
                continue;
            }
        };

        info!("GPU Device: INITIALIZED");
        report.push_str("Device: INITIALIZED\n");

        let triangle_passed = pipeline::test_triangle(&device, &queue);

        if triangle_passed {
            info!("GPU TRIANGLE TEST: PASSED");
        } else {
            warn!("GPU TRIANGLE TEST: FAILED");
        }
        report.push_str(&format!(
            "Triangle Test: {}\n",
            if triangle_passed { "PASSED" } else { "FAILED" }
        ));

        let storage_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Lumedity Storage Buffer"),
            size: 4,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });

        let readback_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Lumedity Readback Buffer"),
            size: 4,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Lumedity Compute Shader"),
            source: wgpu::ShaderSource::Wgsl(COMPUTE_SHADER.into()),
        });

        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("Lumedity Compute Pipeline"),
            layout: None,
            module: &shader,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Lumedity Compute Bind Group"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: storage_buffer.as_entire_binding(),
            }],
        });

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Lumedity Compute Encoder"),
        });

        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("Lumedity Compute Pass"),
                timestamp_writes: None,
            });

            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(1, 1, 1);
        }

        encoder.copy_buffer_to_buffer(&storage_buffer, 0, &readback_buffer, 0, 4);

        let submission = queue.submit(Some(encoder.finish()));

        let (sender, receiver) = mpsc::channel();

        readback_buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                let _ = sender.send(result);
            });

        match device.poll(wgpu::PollType::Wait {
            submission_index: submission,
            timeout: None,
        }) {
            Ok(_) => match receiver.recv() {
                Ok(Ok(())) => {
                    let value = match readback_buffer.slice(..).get_mapped_range() {
                        Ok(view) => {
                            let value = u32::from_le_bytes([view[0], view[1], view[2], view[3]]);

                            drop(view);
                            value
                        }
                        Err(error) => {
                            warn!("GPU Buffer Readback failed: {:?}", error);
                            readback_buffer.unmap();
                            continue;
                        }
                    };

                    readback_buffer.unmap();

                    info!("GPU Compute: COMPLETED");
                    info!("GPU Buffer Readback: {}", value);

                    if value == 123456789 {
                        info!("GPU DATA VALIDATION: PASSED");
                        report.push_str("Compute Test: PASSED\n");
                    } else {
                        warn!("GPU DATA VALIDATION: FAILED");
                        report.push_str("Compute Test: FAILED\n");
                    }
                }
                Ok(Err(error)) => {
                    warn!("GPU Buffer Mapping failed: {}", error);
                }
                Err(error) => {
                    warn!("GPU Readback channel failed: {}", error);
                }
            },
            Err(error) => {
                warn!("GPU execution wait failed: {}", error);
            }
        }
    }
    report
}

#[cfg(target_os = "android")]
pub async fn render_android_surface(
    window: &ndk::native_window::NativeWindow,
    width: u32,
    height: u32,
) -> Result<String, String> {
    use raw_window_handle::{AndroidDisplayHandle, HasWindowHandle, RawDisplayHandle};

    use tracing::{info, warn};

    if width == 0 || height == 0 {
        return Err("Invalid surface dimensions".into());
    }

    info!("Creating Android WGPU surface: {}x{}", width, height);

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());

    let raw_window = window
        .window_handle()
        .map_err(|e| format!("Window handle error: {e}"))?
        .as_raw();

    let raw_display: RawDisplayHandle = AndroidDisplayHandle::new().into();

    let surface = unsafe {
        instance.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle {
            raw_display_handle: Some(raw_display),
            raw_window_handle: raw_window,
        })
    }
    .map_err(|e| format!("Surface creation failed: {e}"))?;

    info!("Android WGPU surface: CREATED");

    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: Some(&surface),
            apply_limit_buckets: false,
        })
        .await
        .map_err(|e| format!("Adapter request failed: {e}"))?;

    let adapter_info = adapter.get_info();

    info!("Surface GPU: {}", adapter_info.name);
    info!("Surface backend: {:?}", adapter_info.backend);

    let descriptor = wgpu::DeviceDescriptor {
        label: Some("Lumedity Android Surface Device"),
        ..Default::default()
    };

    let (device, queue) = adapter
        .request_device(&descriptor)
        .await
        .map_err(|e| format!("Device request failed: {e}"))?;

    let mut config = surface
        .get_default_config(&adapter, width, height)
        .ok_or("Surface configuration unavailable")?;

    config.width = width;
    config.height = height;

    surface.configure(&device, &config);

    info!("Surface configured: {:?}", config.format);

    let pipeline = pipeline::create_triangle_pipeline_for_format(&device, config.format);

    let frame = match surface.get_current_texture() {
        wgpu::CurrentSurfaceTexture::Success(frame)
        | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,

        other => {
            warn!("Surface frame acquisition failed: {:?}", other);
            return Err(format!("Surface frame unavailable: {other:?}"));
        }
    };

    let view = frame.texture.create_view(&Default::default());

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("Lumedity Android Frame Encoder"),
    });

    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Lumedity Android Triangle Pass"),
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

    queue.submit(Some(encoder.finish()));
    queue.present(frame);

    info!("ANDROID TRIANGLE FRAME: PRESENTED");

    Ok(format!(
        "Lumedity rendered one frame successfully.\nGPU: {}\nBackend: {:?}\nResolution: {}x{}",
        adapter_info.name, adapter_info.backend, width, height,
    ))
}
