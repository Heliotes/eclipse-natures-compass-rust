#!/usr/bin/env python3
"""Empacota a Bússola da Natureza Eclipse v2.2.2 (formato igual aos mods que funcionam no Starling celular).

Gera os arquivos de conteúdo (item, aba do criativo, receita, advancement,
lang, modelo, textura própria), o manifesto/Cargo e os entregáveis em
~/workspace/your_files/. Nenhum asset do mod Java original é usado.
"""
import json
import math
import zipfile
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent
OUT = Path.home() / "workspace" / "your_files"
MOD_ID = "eclipse_natures_compass"
VERSION = "2.2.2"
# Pin da build Sunrise do Starling 0.9.3/0.9.4 (celular), conferido em mods
# públicos de celular. O pin antigo (do exemplo One Block) não casava com
# o Starling dele e o Compile não avançava.
SUNRISE_PIN = "814d486a73389a36d02a4e5b1e04e43edd13a439"


def write(path: Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")


def write_json(path: Path, data) -> None:
    write(path, json.dumps(data, ensure_ascii=False, indent=2) + "\n")


def make_texture() -> Image.Image:
    """Textura pixel-art própria 32x32: bússola verde neon Eclipse."""
    size = 32
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    cx = cy = 15.5
    # aro externo neon
    for y in range(size):
        for x in range(size):
            dist = math.hypot(x - cx, y - cy)
            if 13.2 <= dist <= 15.2:
                d.point((x, y), fill=(0, 255, 140, 255))
            elif 11.4 <= dist < 13.2:
                d.point((x, y), fill=(6, 60, 38, 255))
            elif dist < 11.4:
                d.point((x, y), fill=(10, 26, 18, 255))
    # marcas cardeais
    for x, y in [(15, 1), (16, 1), (15, 30), (16, 30), (1, 15), (1, 16), (30, 15), (30, 16)]:
        d.point((x, y), fill=(230, 255, 240, 255))
    # agulha: norte verde neon, sul cinza
    for i in range(1, 11):
        width = 2 if i < 5 else 1
        for dx in range(-width + 1, width):
            d.point((15 + dx, 15 - i), fill=(57, 255, 20, 255))
            d.point((16 + dx, 16 + i), fill=(150, 160, 155, 255))
    # centro ciano
    for y in range(13, 18):
        for x in range(13, 18):
            if math.hypot(x - cx, y - cy) <= 2.4:
                d.point((x, y), fill=(0, 229, 255, 255))
    d.point((15, 15), fill=(4, 40, 30, 255))
    d.point((16, 16), fill=(4, 40, 30, 255))
    # folha decorativa no topo
    for x, y in [(22, 3), (23, 3), (23, 4), (24, 4), (24, 5), (22, 4)]:
        d.point((x, y), fill=(0, 255, 140, 255))
    return img


def main() -> None:
    assets = ROOT / "assets" / MOD_ID
    data = ROOT / "data" / MOD_ID

    # Manifesto e Cargo
    write(
        ROOT / "sunrise-mod.toml",
        f'''id = "{MOD_ID}"
name = "Bússola da Natureza Eclipse"
version = "{VERSION}"
description = "Bússola que acha biomas e mostra quantos blocos faltam. Usa na mão para abrir o menu ou digita /natureza."
authors = ["Waxen"]
license = "MIT"
homepage = "https://github.com/Heliotes/eclipse-natures-compass-rust"
issues = "https://github.com/Heliotes/eclipse-natures-compass-rust/issues"
side = "both"
api = "0.2"
capabilities = ["registries"]

[native]
game = "26.3"
sunrise = "{SUNRISE_PIN}"
mixins = "e59da9094f0c2fdda6c627fe9eff22dec6a906f0"
''',
    )
    write(
        ROOT / "Cargo.toml",
        f'''[package]
name = "mod-eclipse-natures-compass"
version = "{VERSION}"
edition = "2024"

[dependencies]
sunrise-mod-api = {{ path = ".sunrise/sdk/api/crates/sunrise-mod-api" }}
log = "0.4"
''',
    )

    # Textura + ícone
    texture = make_texture()
    texture_path = assets / "textures" / "item" / "natures_compass.png"
    texture_path.parent.mkdir(parents=True, exist_ok=True)
    texture.save(texture_path)
    icon = texture.resize((128, 128), Image.NEAREST)
    icon.save(ROOT / "icon.png")

    # Modelo e definição do item
    write_json(
        assets / "models" / "item" / "natures_compass.json",
        {
            "parent": "minecraft:item/generated",
            "textures": {"layer0": f"{MOD_ID}:item/natures_compass"},
        },
    )
    write_json(
        assets / "items" / "natures_compass.json",
        {"model": {"type": "minecraft:model", "model": f"{MOD_ID}:item/natures_compass"}},
    )

    # Lang
    write_json(
        assets / "lang" / "pt_br.json",
        {
            f"item.{MOD_ID}.natures_compass": "Bússola da Natureza Eclipse",
            f"itemGroup.{MOD_ID}.eclipse": "Bússola da Natureza Eclipse",
        },
    )
    write_json(
        assets / "lang" / "en_us.json",
        {
            f"item.{MOD_ID}.natures_compass": "Eclipse Nature Compass",
            f"itemGroup.{MOD_ID}.eclipse": "Eclipse Nature Compass",
        },
    )

    # Item (template bússola vanilla, stack 1, rara)
    write_json(
        data / "sunrise" / "item" / "natures_compass.json",
        {
            "template": "minecraft:compass",
            "max_stack_size": 1,
            "rarity": "rare",
        },
    )

    # Aba do criativo (também aparece na busca pelo nome)
    write_json(
        data / "sunrise" / "creative_tab" / "eclipse.json",
        {
            "title": f"itemGroup.{MOD_ID}.eclipse",
            "icon": f"{MOD_ID}:natures_compass",
            "items": [f"{MOD_ID}:natures_compass"],
        },
    )

    # Craft: folha / esmeralda+bússola+esmeralda / folha
    write_json(
        data / "recipe" / "natures_compass.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": [" L ", "ECE", " L "],
            # Ingrediente e string direta desde o Minecraft 1.21.2:
            # "minecraft:compass" item, "#minecraft:leaves" tag.
            # Objeto {"item": ...}/{"tag": ...} e recusado no 26.3.
            "key": {
                "L": "#minecraft:leaves",
                "E": "minecraft:emerald",
                "C": "minecraft:compass",
            },
            "result": {"id": f"{MOD_ID}:natures_compass", "count": 1},
        },
    )

    # Advancement que desbloqueia a receita no livro ao pegar bússola/esmeralda
    write_json(
        data / "advancement" / "recipes" / "tools" / "natures_compass.json",
        {
            "parent": "minecraft:recipes/root",
            "criteria": {
                "has_compass": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": "minecraft:compass"}]},
                },
                "has_emerald": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": "minecraft:emerald"}]},
                },
            },
            "requirements": [["has_compass", "has_emerald"]],
            "rewards": {"recipes": [f"{MOD_ID}:natures_compass"]},
        },
    )

    readme = f"""BÚSSOLA DA NATUREZA ECLIPSE v{VERSION} — Rust, pro celular 💚🧭
Reescrita do zero, código e textura nossos, verde neon Eclipse.

COMO INSTALAR NO CELULAR (Starling 0.9.3/0.9.4) — fluxo certo
IMPORTANTE: não é só abrir o arquivo. Tem que IMPORTAR pelo launcher,
senão o mod cai na pasta errada e o Compile não encontra ele.
1. Apaga/desliga a versão antiga (2.2.1 ou anterior) na lista de mods, se tiver.
2. No launcher do Starling, abre Mods. Cola o link do .smod na caixa
   de busca e toca em Import .smod. (Com arquivo baixado: Installed >
   + Import e escolhe o arquivo.)
3. Toca em Play pra entrar no jogo.
4. Dentro do jogo: Opções > Modificações (Mods). Marca a caixinha da
   Bússola da Natureza Eclipse pra ligar ela. IMPORTANTE: desliga
   os outros mods nativos nessa hora, porque o Compile junta todos
   os ligados numa biblioteca só e demora muito mais.
5. Toca no botão Compile (não é o aviso amarelo "Não compilado", esse
   é só um aviso). Ele pergunta se tem certeza: toca Compile de novo.
   Precisa de internet. Só com a bússola ligada deve levar poucos
   minutos; se passar de 10 minutos, fecha e abre o Starling e
   compila de novo só com ela ligada.
6. Quando terminar, toca em Restart now (reiniciar).
7. Entra num mundo Minecraft 26.3 e pega a bússola.
Se não aparecer botão Compile: o mod não foi importado pelo launcher,
volta no passo 2. Se aparecer "Compile again" em vermelho: compila de
novo (passos 5 e 6).

COMO PEGAR A BÚSSOLA
- Criativo: aba "Bússola da Natureza Eclipse" (ou busca pelo nome).
- Craft na mesa 3x3:
    [     ] [folha]   [     ]
    [esmeralda] [bússola comum] [esmeralda]
    [     ] [folha]   [     ]
  Folha de qualquer árvore, 2 esmeraldas e 1 bússola comum.
- Comando: /bussola_natureza

COMO USAR (igual ao original)
1. Usa a bússola na mão: abre o menu de escolher bioma.
2. Clica num bioma (64 biomas e páginas no menu).
3. Na tela aparece o tempo todo quantos blocos faltam, por exemplo:
   🌿 Deserto • faltam 342 blocos • direção: nordeste ↗ • X 1200 Z -850
   O número diminui conforme você anda na direção certa.
4. Chegando a 16 blocos ou menos, ela avisa que você chegou.
5. No menu também tem: info do bioma com os blocos que faltam,
   buscar pelo nome, teleportar pro bioma e resetar.

COMANDOS DE APOIO
/natureza              abre o menu
/natureza deserto      procura direto (aceita nome em português ou id,
                       ex.: /natureza minecraft:desert, qualquer bioma)
/bioma selva           mesmo que /natureza <nome>
/natureza_parar        reseta a bússola
/bussola_natureza      entrega a bússola

DIFERENÇAS DO ORIGINAL (limite do celular)
- O menu é de baú clicável do Sunrise/Starling, não a tela desenhada do Java.
- Não tem campo de busca digitada no menu: usa /natureza <nome> ou passa as páginas do menu.
- A agulha do item não gira pro bioma: quem guia é o aviso na tela com
  blocos faltando, direção e coordenadas.
- Teleportar precisa de permissão de comando no mundo.
- Bioma de outra dimensão (Nether/End) só localiza estando nela.

LIMITES HONESTOS
- O código foi compilado de verdade aqui (cargo check contra o SDK do
  pin) e a v2.2.1 compilou no Starling; a v2.2.2 corrige o formato da
  receita que o jogo recusou. Se der outro erro, manda print.
- Precisa do Starling atual (baseado no Sunrise) e da cópia legal do
  Minecraft Java 26.3. Versões antigas do Starling (.hmod/.hnmod) não
  rodam este arquivo.
- Inspirado no Nature's Compass (CurseForge); implementação, textura e
  textos são originais nossos, sem copiar código/assets do mod Java.
"""
    write(ROOT / "README.md", readme)
    write(ROOT / "LEIA-ME.txt", readme)

    # Pacotes
    OUT.mkdir(parents=True, exist_ok=True)
    package_files = [
        "sunrise-mod.toml",
        "Cargo.toml",
        "Cargo.lock",
        "icon.png",
        "README.md",
        "LICENSE",
        "src/lib.rs",
    ]
    for base in ("assets", "data"):
        for path in sorted((ROOT / base).rglob("*")):
            if path.is_file():
                package_files.append(str(path.relative_to(ROOT)))

    smod_path = OUT / "Eclipse_Natures_Compass_Rust_Celular.smod"
    with zipfile.ZipFile(smod_path, "w", zipfile.ZIP_DEFLATED) as zf:
        for rel in package_files:
            zf.write(ROOT / rel, rel)

    code_path = OUT / "Eclipse_Natures_Compass_Rust_codigo.zip"
    with zipfile.ZipFile(code_path, "w", zipfile.ZIP_DEFLATED) as zf:
        for rel in package_files + ["build_package.py"]:
            zf.write(ROOT / rel, f"bussola-natureza-rust-v2/{rel}")

    write(OUT / "Eclipse_Natures_Compass_Rust_LEIA-ME.txt", readme)
    print(f"smod: {smod_path} ({smod_path.stat().st_size} bytes, {len(package_files)} arquivos)")
    print(f"codigo: {code_path} ({code_path.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
