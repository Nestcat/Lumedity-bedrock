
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

public class MainActivity extends Activity {

    private static native String nativeInitialize();
    private static native String nativeDetectGpu();

    private static native String nativeRenderFrame(
        Surface surface,
        int width,
        int height
    );

    static {
        System.loadLibrary("lumedity_android_bridge");
    }

    private final Object surfaceLock = new Object();
    private Thread renderThread;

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

        TextView renderStatus = new TextView(this);
        renderStatus.setText("Waiting for Android Surface...");
        renderStatus.setTextColor(0xFFFFFFFF);
        renderStatus.setGravity(Gravity.CENTER);
        renderStatus.setTextSize(14);

        SurfaceView renderView = new SurfaceView(this);

        renderView.getHolder().addCallback(
            new SurfaceHolder.Callback() {

                @Override
                public void surfaceCreated(SurfaceHolder holder) {
                    android.util.Log.i(
                        "LumeditySurface",
                        "Surface created"
                    );
                }

                @Override
                public void surfaceChanged(
                    SurfaceHolder holder,
                    int format,
                    int width,
                    int height
                ) {
                    android.util.Log.i(
                        "LumeditySurface",
                        "Surface size: " + width + "x" + height
                    );

                    synchronized (surfaceLock) {
                        if (renderThread != null &&
                            renderThread.isAlive()) {
                            return;
                        }

                        Surface surface = holder.getSurface();

                        renderThread = new Thread(() -> {
                            String report;

                            try {
                                report = nativeRenderFrame(
                                    surface,
                                    width,
                                    height
                                );
                            } catch (Exception error) {
                                report = "Rendering failed: "
                                    + error.getMessage();
                            }

                            final String result = report;

                            runOnUiThread(() ->
                                renderStatus.setText(result)
                            );
                        }, "LumedityRenderer");

                        renderThread.start();
                    }
                }

                @Override
                public void surfaceDestroyed(SurfaceHolder holder) {
                    android.util.Log.i(
                        "LumeditySurface",
                        "Surface destroying"
                    );

                    Thread worker;

                    synchronized (surfaceLock) {
                        worker = renderThread;
                        renderThread = null;
                    }

                    if (worker != null) {
                        try {
                            worker.join();
                        } catch (InterruptedException error) {
                            Thread.currentThread().interrupt();
                        }
                    }

                    android.util.Log.i(
                        "LumeditySurface",
                        "Surface destroyed safely"
                    );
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
}
