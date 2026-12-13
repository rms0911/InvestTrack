// InvestTrack — moldura do Windows (Tauri 2). CLAUDE.md §97.
//
// A janela abre o ENDEREÇO PUBLICADO (§91.2): uma publicação só atualiza Android, Windows e
// PWA; instalador novo só quando muda esta moldura. A ponte (ponte.js) apresenta à página o
// mesmo plugin "Pasta" do app Android, implementado aqui pelos comandos abaixo.
//
// A pasta escolhida é guardada DE VEZ (caminho num arquivo de configuração do app), o que torna
// possível o backup automático ao fechar. A ÚNICA coisa que esta moldura apaga são os backups
// automáticos antigos, e a trava mora AQUI (como no Java do Android, §92.3): só nome que case
// exatamente "<prefixo>_auto_AAAA-MM-DD.json", só depois de gravar o do dia, nunca o recém-gravado.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use base64::Engine;
use regex::Regex;
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, UNIX_EPOCH};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_dialog::DialogExt;

const URL_APP: &str = "https://rms0911.github.io/InvestTrack/";
const PRAZO_FECHAR_MS: u64 = 20_000;
static FECHANDO: AtomicBool = AtomicBool::new(false);

#[derive(Serialize, Debug)]
struct Erro {
    code: String,
    message: String,
}
fn erro(code: &str, message: &str) -> Erro {
    Erro { code: code.into(), message: message.into() }
}
type R = Result<Value, Erro>;

fn chave_ok(c: &str) -> bool {
    Regex::new(r"^[A-Za-z]{1,20}$").unwrap().is_match(c)
}
fn nome_ok(nome: &str) -> bool {
    if nome == "." || nome == ".." {
        return false;
    }
    Regex::new(r"^[A-Za-z0-9._ ()-]{1,120}$").unwrap().is_match(nome)
}

// ── onde as pastas escolhidas ficam guardadas ────────────────────────────────
fn arq_cfg(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("pastas.json"))
}
fn le_cfg(app: &AppHandle) -> Map<String, Value> {
    arq_cfg(app)
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}
fn grava_cfg(app: &AppHandle, m: &Map<String, Value>) -> Result<(), Erro> {
    let p = arq_cfg(app).ok_or_else(|| erro("FALHA", "Sem pasta de configuração do app."))?;
    if let Some(d) = p.parent() {
        let _ = fs::create_dir_all(d);
    }
    fs::write(&p, serde_json::to_string_pretty(&Value::Object(m.clone())).unwrap_or_default())
        .map_err(|e| erro("FALHA", &format!("Não foi possível guardar a pasta escolhida: {e}")))
}
fn pasta_de(app: &AppHandle, chave: &str) -> Result<PathBuf, Erro> {
    if !chave_ok(chave) {
        return Err(erro("CHAVE", "Chave de pasta inválida."));
    }
    let cfg = le_cfg(app);
    let p = cfg
        .get(chave)
        .and_then(|v| v.as_str())
        .ok_or_else(|| erro("SEM_PASTA", "Nenhuma pasta escolhida ainda."))?;
    let d = PathBuf::from(p);
    if !d.is_dir() {
        return Err(erro(
            "NAO_ACHOU_PASTA",
            "A pasta não foi encontrada — pode ter sido renomeada ou removida. Escolha a pasta de novo.",
        ));
    }
    Ok(d)
}
fn nome_da_pasta(d: &Path) -> String {
    d.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| d.to_string_lossy().to_string())
}
fn data_ms(p: &Path) -> Option<u64> {
    fs::metadata(p)
        .ok()?
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|d| d.as_millis() as u64)
}

// ── os comandos do plugin "Pasta" ────────────────────────────────────────────
#[tauri::command]
async fn pasta_escolher(app: AppHandle, chave: String) -> R {
    if !chave_ok(&chave) {
        return Err(erro("CHAVE", "Chave de pasta inválida."));
    }
    let escolhida = app.dialog().file().set_title("Escolha a pasta").blocking_pick_folder();
    let d = match escolhida.and_then(|f| f.into_path().ok()) {
        Some(d) => d,
        None => return Err(erro("CANCELADO", "Cancelado.")),
    };
    let mut cfg = le_cfg(&app);
    cfg.insert(chave, Value::String(d.to_string_lossy().to_string()));
    grava_cfg(&app, &cfg)?;
    Ok(json!({ "ok": true, "nome": nome_da_pasta(&d) }))
}

#[tauri::command]
fn pasta_status(app: AppHandle, chave: String) -> R {
    match pasta_de(&app, &chave) {
        Ok(d) => Ok(json!({ "ok": true, "nome": nome_da_pasta(&d) })),
        Err(_) => Ok(json!({ "ok": false })),
    }
}

// Esquecer remove a REFERÊNCIA, nunca arquivos (BACKUP_NUVEM.md §4.6).
#[tauri::command]
fn pasta_esquecer(app: AppHandle, chave: String) -> R {
    if !chave_ok(&chave) {
        return Err(erro("CHAVE", "Chave de pasta inválida."));
    }
    let mut cfg = le_cfg(&app);
    cfg.remove(&chave);
    grava_cfg(&app, &cfg)?;
    Ok(json!({}))
}

