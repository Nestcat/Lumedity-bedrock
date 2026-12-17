use tracing::info;

fn main() {
    lumedity_diagnostics::initialize();

    info!("================================");
    info!("       LUMEDITY BEDROCK");
    info!("================================");

    info!("Project: Rust Bedrock Client");
    info!("Platform: Android ARM64");
    info!("Graphics: wgpu (planned)");
    info!("Status: Foundation initialized");

    lumedity_app_core::initialize();
}
