package io.github.rms0911.investtrack;

import android.content.Context;
import android.net.ConnectivityManager;
import android.net.Network;
import android.net.NetworkCapabilities;
import android.os.Bundle;
import android.webkit.WebSettings;
import android.webkit.WebView;
import androidx.activity.EdgeToEdge;
import com.getcapacitor.BridgeActivity;

public class MainActivity extends BridgeActivity {

    private ConnectivityManager.NetworkCallback redeCallback;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        // O plugin das pastas (backup automático, PDFs) — registrado antes de a ponte subir.
        // O das notificações (@capacitor/local-notifications, §95) vem do npm e o Capacitor o
        // registra sozinho.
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
        acompanhaRede();
    }

    // ── §94.4: o navigator.onLine do WebView só muda quando o app chama setNetworkAvailable.
    // Sem isto, em modo avião a página acha que está on-line e só a sonda (testaConexao)
    // descobre a verdade. Aqui a moldura ouve o Android e repassa: com rede → true, sem → false.
    // A sonda da página continua valendo: ela cobre o Wi-Fi ligado mas sem internet.
    private void acompanhaRede() {
        final ConnectivityManager cm = (ConnectivityManager) getSystemService(Context.CONNECTIVITY_SERVICE);
        if (cm == null) return;
        avisaWebView(temRede(cm));
        redeCallback = new ConnectivityManager.NetworkCallback() {
            @Override
            public void onAvailable(Network network) {
                avisaWebView(true);
            }

            @Override
            public void onLost(Network network) {
                // Perder UMA rede não é ficar sem rede (o Wi-Fi cai e o 4G assume): confere.
                avisaWebView(temRede(cm));
            }
        };
        try {
            cm.registerDefaultNetworkCallback(redeCallback);
        } catch (RuntimeException e) {
            redeCallback = null;
        }
    }

    private static boolean temRede(ConnectivityManager cm) {
        try {
            Network n = cm.getActiveNetwork();
            if (n == null) return false;
            NetworkCapabilities c = cm.getNetworkCapabilities(n);
            return c != null && c.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET);
        } catch (RuntimeException e) {
            return true; // na dúvida, "tem rede": falta de conexão exige prova (§94.4)
        }
    }

    private void avisaWebView(final boolean online) {
        runOnUiThread(() -> {
            try {
                WebView wv = getBridge() == null ? null : getBridge().getWebView();
                if (wv != null) wv.setNetworkAvailable(online);
            } catch (RuntimeException e) {
                // a ponte pode já ter sido desmontada (app fechando)
            }
        });
    }

    @Override
    public void onDestroy() {
        if (redeCallback != null) {
            try {
                ConnectivityManager cm = (ConnectivityManager) getSystemService(Context.CONNECTIVITY_SERVICE);
                if (cm != null) cm.unregisterNetworkCallback(redeCallback);
            } catch (RuntimeException e) {
                // já desregistrado
            }
            redeCallback = null;
        }
        super.onDestroy();
    }
}
