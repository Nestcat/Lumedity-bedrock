use tracing::info;

fn main() {
    lumedity_diagnostics::initialize();

    info!("================================");
    info!("       LUMEDITY BEDROCK");
    info!("================================");

    info!("Project: Rust Bedrock Client");
    info!("Platform: Android ARM64");
    info!("Graphics: wgpu 31.0.1");
    info!("Status: Graphics initialization");

    lumedity_app_core::initialize();

    pollster::block_on(lumedity_renderer::detect_adapters());

    info!("Graphics adapter scan completed");
}
