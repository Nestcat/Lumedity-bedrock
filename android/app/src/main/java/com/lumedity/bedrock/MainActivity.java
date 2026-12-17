package com.lumedity.bedrock;

import android.app.Activity;
import android.os.Bundle;
import android.view.Gravity;
import android.widget.TextView;

public class MainActivity extends Activity {

    private static native String nativeInitialize();

    static {
        try {
            System.loadLibrary("lumedity_android_bridge");
        } catch (UnsatisfiedLinkError error) {
            android.util.Log.e("Lumedity", "Native library unavailable", error);
        }
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        TextView title = new TextView(this);
        title.setTextSize(20);
        title.setTextColor(0xFFFFFFFF);
        title.setBackgroundColor(0xFF101827);
        title.setGravity(Gravity.CENTER);

        try {
            title.setText(
                "Lumedity Bedrock\n\n" + nativeInitialize()
            );
        } catch (UnsatisfiedLinkError error) {
            title.setText(
                "Lumedity Bedrock\n\nRust library not loaded"
            );
        } catch (Exception error) {
            title.setText(
                "Lumedity Bedrock\n\nInitialization failed: "
                + error.getMessage()
            );
        }

        setContentView(title);
    }
}
