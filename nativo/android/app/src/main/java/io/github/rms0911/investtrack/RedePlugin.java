package io.github.rms0911.investtrack;

import com.getcapacitor.JSObject;
import com.getcapacitor.Plugin;
import com.getcapacitor.PluginCall;
import com.getcapacitor.PluginMethod;
import com.getcapacitor.annotation.CapacitorPlugin;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URI;
import java.nio.charset.StandardCharsets;

/**
 * A consulta das cotações POR FORA da página (CLAUDE.md §101, moldura 1.4.0).
 *
 * O WebView aplica a regra de CORS e barra o Yahoo Finance; aqui, no lado nativo, ela não existe.
 * Para isso não virar uma porta aberta para a página publicada falar com qualquer lugar, a lista
 * de domínios é FECHADA e mora aqui (a mesma do Windows, rede.rs):
 *   · só https, só GET, só os hosts de HOSTS, sem usuário@ e sem porta;
 *   · sem seguir redirecionamento (um 30x não leva a outro domínio);
 *   · resposta com teto de tamanho e prazo.
 */
@CapacitorPlugin(name = "Rede")
public class RedePlugin extends Plugin {

    static final String[] HOSTS = { "query1.finance.yahoo.com", "query2.finance.yahoo.com" };
    static final int TETO = 2 * 1024 * 1024;
    static final int PRAZO_MS = 15000;
    // O endpoint do gráfico responde sem chave, mas recusa cliente sem cara de navegador.
    static final String UA =
        "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Mobile Safari/537.36";

    static boolean urlOk(String url) {
        if (url == null || !url.startsWith("https://")) return false;
        try {
            URI u = new URI(url);
            if (!"https".equals(u.getScheme()) || u.getRawUserInfo() != null || u.getPort() != -1) return false;
            String h = u.getHost();
            if (h == null) return false;
            for (String ok : HOSTS) if (ok.equals(h)) return true;
            return false;
        } catch (Exception e) {
            return false;
        }
    }

    @PluginMethod
    public void get(final PluginCall call) {
        final String url = call.getString("url");
        if (!urlOk(url)) {
            call.reject("Endereço não permitido.", "PROIBIDO");
            return;
        }
        new Thread(() -> {
            HttpURLConnection c = null;
            try {
                c = (HttpURLConnection) new URI(url).toURL().openConnection();
                c.setInstanceFollowRedirects(false);
                c.setRequestMethod("GET");
                c.setConnectTimeout(PRAZO_MS);
                c.setReadTimeout(PRAZO_MS);
                c.setUseCaches(false);
                c.setRequestProperty("User-Agent", UA);
                c.setRequestProperty("Accept", "application/json");
                int status = c.getResponseCode();
                InputStream in = status >= 400 ? c.getErrorStream() : c.getInputStream();
                ByteArrayOutputStream b = new ByteArrayOutputStream();
                if (in != null) {
                    byte[] buf = new byte[16384];
                    int n;
                    while ((n = in.read(buf)) > 0) {
                        if (b.size() + n > TETO) {
                            call.reject("Resposta grande demais.", "REDE");
                            return;
                        }
                        b.write(buf, 0, n);
                    }
                    in.close();
                }
                JSObject r = new JSObject();
                r.put("status", status);
                r.put("texto", new String(b.toByteArray(), StandardCharsets.UTF_8));
                call.resolve(r);
            } catch (IOException | java.net.URISyntaxException | RuntimeException e) {
                call.reject("A fonte não respondeu.", "REDE");
            } finally {
                if (c != null) c.disconnect();
            }
        }).start();
    }
}
