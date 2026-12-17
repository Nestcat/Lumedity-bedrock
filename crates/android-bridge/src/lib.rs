use jni::objects::JClass;
use jni::sys::jstring;
use jni::JNIEnv;

use tracing::info;

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_lumedity_bedrock_MainActivity_nativeInitialize(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    lumedity_diagnostics::initialize();

    info!("================================");
    info!("       LUMEDITY BEDROCK");
    info!("================================");

    lumedity_app_core::initialize();

    let message = "Lumedity Rust JNI connected successfully";

    env.new_string(message)
        .expect("Failed to create Java string")
        .into_raw()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_lumedity_bedrock_MainActivity_nativeDetectGpu(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    info!("Starting Lumedity GPU detection");

    let report = pollster::block_on(
        lumedity_renderer::detect_adapters()
    );

    info!("Lumedity GPU detection completed");

    env.new_string(report)
        .expect("Failed to create GPU report string")
        .into_raw()
}
