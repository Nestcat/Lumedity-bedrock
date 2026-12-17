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
    gpu.name,
    gpu.backend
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
