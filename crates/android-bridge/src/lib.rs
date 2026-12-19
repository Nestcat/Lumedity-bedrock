#[cfg(target_os = "android")]
use jni::JNIEnv;

#[cfg(target_os = "android")]
use jni::objects::{JClass, JObject};

#[cfg(target_os = "android")]
use jni::sys::{jint, jlong, jstring};

#[cfg(target_os = "android")]
use tracing::info;

#[cfg(target_os = "android")]
use lumedity_renderer::android::surface::AndroidRenderer;

// ============================================================
// INITIALIZE
// ============================================================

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

// ============================================================
// GPU DETECTION
// ============================================================

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_lumedity_bedrock_MainActivity_nativeDetectGpu(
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

// ============================================================
// CREATE PERSISTENT RENDERER
// ============================================================

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_lumedity_bedrock_MainActivity_nativeCreateRenderer(
    env: JNIEnv,
    _class: JClass,
    surface: JObject,
    width: jint,
    height: jint,
) -> jlong {
    use ndk::native_window::NativeWindow;

    info!("Creating persistent Android renderer");

    if width <= 0 || height <= 0 {
        info!("Renderer creation failed: invalid dimensions");
        return 0;
    }

    let result = (|| -> Result<AndroidRenderer, String> {
        let native_window =
            unsafe { NativeWindow::from_surface(env.get_native_interface(), surface.as_raw()) }
                .ok_or_else(|| "Failed to obtain Android NativeWindow".to_string())?;

        pollster::block_on(AndroidRenderer::new(
            native_window,
            width as u32,
            height as u32,
        ))
    })();

    match result {
        Ok(renderer) => {
            let handle = Box::into_raw(Box::new(renderer)) as jlong;

            info!("Persistent Android renderer created");

            handle
        }

        Err(error) => {
            info!("Renderer creation failed: {}", error);
            0
        }
    }
}

// ============================================================
// RENDER ONE FRAME
// ============================================================

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_lumedity_bedrock_MainActivity_nativeRenderFrame(
    env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    if handle == 0 {
        let message = "Invalid renderer handle";

        return env
            .new_string(message)
            .expect("Failed to create error string")
            .into_raw();
    }

    let renderer = unsafe { &*(handle as *const AndroidRenderer) };

    let message = match renderer.render_frame() {
        Ok(()) => String::new(),

        Err(error) => {
            info!("Android frame rendering failed: {}", error);
            error
        }
    };

    env.new_string(message)
        .expect("Failed to create rendering result string")
        .into_raw()
}

// ============================================================
// DESTROY PERSISTENT RENDERER
// ============================================================

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_lumedity_bedrock_MainActivity_nativeDestroyRenderer(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) {
    if handle == 0 {
        return;
    }

    info!("Destroying persistent Android renderer");

    unsafe {
        drop(Box::from_raw(handle as *mut AndroidRenderer));
    }

    info!("Persistent Android renderer destroyed");
}
