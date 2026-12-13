// InvestTrack — a consulta das cotações POR FORA da página (CLAUDE.md §101, moldura 1.2.0).
//
// O navegador (WebView2) aplica a regra de CORS e barra o Yahoo Finance; aqui, no lado nativo,
// essa regra não existe. Para que isso não vire uma porta aberta para a página publicada falar
// com qualquer lugar, a lista de domínios é FECHADA e mora aqui (a mesma do Android):
//   · só https, só GET, só os hosts de REDE_HOSTS;
//   · sem seguir redirecionamento (um 30x não leva a outro domínio);
//   · resposta com teto de tamanho e prazo.

pub const REDE_HOSTS: [&str; 2] = ["query1.finance.yahoo.com", "query2.finance.yahoo.com"];
pub const REDE_TETO: usize = 2 * 1024 * 1024;
pub const REDE_PRAZO_S: u64 = 15;
// O endpoint do gráfico responde sem chave, mas recusa cliente sem cara de navegador.
pub const REDE_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36";

/// `https://<host da lista>/...` e nada mais: sem usuário@, sem porta, sem outro esquema.
pub fn url_ok(url: &str) -> bool {
    let Some(resto) = url.strip_prefix("https://") else { return false };
    let fim = resto.find(|c: char| c == '/' || c == '?' || c == '#').unwrap_or(resto.len());
    REDE_HOSTS.contains(&&resto[..fim])
}

#[cfg(windows)]
pub async fn get(url: &str) -> Result<(u16, String), String> {
    use std::time::Duration;
    let cli = reqwest::Client::builder()
        .timeout(Duration::from_secs(REDE_PRAZO_S))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(REDE_UA)
        .build()
        .map_err(|e| e.to_string())?;
    let r = cli
        .get(url)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|_| "A fonte não respondeu.".to_string())?;
    let status = r.status().as_u16();
    let b = r.bytes().await.map_err(|_| "A fonte não respondeu.".to_string())?;
    if b.len() > REDE_TETO {
        return Err("Resposta grande demais.".into());
    }
    Ok((status, String::from_utf8_lossy(&b).into_owned()))
}

#[cfg(not(windows))]
pub async fn get(_: &str) -> Result<(u16, String), String> {
    Err("Indisponível fora do Windows.".into())
}
