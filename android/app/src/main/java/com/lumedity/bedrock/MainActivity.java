package com.lumedity.bedrock;

import android.app.Activity;
import android.os.Bundle;
import android.view.Gravity;
import android.widget.TextView;

public class MainActivity extends Activity {
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        TextView title = new TextView(this);
        title.setText("Lumedity Bedrock\nAndroid shell");
        title.setTextSize(24);
        title.setTextColor(0xFFFFFFFF);
        title.setBackgroundColor(0xFF101827);
        title.setGravity(Gravity.CENTER);
        setContentView(title);
    }
}
