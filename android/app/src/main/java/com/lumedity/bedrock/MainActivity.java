
package com.lumedity.bedrock;

import android.app.Activity;
import android.os.Bundle;
import android.view.Gravity;
import android.view.Surface;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.util.Log;

import java.util.concurrent.atomic.AtomicBoolean;

public class MainActivity extends Activity {

    private static native String nativeInitialize();

    private static native String nativeDetectGpu();

    private static native long nativeCreateRenderer(
        Surface surface,
        int width,
        int height
    );

    private static native String nativeRenderFrame(long handle);

    private static native void nativeDestroyRenderer(long handle);

    static {
        System.loadLibrary("lumedity_android_bridge");
    }

    private final Object surfaceLock = new Object();

    private Thread renderThread;

    private AtomicBoolean renderRunning;

    private TextView renderStatus;

    private static final String TAG = "LumedityRenderer";

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        LinearLayout layout = new LinearLayout(this);
        layout.setOrientation(LinearLayout.VERTICAL);
        layout.setGravity(Gravity.CENTER);
        layout.setPadding(32, 24, 32, 24);
        layout.setBackgroundColor(0xFF101827);

        TextView title = new TextView(this);
        title.setTextSize(21);
        title.setTextColor(0xFFFFFFFF);
        title.setGravity(Gravity.CENTER);

        try {
            title.setText(
                "LUMEDITY BEDROCK\n\n" + nativeInitialize()
            );
        } catch (Exception error) {
            title.setText("Rust initialization failed");
        }

        renderStatus = new TextView(this);
        renderStatus.setText("Waiting for Android Surface...");
        renderStatus.setTextColor(0xFFFFFFFF);
        renderStatus.setGravity(Gravity.CENTER);
        renderStatus.setTextSize(14);

        SurfaceView renderView = new SurfaceView(this);

        renderView.getHolder().addCallback(
            new SurfaceHolder.Callback() {

                @Override
                public void surfaceCreated(SurfaceHolder holder) {
                    Log.i(TAG, "Surface created");
                }

                @Override
                public void surfaceChanged(
                    SurfaceHolder holder,
                    int format,
                    int width,
                    int height
                ) {
                    Log.i(
                        TAG,
                        "Surface size: " + width + "x" + height
                    );

                    stopRenderer();

                    Surface surface = holder.getSurface();

                    AtomicBoolean running = new AtomicBoolean(true);

                    Thread worker = new Thread(() -> {
                        long handle = 0;

                        try {
                            handle = nativeCreateRenderer(
                                surface,
                                width,
                                height
                            );

                            if (handle == 0) {
                                showRenderStatus(
                                    "Failed to create Android renderer"
                                );
                                return;
                            }

                            Log.i(TAG, "Renderer created");

                                showRenderStatus(
                                    "Persistent renderer running\n"
                                    + "Surface: " + width + " x " + height
                            );

                            while (
                                running.get()
                                && surface.isValid()
                                && !Thread.currentThread().isInterrupted()
                            ) {
                                String error = nativeRenderFrame(handle);

                                if (error != null && !error.isEmpty()) {
                                    Log.e(TAG, error);
                                    showRenderStatus(
                                        "Rendering failed: " + error
                                    );
                                    break;
                                }
                            }

                        } catch (Exception error) {
                            Log.e(
                                TAG,
                                "Renderer thread failed",
                                error
                            );

                            showRenderStatus(
                                "Rendering failed: "
                                    + error.getMessage()
                            );

                        } finally {
                            if (handle != 0) {
                                nativeDestroyRenderer(handle);
                                Log.i(TAG, "Renderer destroyed");
                            }
                        }
                    }, "LumedityRenderer");

                    synchronized (surfaceLock) {
                        renderRunning = running;
                        renderThread = worker;
                    }

                    worker.start();
                }

                @Override
                public void surfaceDestroyed(SurfaceHolder holder) {
                    Log.i(TAG, "Surface destroying");

                    stopRenderer();

                    Log.i(TAG, "Surface destroyed safely");
                }
            }
        );

        Button gpuButton = new Button(this);
        gpuButton.setText("Detect GPU");

        TextView gpuStatus = new TextView(this);
        gpuStatus.setText("GPU detection not started");
        gpuStatus.setTextColor(0xFFFFFFFF);
        gpuStatus.setGravity(Gravity.CENTER);
        gpuStatus.setTextSize(14);

        gpuButton.setOnClickListener(view -> {
            gpuButton.setEnabled(false);
            gpuStatus.setText("GPU detection running...");

            new Thread(() -> {
                try {
                    String report = nativeDetectGpu();

                    runOnUiThread(() -> {
                        gpuStatus.setText(report);
                        gpuButton.setEnabled(true);
                    });

                } catch (Exception error) {
                    runOnUiThread(() -> {
                        gpuStatus.setText(
                            "GPU detection failed: "
                                + error.getMessage()
                        );

                        gpuButton.setEnabled(true);
                    });
                }
            }, "LumedityGPUDetection").start();
        });

        layout.addView(title);

        layout.addView(
            renderView,
            new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                0,
                1f
            )
        );

        layout.addView(renderStatus);
        layout.addView(gpuButton);
        layout.addView(gpuStatus);

        setContentView(layout);
    }

    private void stopRenderer() {
        Thread worker;

        synchronized (surfaceLock) {
            worker = renderThread;

            if (renderRunning != null) {
                renderRunning.set(false);
            }

            renderThread = null;
            renderRunning = null;
        }

        if (worker != null && worker != Thread.currentThread()) {
            try {
                worker.join();
            } catch (InterruptedException error) {
                Thread.currentThread().interrupt();
            }
        }
    }

    private void showRenderStatus(String message) {
        runOnUiThread(() -> {
            if (renderStatus != null) {
                renderStatus.setText(message);
            }
        });
    }

    @Override
    protected void onDestroy() {
        stopRenderer();
        super.onDestroy();
    }
}
