#[cfg(target_os = "android")]
use jni::JNIEnv;

#[cfg(target_os = "android")]
use jni::objects::{JClass, JObject};

#[cfg(target_os = "android")]
use jni::sys::{jint, jstring};

#[cfg(target_os = "android")]
use tracing::info;

#[cfg(target_os = "android")]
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

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_lumedity_bedrock_MainActivity_nativeRenderFrame(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    info!("Starting Lumedity GPU detection");

    let report = pollster::block_on(lumedity_renderer::detect_adapters());

    info!("Lumedity GPU detection completed");

    env.new_string(report)
        .expect("Failed to create GPU report string")
        .into_raw()
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_lumedity_bedrock_MainActivity_nativeDetectGpu(
    env: JNIEnv,
    _class: JClass,
    surface: JObject,
    width: jint,
    height: jint,
) -> jstring {
    use ndk::native_window::NativeWindow;

    info!("Starting Android surface rendering");

    let result = (|| -> Result<String, String> {
        if width <= 0 || height <= 0 {
            return Err("Invalid surface dimensions".into());
        }

        let native_window =
            unsafe { NativeWindow::from_surface(env.get_native_interface(), surface.as_raw()) }
                .ok_or_else(|| "Failed to obtain Android NativeWindow".to_string())?;

        pollster::block_on(lumedity_renderer::render_android_surface(
            &native_window,
            width as u32,
            height as u32,
        ))
    })();

    let message = match result {
        Ok(report) => report,
        Err(error) => {
            info!("Android rendering failed: {}", error);
            format!("Rendering failed:\n{}", error)
        }
    };

    env.new_string(message)
        .expect("Failed to create rendering report")
        .into_raw()
}
