package com.lumedity.bedrock;

import android.app.Activity;
import android.os.Bundle;
import android.view.Gravity;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;

public class MainActivity extends Activity {

    private static native String nativeInitialize();
    private static native void nativeDetectGpu();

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

        gpuButton.setOnClickListener(view -> {
            status.setText("GPU detection running...");
            gpuButton.setEnabled(false);

            new Thread(() -> {
                try {
                    nativeDetectGpu();

                    runOnUiThread(() -> {
                        status.setText(
                            "GPU scan started.\nCheck Android logs."
                        );
                        gpuButton.setEnabled(true);
                    });
                } catch (Exception error) {
                    runOnUiThread(() -> {
                        status.setText("GPU detection failed");
                        gpuButton.setEnabled(true);
                    });
                }
            }).start();
        });

        layout.addView(title);
        layout.addView(gpuButton);
        layout.addView(status);

        setContentView(layout);
    }
}
