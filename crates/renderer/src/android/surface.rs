use ndk::native_window::NativeWindow;
use wgpu::{Adapter, Device, Instance, Queue, RenderPipeline, Surface, SurfaceConfiguration};

pub struct AndroidRenderer {
    // Surface harus dihancurkan sebelum NativeWindow.
    _surface: Surface<'static>,
    _window: NativeWindow,

    _instance: Instance,
    _adapter: Adapter,
    _device: Device,
    _queue: Queue,
    _config: SurfaceConfiguration,
    _pipeline: RenderPipeline,
}

#[cfg(target_os = "android")]
impl AndroidRenderer {
    pub async fn new(window: NativeWindow, width: u32, height: u32) -> Result<Self, String> {
        use raw_window_handle::{AndroidDisplayHandle, HasWindowHandle, RawDisplayHandle};

        if width == 0 || height == 0 {
            return Err("Invalid surface dimensions".into());
        }

        let instance = Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());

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

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                force_fallback_adapter: false,
                compatible_surface: Some(&surface),
                apply_limit_buckets: false,
            })
            .await
            .map_err(|e| format!("Adapter request failed: {e}"))?;

        let descriptor = wgpu::DeviceDescriptor {
            label: Some("Lumedity Android Device"),
            ..Default::default()
        };

        let (device, queue) = adapter
            .request_device(&descriptor)
            .await
            .map_err(|e| format!("Device request failed: {e}"))?;

        let capabilities = surface.get_capabilities(&adapter);

        let format = *capabilities
            .formats
            .first()
            .ok_or("No supported surface format")?;

        let alpha_mode = capabilities
            .alpha_modes
            .iter()
            .copied()
            .find(|mode| *mode == wgpu::CompositeAlphaMode::Opaque)
            .or_else(|| capabilities.alpha_modes.first().copied())
            .ok_or("No supported alpha mode")?;

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width,
            height,
            present_mode: wgpu::PresentMode::Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode,
            view_formats: vec![],
        };

        surface.configure(&device, &config);

        let pipeline = crate::pipeline::create_triangle_pipeline_for_format(&device, format);

        Ok(Self {
            _surface: surface,
            _window: window,
            _instance: instance,
            _adapter: adapter,
            _device: device,
            _queue: queue,
            _config: config,
            _pipeline: pipeline,
        })
    }

    pub fn render_frame(&self) -> Result<(), String> {
        let frame = match self._surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => frame,
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Timeout => {
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                return Err("Surface outdated".into());
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                return Err("Surface lost".into());
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                return Err("Surface validation error".into());
            }
        };

        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            ._device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Lumedity Frame Encoder"),
            });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Lumedity Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.02,
                            g: 0.03,
                            b: 0.08,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            render_pass.set_pipeline(&self._pipeline);
            render_pass.draw(0..3, 0..1);
        }

        self._queue.submit(Some(encoder.finish()));
        self._queue.present(frame);

        Ok(())
    }
}
