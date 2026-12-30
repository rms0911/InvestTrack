package io.github.rms0911.investtrack;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/** Roda no robô antes de compilar o APK (CLAUDE.md §132): o MESMO TesouroCsv, contra o site de verdade. */
class TesouroTeste {
    static int falhas = 0;
    static void t(String nome, boolean ok) { if (!ok) falhas++; System.out.println((ok ? "✓ " : "✗ ") + nome); }

    static TesouroCsv baixa(String url, List<String> v, String desde) throws Exception {
        for (int i = 0; ; i++) {
            try {
                TesouroCsv f = TesouroCsv.baixa(url, v, desde, RedeUA.UA);
                if (f.status == 200 || i == 2) return f;
            } catch (Exception e) { if (i == 2) throw e; }
            Thread.sleep(3000);
        }
    }

    public static void main(String[] a) throws Exception {
        String url = a[0];
        List<String> v = Arrays.asList("01/03/2031");
        t("endereço do app aceito", TesouroCsv.urlOk(url));
        for (String r : new String[] { "http" + url.substring(5), url + "?x=1", TesouroCsv.PREFIXO + "../x.csv", "https://example.com/a.csv", null })
            t("recusa " + r, !TesouroCsv.urlOk(r));
        t("recusa pedido malformado", !TesouroCsv.pedidoOk(Arrays.asList("1/3/2031"), "2026-10-01")
            && !TesouroCsv.pedidoOk(new ArrayList<>(), "2026-10-01") && !TesouroCsv.pedidoOk(v, "ontem") && TesouroCsv.pedidoOk(v, "2026-10-01"));
        TesouroCsv f = baixa(url, v, "2026-11-01");
        String[] l = f.texto.trim().split("\n");
        boolean so = l.length > 20 && l[0].startsWith("Tipo Titulo;Data Vencimento;Data Base;");
        for (int i = 1; i < l.length; i++) so &= l[i].split(";")[1].equals("01/03/2031");
        t("cabeçalho e só o vencimento pedido (" + l.length + " linhas)", so);
        t("para de baixar depois do período (" + f.bytes + " bytes)", f.parou && f.bytes < 8000000);
        f = baixa(url, v, "2002-01-01");
        t("arquivo inteiro (" + f.lidas + " linhas, " + f.bytes + " bytes)", !f.parou && f.lidas > 150000 && f.bytes > 12000000);
        if (falhas > 0) System.exit(1);
    }
}

class RedeUA { static final String UA = "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Mobile Safari/537.36"; }