fn grava(app: &AppHandle, chave: &str, nome: &str, dados: &[u8]) -> R {
    if !nome_ok(nome) {
        return Err(erro("NOME", &format!("Nome de arquivo inválido: {nome}")));
    }
    let d = pasta_de(app, chave)?;
    let f = d.join(nome);
    fs::write(&f, dados).map_err(|e| erro("FALHA", &format!("Falha ao gravar: {e}")))?;
    let mut r = json!({ "nome": nome, "pasta": nome_da_pasta(&d) });
    if let Some(ms) = data_ms(&f) {
        r["lastModified"] = json!(ms);
    }
    Ok(r)
}

#[tauri::command]
fn pasta_gravar(app: AppHandle, chave: String, nome: String, texto: Option<String>, base64: Option<String>) -> R {
    let dados: Vec<u8> = if let Some(b) = base64 {
        base64::engine::general_purpose::STANDARD
            .decode(b.as_bytes())
            .map_err(|_| erro("VAZIO", "Conteúdo inválido."))?
    } else if let Some(t) = texto {
        t.into_bytes()
    } else {
        return Err(erro("VAZIO", "Nada para gravar."));
    };
    grava(&app, &chave, &nome, &dados)
}

// Lê um arquivo da pasta (§97: o arquivo único que o celular e o PC dividem). Só lê.
#[tauri::command]
fn pasta_ler(app: AppHandle, chave: String, nome: String) -> R {
    if !nome_ok(&nome) {
        return Err(erro("NOME", &format!("Nome de arquivo inválido: {nome}")));
    }
    let d = pasta_de(&app, &chave)?;
    let f = d.join(&nome);
    if !f.is_file() {
        return Err(erro("NAO_ACHOU", "Arquivo não encontrado."));
    }
    let texto = fs::read_to_string(&f).map_err(|e| erro("FALHA", &format!("Falha ao ler: {e}")))?;
    let mut r = json!({ "nome": nome, "texto": texto });
    if let Some(ms) = data_ms(&f) {
        r["lastModified"] = json!(ms);
    }
    Ok(r)
}

// Backup automático: grava <prefixo>_auto_<data>.json e mantém só os N mais recentes.
#[tauri::command]
fn pasta_gravar_auto(app: AppHandle, chave: String, prefixo: String, data: String, texto: String, manter: Option<i64>) -> R {
    if !Regex::new(r"^[a-z0-9_]{1,40}$").unwrap().is_match(&prefixo) {
        return Err(erro("PREFIXO", "Prefixo inválido."));
    }
    if !Regex::new(r"^\d{4}-\d{2}-\d{2}$").unwrap().is_match(&data) {
        return Err(erro("DATA", "Data inválida."));
    }
    if texto.is_empty() {
        return Err(erro("VAZIO", "Nada para gravar."));
    }
    let manter = manter.unwrap_or(3).clamp(1, 30) as usize;
    let nome = format!("{prefixo}_auto_{data}.json");
    let mut r = grava(&app, &chave, &nome, texto.as_bytes())?;

    // 🔴 A trava da exceção à regra "o app nunca apaga nada" (§92.3).
    let auto = Regex::new(&format!("^{}_auto_\\d{{4}}-\\d{{2}}-\\d{{2}}\\.json$", regex::escape(&prefixo))).unwrap();
    let d = pasta_de(&app, &chave)?;
    let mut autos: Vec<String> = fs::read_dir(&d)
        .map(|it| {
            it.filter_map(|e| e.ok())
                .filter(|e| e.path().is_file())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .filter(|n| auto.is_match(n))
                .collect()
        })
        .unwrap_or_default();
    autos.sort_by(|a, b| b.cmp(a)); // AAAA-MM-DD no nome: ordem alfabética = ordem das datas
    let mut apagados: Vec<String> = Vec::new();
    let mut nao: Vec<String> = Vec::new();
    for n in autos.iter().skip(manter) {
        if *n == nome { continue; } // nunca o que acabou de ser gravado
        match fs::remove_file(d.join(n)) {
            Ok(_) => apagados.push(n.clone()),
            Err(_) => nao.push(n.clone()),
        }
    }
    r["apagados"] = json!(apagados);
    if !nao.is_empty() {
        r["naoApagados"] = json!(nao);
    }
    Ok(r)
}

#[tauri::command]
fn fechar_ok(app: AppHandle) {
    FECHANDO.store(true, Ordering::SeqCst);
    app.exit(0);
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            pasta_escolher,
            pasta_status,
            pasta_esquecer,
            pasta_gravar,
            pasta_ler,
            pasta_gravar_auto,
            fechar_ok
        ])
        .setup(|app| {
            let url = URL_APP.parse().expect("endereço do app");
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("InvestTrack")
                .inner_size(1280.0, 860.0)
                .min_inner_size(900.0, 600.0)
                .maximized(true)
                .initialization_script(include_str!("ponte.js"))
                .build()?;
            Ok(())
        })
        .on_window_event(|janela, ev| {
            // Fechar a janela: avisa a página, que grava o backup e devolve "fechar_ok". Se a
            // página não responder (sem internet na 1ª abertura, página que não carregou), o
            // prazo fecha do mesmo jeito — o app nunca fica preso aberto.
            if let WindowEvent::CloseRequested { api, .. } = ev {
                if FECHANDO.load(Ordering::SeqCst) {
                    return;
                }
                api.prevent_close();
                let app = janela.app_handle().clone();
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.eval("if(window.__itFechar){window.__itFechar();}else if(window.__TAURI_INTERNALS__){window.__TAURI_INTERNALS__.invoke('fechar_ok');}");
                }
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(PRAZO_FECHAR_MS));
                    FECHANDO.store(true, Ordering::SeqCst);
                    app.exit(0);
                });
            }
        })
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o InvestTrack");
}
