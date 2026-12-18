package io.github.rms0911.investtrack;

import android.content.pm.PackageInfo;
import com.getcapacitor.JSObject;
import com.getcapacitor.Plugin;
import com.getcapacitor.PluginCall;
import com.getcapacitor.PluginMethod;
import com.getcapacitor.annotation.CapacitorPlugin;

/**
 * A versão desta moldura (CLAUDE.md §120, moldura 1.4.1). A página mostra "App Android 1.4.1"
 * ao lado da versão do app. O número é o versionName que o robô grava no APK
 * (nativo/VERSAO + número da compilação, ex.: 1.4.1.12); a página fica com as três partes.
 * Só lê.
 */
@CapacitorPlugin(name = "Info")
public class InfoPlugin extends Plugin {

    @PluginMethod
    public void versao(PluginCall call) {
        JSObject r = new JSObject();
        try {
            PackageInfo pi = getContext().getPackageManager().getPackageInfo(getContext().getPackageName(), 0);
            r.put("versao", pi.versionName == null ? "" : pi.versionName);
        } catch (Exception e) {
            r.put("versao", "");
        }
        call.resolve(r);
    }
}
