# Publicar na loja Sunrise/Starling

Preparado: `page.toml`, prints em `page/`, `Cargo.lock`, `LICENSE`,
`.github/workflows/sunrise-release.yml` (workflow oficial compartilhado
`sunrise-org/sunrise-mods/.github/workflows/release.yml@release-v1`).

## Falta só isto
1. Subir estes arquivos para o repositório público
   `Heliotes/eclipse-natures-compass-rust` (branch principal).
2. Registrar o repositório uma vez em **Submit a mod**
   (https://playsunrise.net/docs/publish-a-mod), entrando com a conta
   GitHub dona do repo e colando a URL dele.
3. Lançar a próxima versão (a tag `v2.1.0` já existe como release manual,
   então a primeira da loja deve ser uma versão nova, ex. `v2.1.1`):
   `cargo sunrise-mod release patch` na pasta do mod, ou criar a tag
   nova depois de atualizar a versão no `sunrise-mod.toml` e no `Cargo.toml`.
4. O GitHub Actions compila, assina e o registry revisa. Aprovado,
   aparece na loja/Discover e o Starling baixa pronto.

## Avisos honestos
- O `cargo sunrise-mod check` completo não rodou aqui: a ferramenta
  oficial foi baixada e a assinatura conferida, mas ela não alcança a
  rede deste ambiente para baixar o SDK do pin atual.
- O `Cargo.lock` é o mínimo (mod + `sunrise-mod-api` 0.1.0); a ferramenta
  oficial atualiza ele no lançamento. Se o registry acusar lock velho,
  rodar `cargo sunrise-mod build --update-lock` e subir o resultado.
- Os prints são prévias do menu/item, identificados como prévia nas legendas.
