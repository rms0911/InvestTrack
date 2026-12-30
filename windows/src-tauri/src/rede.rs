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

// ── §132 (1.4.0): o histórico de preços do Tesouro ──────────────────────────
// Par do TesouroCsv.java do Android: mesma regra de endereço, mesmo filtro, mesma parada. O arquivo
// vem do dia mais NOVO para o mais antigo: depois de ver linhas do período e passar MARGEM linhas
// seguidas mais antigas que `desde`, a leitura para. Se a ordem mudar um dia, ele é lido inteiro.
pub const TESOURO_PREFIXO: &str = "https://www.tesourotransparente.gov.br/ckan/dataset/";
pub const TESOURO_TETO: usize = 64 * 1024 * 1024;
pub const TESOURO_PRAZO_S: u64 = 180;
const MARGEM: u32 = 2000;
const LINHA_MAX: usize = 4096;
const SAIDA_MAX: usize = 4 * 1024 * 1024;

pub fn tesouro_url_ok(url: &str) -> bool {
    let Some(r) = url.strip_prefix(TESOURO_PREFIXO) else { return false };
    r.len() <= 300
        && r.ends_with(".csv")
        && !r.contains("..")
        && r.bytes().all(|b| b.is_ascii_alphanumeric() || b"/_.-".contains(&b))
}

fn molde(s: &str, m: &str) -> bool {
    s.len() == m.len() && s.bytes().zip(m.bytes()).all(|(a, b)| if b == b'9' { a.is_ascii_digit() } else { a == b })
}
pub fn tesouro_pedido_ok(venc: &[String], desde: &str) -> bool {
    !venc.is_empty() && venc.len() <= 60 && venc.iter().all(|v| molde(v, "99/99/9999")) && molde(desde, "9999-99-99")
}

pub struct Filtro {
    venc: Vec<String>,
    desde: String,
    linha: Vec<u8>,
    velhas: u32,
    viu: bool,
    pub saida: String,
    pub lidas: u32,
    pub parou: bool,
}
impl Filtro {
    pub fn novo(venc: &[String], desde: &str) -> Self {
        Filtro { venc: venc.to_vec(), desde: desde.into(), linha: Vec::new(), velhas: 0, viu: false, saida: String::new(), lidas: 0, parou: false }
    }
    /// Recebe um pedaço do arquivo. Ok(false) = não precisa de mais nada.
    pub fn come(&mut self, b: &[u8]) -> Result<bool, ()> {
        for &x in b {
            if self.parou {
                break;
            }
            if x == b'\n' {
                self.fecha_linha()?;
            } else if self.linha.len() >= LINHA_MAX {
                return Err(());
            } else {
                self.linha.push(x);
            }
        }
        Ok(!self.parou)
    }
    fn fecha_linha(&mut self) -> Result<(), ()> {
        let l = String::from_utf8_lossy(&self.linha).trim().to_string();
        self.linha.clear();
        if l.is_empty() {
            return Ok(());
        }
        self.lidas += 1;
        if self.lidas == 1 {
            return self.guarda(&l); // o cabeçalho: a página confere as colunas
        }
        let c: Vec<&str> = l.split(';').collect();
        if c.len() < 3 || c[2].len() != 10 || !c[2].is_ascii() {
            return Ok(());
        }
        let dia = format!("{}-{}-{}", &c[2][6..], &c[2][3..5], &c[2][..2]);
        if dia < self.desde {
            if self.viu {
                self.velhas += 1;
                self.parou = self.velhas >= MARGEM;
            }
            return Ok(());
        }
        self.viu = true;
        self.velhas = 0;
        if self.venc.iter().any(|v| v == c[1]) {
            return self.guarda(&l);
        }
        Ok(())
    }
    fn guarda(&mut self, l: &str) -> Result<(), ()> {
        if self.saida.len() + l.len() > SAIDA_MAX {
            return Err(());
        }
        self.saida.push_str(l);
        self.saida.push('\n');
        Ok(())
    }
    /// A última linha pode vir sem quebra no fim.
    pub fn fim(&mut self) -> Result<(), ()> {
        if self.parou {
            return Ok(());
        }
        self.fecha_linha()
    }
}

#[cfg(windows)]
pub async fn tesouro(url: &str, venc: &[String], desde: &str) -> Result<(u16, usize, Filtro), (&'static str, &'static str)> {
    use std::time::Duration;
    const SEM: (&str, &str) = ("REDE", "O site do Tesouro não respondeu.");
    const FORMATO: (&str, &str) = ("FORMATO", "O arquivo do Tesouro veio num formato inesperado.");
    let cli = reqwest::Client::builder()
        .timeout(Duration::from_secs(TESOURO_PRAZO_S))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(REDE_UA)
        .build()
        .map_err(|_| SEM)?;
    let mut r = cli.get(url).send().await.map_err(|_| SEM)?;
    let status = r.status().as_u16();
    let mut f = Filtro::novo(venc, desde);
    let mut total = 0usize;
    if status == 200 {
        while let Some(b) = r.chunk().await.map_err(|_| SEM)? {
            total += b.len();
            if total > TESOURO_TETO {
                return Err(("REDE", "O download passou do limite."));
            }
            if !f.come(&b).map_err(|_| FORMATO)? {
                break; // já tem tudo: soltar a resposta fecha a conexão
            }
        }
        f.fim().map_err(|_| FORMATO)?;
    }
    Ok((status, total, f))
}

#[cfg(not(windows))]
pub async fn tesouro(_: &str, v: &[String], d: &str) -> Result<(u16, usize, Filtro), (&'static str, &'static str)> {
    let _ = Filtro::novo(v, d);
    Err(("REDE", "Indisponível fora do Windows."))
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn filtro() {
        let arq = std::fs::read(std::env::var("CSV").unwrap()).unwrap();
        let desde = std::env::var("DESDE").unwrap();
        let mut f = Filtro::novo(&["01/03/2031".into(), "15/08/2040".into()], &desde);
        for p in arq.chunks(std::env::var("PED").unwrap().parse().unwrap()) {
            if !f.come(p).unwrap() {
                break;
            }
        }
        f.fim().unwrap();
        std::fs::write(std::env::var("SAIDA").unwrap(), format!("{} {}\n{}", f.lidas, f.parou, f.saida)).unwrap();
    }
    #[test]
    fn regras() {
        let b = "https://www.tesourotransparente.gov.br/ckan/dataset/";
        assert!(tesouro_url_ok(&format!("{b}df-1/resource/7/download/p.csv")));
        for r in ["../x.csv", "a.json", "a.csv?x=1", "a@b/c.csv", "a%2e.csv", ".csv#.csv"] {
            assert!(!tesouro_url_ok(&format!("{b}{r}")), "{r}");
        }
        assert!(!tesouro_url_ok("https://www.tesourotransparente.gov.br.x.com/ckan/dataset/a.csv"));
        assert!(!tesouro_url_ok("http://www.tesourotransparente.gov.br/ckan/dataset/a.csv"));
        assert!(!url_ok(&format!("{b}a.csv")));
        assert!(tesouro_pedido_ok(&["01/03/2031".into()], "2026-10-01"));
        assert!(!tesouro_pedido_ok(&[], "2026-10-01") && !tesouro_pedido_ok(&["1/3/2031".into()], "2026-10-01") && !tesouro_pedido_ok(&["01/03/2031".into()], "26-10-01"));
        let mut f = Filtro::novo(&["01/03/2031".into()], "2026-10-01");
        assert!(f.come(&vec![b'x'; LINHA_MAX + 1]).is_err());
    }
}
