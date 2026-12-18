package com.lumedity.bedrock;

import android.app.Activity;
import android.os.Bundle;
import android.view.Gravity;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;

public class MainActivity extends Activity {

    private static native String nativeInitialize();
    private static native String nativeDetectGpu();

    static {
        System.loadLibrary("lumedity_android_bridge");
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        LinearLayout layout = new LinearLayout(this);
        layout.setOrientation(LinearLayout.VERTICAL);
        layout.setGravity(Gravity.CENTER);
        layout.setPadding(32, 32, 32, 32);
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

        Button gpuButton = new Button(this);
        gpuButton.setText("Detect GPU");

        TextView status = new TextView(this);
        status.setText("GPU detection not started");
        status.setTextColor(0xFFFFFFFF);
        status.setGravity(Gravity.CENTER);
        status.setTextSize(14);

        gpuButton.setOnClickListener(view -> {
            status.setText("GPU detection running...");
            gpuButton.setEnabled(false);

            new Thread(() -> {
                try {
                    String report = nativeDetectGpu();

                    runOnUiThread(() -> {
                        status.setText(report);
                        gpuButton.setEnabled(true);
                    });

                } catch (Exception error) {
                    runOnUiThread(() -> {
                        status.setText(
                            "GPU detection failed:\n" + error.getMessage()
                        );
                        gpuButton.setEnabled(true);
                    });
                }
            }).start();
        });

android.view.SurfaceView renderView =
    new android.view.SurfaceView(this);

renderView.getHolder().addCallback(new android.view.SurfaceHolder.Callback() {
    @Override
    public void surfaceCreated(android.view.SurfaceHolder holder) {
        android.util.Log.i("LumeditySurface", "Surface created");
    }

    @Override
    public void surfaceChanged(
        android.view.SurfaceHolder holder, int format, int width, int height
    ) {
        android.util.Log.i("LumeditySurface", "Surface size: " + width + "x" + height);
    }

    @Override
    public void surfaceDestroyed(android.view.SurfaceHolder holder) {
        android.util.Log.i("LumeditySurface", "Surface destroyed");
    }
});

layout.addView(
    renderView,
    new LinearLayout.LayoutParams(
        LinearLayout.LayoutParams.MATCH_PARENT,
        0,
        1f
    )
);

layout.addView(title);
layout.addView(gpuButton);
layout.addView(status);

setContentView(layout);

        setContentView(layout);
    }
}
