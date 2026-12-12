package io.github.rms0911.investtrack;

import android.os.Bundle;
import android.webkit.WebSettings;
import androidx.activity.EdgeToEdge;
import com.getcapacitor.BridgeActivity;

public class MainActivity extends BridgeActivity {

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        // O plugin das pastas (backup automático, PDFs) — registrado antes de a ponte subir.
        registerPlugin(PastaPlugin.class);
        super.onCreate(savedInstanceState);
        EdgeToEdge.enable(this);
        // O InvestTrack tem largura de projeto de 980px (<meta viewport width=980>, CLAUDE.md
        // §36.4f). O Chrome respeita essa meta; o WebView só respeita com a "wide viewport"
        // ligada. Sem isto o app abriria espremido em ~400px, como o Chrome sem o modo
        // "site para computador".
        WebSettings ws = getBridge().getWebView().getSettings();
        ws.setUseWideViewPort(true);
        ws.setLoadWithOverviewMode(true);
    }
}
