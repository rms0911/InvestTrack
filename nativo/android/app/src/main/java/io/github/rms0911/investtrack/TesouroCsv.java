package io.github.rms0911.investtrack;

import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URI;
import java.net.URISyntaxException;
import java.nio.charset.StandardCharsets;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/**
 * O filtro do histórico de preços do Tesouro (CLAUDE.md §132, moldura 1.5.0). O arquivo tem ~15 MB e
 * 180 mil linhas; a página recebe só o cabeçalho e as linhas dos vencimentos pedidos, a partir de
 * "desde". Sem Android aqui dentro, para poder ser testado sozinho. É o par do rede.rs (Filtro).
 *
 * O arquivo vem do dia mais NOVO para o mais antigo: depois de ver linhas do período e passar
 * MARGEM linhas seguidas mais antigas que "desde", o resto não interessa e a leitura para. Se um
 * dia a ordem mudar, a margem não se completa antes da hora e o arquivo é lido inteiro.
 */
final class TesouroCsv {
    static final String PREFIXO = "https://www.tesourotransparente.gov.br/ckan/dataset/";
    static final int TETO = 64 * 1024 * 1024;
    static final long PRAZO_MS = 180000;
    static final int MARGEM = 2000;
    static final int LINHA_MAX = 4096;
    static final int SAIDA_MAX = 4 * 1024 * 1024;

    private final Set<String> vencimentos;
    private final String desde;
    private final byte[] linha = new byte[LINHA_MAX];
    private int n = 0;
    private int velhas = 0;
    private boolean viu = false;
    private final StringBuilder saida = new StringBuilder();
    int lidas = 0;
    boolean parou = false;
    int status = 0;
    long bytes = 0;
    String texto = "";

    TesouroCsv(List<String> vencimentos, String desde) {
        this.vencimentos = new HashSet<>(vencimentos);
        this.desde = desde;
    }

    /** Só o arquivo de dados do Tesouro Transparente: este site, esta pasta, .csv, sem truque no caminho. */
    static boolean urlOk(String url) {
        if (url == null || !url.startsWith(PREFIXO) || !url.endsWith(".csv") || url.contains("..")) return false;
        return url.substring(PREFIXO.length()).matches("[A-Za-z0-9/_.-]{1,300}");
    }

    static boolean pedidoOk(List<String> vencimentos, String desde) {
        if (vencimentos == null || vencimentos.isEmpty() || vencimentos.size() > 60) return false;
        for (String v : vencimentos) if (v == null || !v.matches("\\d{2}/\\d{2}/\\d{4}")) return false;
        return desde != null && desde.matches("\\d{4}-\\d{2}-\\d{2}");
    }

    /** Só GET, sem seguir redirecionamento, com teto e prazo. Quem chama já conferiu urlOk e pedidoOk. */
    static TesouroCsv baixa(String url, List<String> vencimentos, String desde, String ua) throws IOException, URISyntaxException {
        TesouroCsv f = new TesouroCsv(vencimentos, desde);
        long limite = System.currentTimeMillis() + PRAZO_MS;
        HttpURLConnection c = (HttpURLConnection) new URI(url).toURL().openConnection();
        try {
            c.setInstanceFollowRedirects(false);
            c.setRequestMethod("GET");
            c.setConnectTimeout(15000);
            c.setReadTimeout(30000);
            c.setUseCaches(false);
            c.setRequestProperty("User-Agent", ua);
            f.status = c.getResponseCode();
            if (f.status != 200) return f;
            InputStream in = c.getInputStream();
            byte[] buf = new byte[32768];
            int n;
            while ((n = in.read(buf)) > 0) {
                f.bytes += n;
                if (f.bytes > TETO || System.currentTimeMillis() > limite) throw new IOException("limite");
                if (!f.come(buf, n)) break;   // já tem tudo: o disconnect abaixo corta o resto
            }
            f.texto = f.fim();
            return f;
        } finally {
            c.disconnect();
        }
    }

    /** Recebe um pedaço do arquivo. Devolve false quando não precisa de mais nada. */
    boolean come(byte[] b, int len) {
        for (int i = 0; i < len && !parou; i++) {
            if (b[i] == '\n') fechaLinha();
            else if (n >= LINHA_MAX) throw new IllegalStateException("formato");
            else linha[n++] = b[i];
        }
        return !parou;
    }

    private void fechaLinha() {
        String l = new String(linha, 0, n, StandardCharsets.UTF_8).trim();
        n = 0;
        if (l.isEmpty()) return;
        lidas++;
        if (lidas == 1) { guarda(l); return; }   // o cabeçalho: a página confere as colunas
        String[] c = l.split(";", -1);
        if (c.length < 3 || c[2].length() != 10) return;
        String dia = c[2].substring(6) + "-" + c[2].substring(3, 5) + "-" + c[2].substring(0, 2);
        if (dia.compareTo(desde) < 0) {
            if (viu && ++velhas >= MARGEM) parou = true;
            return;
        }
        viu = true;
        velhas = 0;
        if (vencimentos.contains(c[1])) guarda(l);
    }

    private void guarda(String l) {
        if (saida.length() + l.length() > SAIDA_MAX) throw new IllegalStateException("tamanho");
        saida.append(l).append('\n');
    }

    /** A última linha pode vir sem quebra no fim. */
    String fim() {
        if (n > 0 && !parou) fechaLinha();
        return saida.toString();
    }
}
