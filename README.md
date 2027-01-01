BÚSSOLA DA NATUREZA ECLIPSE v2.2.2 — Rust, pro celular 💚🧭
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
