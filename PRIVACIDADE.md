# Política de privacidade — InvestTrack

*Vale para o InvestTrack no navegador, no Android e no Windows (inclusive o instalado pela Microsoft Store,
publicado como "InvestTrack - Gestão de Investimentos", editor Track Apps). Atualizada em 29/12/2026.*

**Resumo:** o InvestTrack não envia seus dados para o desenvolvedor. Sua carteira fica no seu aparelho e nos
backups que você mesmo escolhe. Para buscar cotações e índices, o app consulta serviços de terceiros, mandando
o código do ativo, da moeda ou do índice e, nos serviços que exigem, a chave de acesso que você cadastrou.

## Que dados o app guarda
- A carteira que você digita (ativos, quantidades, preços, proventos, operações e dados para a declaração do
  imposto de renda) e as configurações do app, inclusive as chaves de serviços de cotação que você informar.
- Tudo fica no seu aparelho, no armazenamento do próprio app ou do navegador, e nos arquivos de backup. O
  arquivo de backup contém a carteira, as configurações e essas chaves: guarde-o em lugar seguro.

## Para onde os dados vão
- **Para o desenvolvedor: nada.** Sem conta, login, servidor próprio, anúncios, rastreamento ou estatísticas.
- **Cotações e índices:** quando você atualiza as cotações ou busca um índice, o app pode consultar:

  | serviço | para quê | o que é enviado |
  |---|---|---|
  | Yahoo Finance (só nos apps de Android e Windows) | ações, FIIs e ETFs | código do ativo |
  | brapi.dev | ações, FIIs e ETFs do Brasil | código do ativo e a sua chave |
  | Alpha Vantage | ETFs da Irlanda | código do ativo e a sua chave |
  | Twelve Data | ativos dos Estados Unidos | código do ativo e a sua chave |
  | Binance | criptomoedas | código da criptomoeda |
  | AwesomeAPI | dólar e criptomoedas | código da moeda |
  | Banco Central do Brasil | CDI, Selic, IPCA e dólar (PTAX) | código da série e o período |
  | Tesouro Direto | preços dos títulos públicos | nada além do pedido da lista de preços |
  | Tesouro Transparente (só nos apps de Android e Windows, quando você toca em buscar) | histórico de preços dos títulos públicos | nada além do pedido do arquivo; os seus títulos são separados no aparelho |

  Esses serviços veem o endereço IP do aparelho, conforme as políticas deles. Quantidades, valores e operações
  **não** são enviados.
- **Teste de conexão:** ao usar um backup em pasta de nuvem, o app pode verificar se há internet em
  `gstatic.com` (Google) e `cloudflare.com`, sem enviar dados seus.
- **PDF:** o relatório é montado no seu aparelho e não é enviado. A biblioteca que gera o PDF já vem no app; se
  ela faltar, o app a baixa de `unpkg.com`.
- **Backups:** o app grava arquivos na pasta que você escolhe (no aparelho ou num serviço de nuvem seu, como o
  Google Drive), sob as regras desse serviço.

## Recursos do sistema
- **Windows Hello, digital ou PIN:** conferidos pelo próprio sistema; o app só recebe se foi confirmado ou não.
- **Avisos:** agendados e mostrados no próprio aparelho.

## O que a hospedagem pode registrar
O app é carregado de `https://rms0911.github.io/InvestTrack/` (GitHub Pages). O GitHub pode registrar dados
técnicos de acesso, como o IP, conforme a política dele. Esses registros não incluem a sua carteira.

## Como apagar
Pelo próprio app (Configurações › Área de risco), desinstalando o app com a opção de apagar os dados ou limpando
os dados do navegador. Os arquivos de backup são seus: apague-os da pasta onde estão.

## Crianças
O app não é direcionado a crianças.

## Contato
Dúvidas: abra uma questão em `https://github.com/rms0911/InvestTrack/issues`. A página é pública: não escreva
nela dados da sua carteira.

---

# Privacy policy — InvestTrack (English)

InvestTrack sends no portfolio data to the developer. Data stays on your device and in the backups you choose.
To fetch quotes and indices, the app may query Yahoo Finance (Android and Windows apps only), brapi.dev, Alpha
Vantage, Twelve Data, Binance, AwesomeAPI, Banco Central do Brasil and Tesouro Direto. It sends only the ticker,
currency or series code and, where the service requires one (brapi.dev, Alpha Vantage, Twelve Data), the API key
you entered. Those services see your IP address under their own policies. Quantities, amounts and transactions are
not sent. When a cloud folder backup is used, the app may check connectivity at gstatic.com and cloudflare.com.
PDF reports are built on your device; the PDF library ships with the app and is downloaded from unpkg.com only if
it is missing. No account, ads, tracking or analytics. Windows Hello, fingerprint and PIN are verified by the
operating system. The app is hosted on GitHub Pages, which may log technical access data. To delete your data, use
Settings › Danger zone (Área de risco) in the app or uninstall it and remove its data; backup files are yours to
delete.
