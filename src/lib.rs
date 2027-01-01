//! Bússola da Natureza Eclipse — implementação original em Rust (v2.0.0).
//!
//! Experiência: usar a bússola abre a tela de seleção de biomas; ao escolher,
//! o HUD (action bar) mostra continuamente quantos blocos faltam, a direção e
//! as coordenadas do alvo, até chegar. Escrito do zero sobre a API `mod_api`
//! do Sunrise/Starling, usando somente assinaturas confirmadas na
//! documentação oficial e no estudo local.

use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::{
    Command, CommandArgumentValue, CommandSource, Flow, Hooks, HostSide, Identifier,
    InteractionResult, ItemStack, MenuClickedEvent, MenuReplace, PermissionLevel,
    PlayerLoggedInEvent, RegisterCommandsEvent, RightClickItemEvent, ServerHost,
    ServerStoppedEvent, ServerTickEvent, Text,
};

const MOD_ID: &str = "eclipse_natures_compass";
const ITEM_ID: &str = "eclipse_natures_compass:natures_compass";
const PAGE_SIZE: usize = 36;
const ARRIVE_BLOCKS: i64 = 16;

// ---------------------------------------------------------------------------
// Catálogo de biomas (ids vanilla 26.3, nomes e ícones nossos em pt-BR)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Category {
    Surface,
    Cold,
    Hot,
    Water,
    Underground,
    OtherDimension,
}

struct Biome {
    id: &'static str,
    name: &'static str,
    icon: &'static str,
    category: Category,
}

const fn b(id: &'static str, name: &'static str, icon: &'static str, category: Category) -> Biome {
    Biome { id, name, icon, category }
}

use Category::*;

const BIOMES: &[Biome] = &[
    b("minecraft:plains", "Planície", "minecraft:grass_block", Surface),
    b("minecraft:sunflower_plains", "Planície de Girassóis", "minecraft:sunflower", Surface),
    b("minecraft:snowy_plains", "Planície Nevosa", "minecraft:snow_block", Cold),
    b("minecraft:ice_spikes", "Picos de Gelo", "minecraft:packed_ice", Cold),
    b("minecraft:desert", "Deserto", "minecraft:sand", Hot),
    b("minecraft:swamp", "Pântano", "minecraft:lily_pad", Water),
    b("minecraft:mangrove_swamp", "Pântano de Mangue", "minecraft:mangrove_propagule", Water),
    b("minecraft:forest", "Floresta", "minecraft:oak_sapling", Surface),
    b("minecraft:flower_forest", "Floresta de Flores", "minecraft:poppy", Surface),
    b("minecraft:birch_forest", "Floresta de Bétulas", "minecraft:birch_sapling", Surface),
    b("minecraft:dark_forest", "Floresta Sombria", "minecraft:dark_oak_sapling", Surface),
    b("minecraft:old_growth_birch_forest", "Floresta Antiga de Bétulas", "minecraft:birch_log", Surface),
    b("minecraft:old_growth_pine_taiga", "Taiga Antiga de Pinheiros", "minecraft:podzol", Cold),
    b("minecraft:old_growth_spruce_taiga", "Taiga Antiga de Abetos", "minecraft:spruce_log", Cold),
    b("minecraft:taiga", "Taiga", "minecraft:spruce_sapling", Cold),
    b("minecraft:snowy_taiga", "Taiga Nevosa", "minecraft:snowball", Cold),
    b("minecraft:savanna", "Savana", "minecraft:acacia_sapling", Hot),
    b("minecraft:savanna_plateau", "Platô de Savana", "minecraft:acacia_log", Hot),
    b("minecraft:windswept_hills", "Colinas Ventosas", "minecraft:stone", Surface),
    b("minecraft:windswept_gravelly_hills", "Colinas de Cascalho", "minecraft:gravel", Surface),
    b("minecraft:windswept_forest", "Floresta Ventosa", "minecraft:oak_log", Surface),
    b("minecraft:windswept_savanna", "Savana Ventosa", "minecraft:coarse_dirt", Hot),
    b("minecraft:jungle", "Selva", "minecraft:jungle_sapling", Hot),
    b("minecraft:sparse_jungle", "Selva Esparsa", "minecraft:melon_slice", Hot),
    b("minecraft:bamboo_jungle", "Selva de Bambu", "minecraft:bamboo", Hot),
    b("minecraft:badlands", "Mesa (Badlands)", "minecraft:red_sand", Hot),
    b("minecraft:eroded_badlands", "Mesa Erodida", "minecraft:terracotta", Hot),
    b("minecraft:wooded_badlands", "Mesa Arborizada", "minecraft:red_sandstone", Hot),
    b("minecraft:meadow", "Prado", "minecraft:allium", Surface),
    b("minecraft:grove", "Bosque Nevoso", "minecraft:powder_snow_bucket", Cold),
    b("minecraft:snowy_slopes", "Encostas Nevosas", "minecraft:snow", Cold),
    b("minecraft:frozen_peaks", "Picos Congelados", "minecraft:blue_ice", Cold),
    b("minecraft:jagged_peaks", "Picos Serrilhados", "minecraft:calcite", Cold),
    b("minecraft:stony_peaks", "Picos Pedregosos", "minecraft:andesite", Surface),
    b("minecraft:river", "Rio", "minecraft:water_bucket", Water),
    b("minecraft:frozen_river", "Rio Congelado", "minecraft:ice", Cold),
    b("minecraft:beach", "Praia", "minecraft:sandstone", Water),
    b("minecraft:snowy_beach", "Praia Nevosa", "minecraft:snow_block", Cold),
    b("minecraft:stony_shore", "Costa Pedregosa", "minecraft:cobblestone", Water),
    b("minecraft:warm_ocean", "Oceano Quente", "minecraft:brain_coral", Water),
    b("minecraft:lukewarm_ocean", "Oceano Morno", "minecraft:kelp", Water),
    b("minecraft:deep_lukewarm_ocean", "Oceano Morno Profundo", "minecraft:sea_pickle", Water),
    b("minecraft:ocean", "Oceano", "minecraft:cod", Water),
    b("minecraft:deep_ocean", "Oceano Profundo", "minecraft:prismarine_shard", Water),
    b("minecraft:cold_ocean", "Oceano Frio", "minecraft:salmon", Water),
    b("minecraft:deep_cold_ocean", "Oceano Frio Profundo", "minecraft:dark_prismarine", Water),
    b("minecraft:frozen_ocean", "Oceano Congelado", "minecraft:ice", Cold),
    b("minecraft:deep_frozen_ocean", "Oceano Congelado Profundo", "minecraft:packed_ice", Cold),
    b("minecraft:mushroom_fields", "Ilha de Cogumelos", "minecraft:red_mushroom", Surface),
    b("minecraft:cherry_grove", "Bosque de Cerejeiras", "minecraft:cherry_sapling", Surface),
    b("minecraft:pale_garden", "Jardim Pálido", "minecraft:pale_oak_sapling", Surface),
    b("minecraft:dripstone_caves", "Cavernas de Estalactites", "minecraft:pointed_dripstone", Underground),
    b("minecraft:lush_caves", "Cavernas Exuberantes", "minecraft:glow_berries", Underground),
    b("minecraft:deep_dark", "Escuridão Profunda", "minecraft:sculk", Underground),
    b("minecraft:nether_wastes", "Ermos do Nether", "minecraft:netherrack", OtherDimension),
    b("minecraft:soul_sand_valley", "Vale da Areia das Almas", "minecraft:soul_sand", OtherDimension),
    b("minecraft:crimson_forest", "Floresta Carmesim", "minecraft:crimson_fungus", OtherDimension),
    b("minecraft:warped_forest", "Floresta Distorcida", "minecraft:warped_fungus", OtherDimension),
    b("minecraft:basalt_deltas", "Deltas de Basalto", "minecraft:basalt", OtherDimension),
    b("minecraft:the_end", "O Fim (The End)", "minecraft:end_stone", OtherDimension),
    b("minecraft:end_highlands", "Terras Altas do Fim", "minecraft:chorus_fruit", OtherDimension),
    b("minecraft:end_midlands", "Terras Médias do Fim", "minecraft:end_stone_bricks", OtherDimension),
    b("minecraft:small_end_islands", "Ilhotas do Fim", "minecraft:chorus_flower", OtherDimension),
    b("minecraft:end_barrens", "Ermos do Fim", "minecraft:purpur_block", OtherDimension),
];

const CATEGORY_NAMES: [&str; 7] = [
    "Todos",
    "Superfície",
    "Frio",
    "Quente",
    "Água",
    "Subterrâneo",
    "Outras dimensões",
];

fn category_matches(filter: usize, category: Category) -> bool {
    match filter {
        0 => true,
        1 => category == Surface,
        2 => category == Cold,
        3 => category == Hot,
        4 => category == Water,
        5 => category == Underground,
        _ => category == OtherDimension,
    }
}

/// Apelidos em português aceitos em `/natureza <nome>`.
fn find_biome(query: &str) -> Option<&'static Biome> {
    let q = normalize(query);
    if q.contains(':') {
        return BIOMES.iter().find(|biome| biome.id == q);
    }
    let alias: Option<&str> = match q.as_str() {
        "planicie" => Some("minecraft:plains"),
        "deserto" => Some("minecraft:desert"),
        "selva" | "jungle" => Some("minecraft:jungle"),
        "neve" | "gelo" => Some("minecraft:snowy_plains"),
        "cogumelo" | "cogumelos" => Some("minecraft:mushroom_fields"),
        "mesa" | "badlands" => Some("minecraft:badlands"),
        "oceano" => Some("minecraft:ocean"),
        "floresta" => Some("minecraft:forest"),
        "floresta_sombria" | "floresta_escura" => Some("minecraft:dark_forest"),
        "pantano" => Some("minecraft:swamp"),
        "savana" => Some("minecraft:savanna"),
        "taiga" => Some("minecraft:taiga"),
        "cerejeira" | "cerejeiras" => Some("minecraft:cherry_grove"),
        "montanha" | "montanhas" => Some("minecraft:stony_peaks"),
        "mangue" => Some("minecraft:mangrove_swamp"),
        "bambu" => Some("minecraft:bamboo_jungle"),
        "praia" => Some("minecraft:beach"),
        "rio" => Some("minecraft:river"),
        "caverna" | "cavernas" => Some("minecraft:lush_caves"),
        "nether" => Some("minecraft:nether_wastes"),
        "end" | "fim" => Some("minecraft:the_end"),
        _ => None,
    };
    if let Some(id) = alias {
        return BIOMES.iter().find(|biome| biome.id == id);
    }
    BIOMES.iter().find(|biome| {
        normalize(biome.name) == q
            || biome.id.trim_start_matches("minecraft:") == q
            || normalize(biome.name).contains(&q)
    })
}

fn normalize(text: &str) -> String {
    text.trim()
        .to_lowercase()
        .replace([' ', '-'], "_")
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Estado por jogador
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct Target {
    biome_id: String,
    biome_name: String,
    x: i64,
    z: i64,
    arrived: bool,
}

#[derive(Clone, Copy)]
struct MenuState {
    window: i32,
    page: usize,
    filter: usize,
}

#[derive(Default, Clone)]
struct PlayerState {
    target: Option<Target>,
    menu: Option<MenuState>,
}

static STATE: Mutex<Option<HashMap<u128, PlayerState>>> = Mutex::new(None);
static TICKS: Mutex<u64> = Mutex::new(0);

fn with_state<R>(f: impl FnOnce(&mut HashMap<u128, PlayerState>) -> R) -> R {
    let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    f(guard.get_or_insert_with(HashMap::new))
}

fn player_state(uuid: u128) -> PlayerState {
    with_state(|map| map.get(&uuid).cloned().unwrap_or_default())
}

fn save_state(uuid: u128, state: PlayerState) {
    with_state(|map| {
        map.insert(uuid, state);
    });
}

// ---------------------------------------------------------------------------
// Distância em blocos + direção (o coração do pedido)
// ---------------------------------------------------------------------------

fn blocks_left(from_x: f64, from_z: f64, target: &Target) -> i64 {
    let dx = target.x as f64 - from_x;
    let dz = target.z as f64 - from_z;
    (dx * dx + dz * dz).sqrt().round() as i64
}

fn direction_name(from_x: f64, from_z: f64, target: &Target) -> &'static str {
    let dx = target.x as f64 - from_x;
    let dz = target.z as f64 - from_z;
    if dx.abs() < 1.0 && dz.abs() < 1.0 {
        return "aqui";
    }
    // No Minecraft: -Z é norte, +Z é sul, +X é leste, -X é oeste.
    let angle = dz.atan2(dx).to_degrees(); // 0 = leste, 90 = sul
    let sector = ((angle + 22.5).rem_euclid(360.0) / 45.0) as usize;
    match sector {
        0 => "leste ➤",
        1 => "sudeste ↘",
        2 => "sul ⬇",
        3 => "sudoeste ↙",
        4 => "oeste ⬅",
        5 => "noroeste ↖",
        6 => "norte ⬆",
        _ => "nordeste ↗",
    }
}

fn hud_text(from_x: f64, from_z: f64, target: &Target) -> String {
    let left = blocks_left(from_x, from_z, target);
    if left <= ARRIVE_BLOCKS {
        format!(
            "🌿 {} • você chegou! (faltam {} blocos) • X {} Z {}",
            target.biome_name, left, target.x, target.z
        )
    } else {
        format!(
            "🌿 {} • faltam {} blocos • direção: {} • X {} Z {}",
            target.biome_name,
            left,
            direction_name(from_x, from_z, target),
            target.x,
            target.z
        )
    }
}

// ---------------------------------------------------------------------------
// Itens do menu
// ---------------------------------------------------------------------------

fn named_stack(
    host: &dyn ServerHost,
    item_id: &str,
    name: &str,
    lore: &[&str],
) -> Option<ItemStack> {
    let identifier = Identifier::parse(item_id).ok()?;
    let key = host.item_key(&identifier)?;
    let mut stack = ItemStack::new(key, 1);
    let title = Text::literal(name);
    let _ = stack.set_custom_name(host, Some(&title));
    if !lore.is_empty() {
        let lines: Vec<Text> = lore.iter().map(|line| Text::literal(*line)).collect();
        let _ = stack.set_lore(host, &lines);
    }
    Some(stack)
}

fn filtered_biomes(filter: usize) -> Vec<&'static Biome> {
    BIOMES
        .iter()
        .filter(|biome| category_matches(filter, biome.category))
        .collect()
}

// Slots fixos da fileira de cima e do rodapé (menu baú de 6 fileiras).
const SLOT_INFO: usize = 0;
const SLOT_CATEGORY: usize = 1;
const SLOT_SEARCH: usize = 2;
const SLOT_TELEPORT: usize = 3;
const SLOT_RESET: usize = 4;
const SLOT_CLOSE: usize = 8;
const SLOT_PREV: usize = 45;
const SLOT_PAGE: usize = 49;
const SLOT_NEXT: usize = 53;
const GRID_START: usize = 9;

fn open_menu(host: &mut dyn ServerHost, uuid: u128, page: usize, filter: usize) {
    let state = player_state(uuid);
    let list = filtered_biomes(filter);
    let pages = ((list.len() + PAGE_SIZE - 1) / PAGE_SIZE).max(1);
    let page = page.min(pages - 1);

    let mut items: Vec<Option<ItemStack>> = (0..54).map(|_| None).collect();

    // Info do alvo atual, com quantos blocos faltam.
    let (info_name, info_lore) = match &state.target {
        Some(target) => {
            let left = host
                .player(uuid)
                .and_then(|player| player.entity().position(host))
                .map(|pos| blocks_left(pos[0], pos[2], target));
            let lore = match left {
                Some(left) => vec![
                    format!("Faltam {} blocos", left),
                    format!("Alvo: X {} Z {}", target.x, target.z),
                ],
                None => vec![format!("Alvo: X {} Z {}", target.x, target.z)],
            };
            (format!("🌿 {}", target.biome_name), lore)
        }
        None => (
            "🌿 Nenhum bioma escolhido".to_string(),
            vec!["Clique num bioma abaixo".to_string()],
        ),
    };
    let info_refs: Vec<&str> = info_lore.iter().map(|s| s.as_str()).collect();
    items[SLOT_INFO] = named_stack(host, "minecraft:compass", &info_name, &info_refs);
    items[SLOT_CATEGORY] = named_stack(
        host,
        "minecraft:oak_sign",
        &format!("Categoria: {}", CATEGORY_NAMES[filter]),
        &["Clique para trocar o filtro"],
    );
    items[SLOT_SEARCH] = named_stack(
        host,
        "minecraft:spyglass",
        "Buscar pelo nome",
        &["Use /natureza <nome>", "Ex.: /natureza deserto"],
    );
    items[SLOT_TELEPORT] = named_stack(
        host,
        "minecraft:ender_pearl",
        "Teleportar pro bioma",
        &["Precisa de permissão de comando"],
    );
    items[SLOT_RESET] = named_stack(
        host,
        "minecraft:barrier",
        "Resetar bússola",
        &["Apaga o bioma escolhido"],
    );
    items[SLOT_CLOSE] = named_stack(host, "minecraft:red_stained_glass_pane", "Fechar", &[]);

    for (index, biome) in list.iter().skip(page * PAGE_SIZE).take(PAGE_SIZE).enumerate() {
        items[GRID_START + index] = named_stack(
            host,
            biome.icon,
            biome.name,
            &["Clique para a bússola apontar", biome.id],
        );
    }

    items[SLOT_PREV] = named_stack(host, "minecraft:arrow", "◀ Página anterior", &[]);
    items[SLOT_PAGE] = named_stack(
        host,
        "minecraft:paper",
        &format!("Página {} de {}", page + 1, pages),
        &[CATEGORY_NAMES[filter]],
    );
    items[SLOT_NEXT] = named_stack(host, "minecraft:arrow", "Próxima página ▶", &[]);

    let title = Text::literal("💚 Bússola da Natureza Eclipse");
    if let Ok(Some(window)) = host.open_menu(uuid, 6, title, items, MenuReplace::CloseFirst) {
        let mut next = player_state(uuid);
        next.menu = Some(MenuState { window, page, filter });
        save_state(uuid, next);
    }
}

// ---------------------------------------------------------------------------
// Busca do bioma e guia
// ---------------------------------------------------------------------------

/// Extrai coordenadas inteiras da saída do `/locate biome`.
fn parse_locate_output(output: &str) -> Option<(i64, i64)> {
    // Formato vanilla: "... is at [123, ~, -456] (789 blocks away)".
    if let Some(start) = output.find('[') {
        if let Some(end) = output[start..].find(']') {
            let inside = &output[start + 1..start + end];
            let numbers: Vec<i64> = inside
                .split(',')
                .filter_map(|part| part.trim().parse::<i64>().ok())
                .collect();
            if numbers.len() >= 2 {
                return Some((numbers[0], numbers[numbers.len() - 1]));
            }
        }
    }
    None
}

fn start_tracking(host: &mut dyn ServerHost, uuid: u128, biome_id: &str, biome_name: &str) {
    let Some(player) = host.player(uuid) else { return };
    let entity = player.entity();
    let line = format!("locate biome {}", biome_id);
    let output = entity.run_command_with_output(host, &line, PermissionLevel::Gamemasters);
    let text = format!("{:?}", output);
    match parse_locate_output(&text) {
        Some((x, z)) => {
            let target = Target {
                biome_id: biome_id.to_string(),
                biome_name: biome_name.to_string(),
                x,
                z,
                arrived: false,
            };
            let mut state = player_state(uuid);
            state.target = Some(target.clone());
            save_state(uuid, state);
            if let Some(pos) = entity.position(host) {
                let left = blocks_left(pos[0], pos[2], &target);
                player.tell(
                    host,
                    Text::literal(&format!(
                        "🌿 {} encontrado! Faltam {} blocos • direção: {} • X {} Z {}",
                        biome_name,
                        left,
                        direction_name(pos[0], pos[2], &target),
                        x,
                        z
                    )),
                );
                player.action_bar(host, Text::literal(&hud_text(pos[0], pos[2], &target)));
            }
        }
        None => {
            player.tell(
                host,
                Text::literal(&format!(
                    "🌿 Não achei {} por perto nesta dimensão. Tenta outro bioma ou anda um pouco e tenta de novo.",
                    biome_name
                )),
            );
        }
    }
}

fn reset_tracking(host: &mut dyn ServerHost, uuid: u128) {
    let mut state = player_state(uuid);
    state.target = None;
    save_state(uuid, state);
    if let Some(player) = host.player(uuid) {
        player.tell(host, Text::literal("🌿 Bússola resetada."));
        player.action_bar(host, Text::literal("🌿 Bússola resetada"));
    }
}

fn teleport_to_target(host: &mut dyn ServerHost, uuid: u128) {
    let state = player_state(uuid);
    let Some(player) = host.player(uuid) else { return };
    match state.target {
        Some(target) => {
            let line = format!(
                "spreadplayers {} {} 0 8 false @s",
                target.x, target.z
            );
            player
                .entity()
                .run_command(host, &line, PermissionLevel::Gamemasters, true);
            player.tell(
                host,
                Text::literal(&format!(
                    "🌿 Teleportando para {} (X {} Z {})...",
                    target.biome_name, target.x, target.z
                )),
            );
        }
        None => {
            player.tell(
                host,
                Text::literal("🌿 Escolhe um bioma primeiro, depois teleporta."),
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Entrada do mod
// ---------------------------------------------------------------------------

#[derive(Default)]
struct EclipseNatureCompass;

#[mod_api::sunrise_mod]
impl Hooks for EclipseNatureCompass {
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        with_state(|map| map.clear());
        if let Ok(mut ticks) = TICKS.lock() {
            *ticks = 0;
        }
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        if let Some(player) = host.player(event.player) {
            player.tell(
                host,
                Text::literal(
                    "💚 Bússola da Natureza Eclipse: usa a bússola na mão ou digita /natureza para escolher um bioma. Ela mostra quantos blocos faltam!",
                ),
            );
        }
    }

    /// HUD contínuo: a cada meio segundo, mostra quantos blocos faltam.
    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        let tick = {
            let mut guard = TICKS.lock().unwrap_or_else(|e| e.into_inner());
            *guard += 1;
            *guard
        };
        if tick % 10 != 0 {
            return;
        }
        for player in host.players().server_players() {
            let uuid = player.uuid();
            let mut state = player_state(uuid);
            let Some(target) = state.target.clone() else { continue };
            let Some(pos) = player.entity().position(host) else { continue };
            let left = blocks_left(pos[0], pos[2], &target);
            player.action_bar(host, Text::literal(&hud_text(pos[0], pos[2], &target)));
            if left <= ARRIVE_BLOCKS && !target.arrived {
                if let Some(saved) = state.target.as_mut() {
                    saved.arrived = true;
                }
                save_state(uuid, state);
                player.tell(
                    host,
                    Text::literal(&format!(
                        "🎉 Você chegou em {}! Faltam só {} blocos (X {} Z {}).",
                        target.biome_name, left, target.x, target.z
                    )),
                );
            }
        }
    }

    /// Usar a bússola na mão abre a tela de seleção, como no original.
    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent) -> Flow {
        let is_compass = match host {
            HostSide::Server(server) => event
                .click
                .stack
                .as_ref()
                .and_then(|stack| stack.item().id(server))
                .map(|id| id == ITEM_ID)
                .unwrap_or(false),
            HostSide::Client(client) => event
                .click
                .stack
                .as_ref()
                .and_then(|stack| stack.item().id(client))
                .map(|id| id == ITEM_ID)
                .unwrap_or(false),
        };
        if !is_compass {
            return Flow::Continue;
        }
        match host {
            HostSide::Server(server) => {
                let uuid = event.click.player;
                let state = player_state(uuid);
                let (page, filter) = state
                    .menu
                    .map(|menu| (menu.page, menu.filter))
                    .unwrap_or((0, 0));
                open_menu(server, uuid, page, filter);
                *event.cancellation_result = InteractionResult::SuccessServer;
            }
            HostSide::Client(_) => {
                *event.cancellation_result = InteractionResult::Success;
            }
        }
        Flow::Cancel
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent<'_>) -> Flow {
        let uuid = event.uuid;
        let state = player_state(uuid);
        let Some(menu) = state.menu else { return Flow::Continue };
        if menu.window != event.window {
            return Flow::Continue;
        }
        let slot = event.slot as usize;
        match slot {
            SLOT_CLOSE => {
                host.close_menu(uuid);
            }
            SLOT_CATEGORY => {
                let filter = (menu.filter + 1) % CATEGORY_NAMES.len();
                open_menu(host, uuid, 0, filter);
            }
            SLOT_SEARCH => {
                if let Some(player) = host.player(uuid) {
                    player.tell(
                        host,
                        Text::literal("🌿 Busca pelo nome: /natureza <nome> — ex.: /natureza deserto, /natureza cerejeira, /natureza minecraft:desert"),
                    );
                }
            }
            SLOT_TELEPORT => {
                host.close_menu(uuid);
                teleport_to_target(host, uuid);
            }
            SLOT_RESET => {
                reset_tracking(host, uuid);
                open_menu(host, uuid, menu.page, menu.filter);
            }
            SLOT_PREV => {
                open_menu(host, uuid, menu.page.saturating_sub(1), menu.filter);
            }
            SLOT_NEXT => {
                open_menu(host, uuid, menu.page + 1, menu.filter);
            }
            GRID_START..=GRID_START + PAGE_SIZE - 1 => {
                let list = filtered_biomes(menu.filter);
                if let Some(biome) = list.get(menu.page * PAGE_SIZE + (slot - GRID_START)) {
                    let (id, name) = (biome.id, biome.name);
                    host.close_menu(uuid);
                    start_tracking(host, uuid, id, name);
                }
            }
            _ => {}
        }
        Flow::Cancel
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(
            Command::op("natureza", 0).executes(|host, source, _invocation| {
                if let CommandSource::Player { player, .. } = source {
                    let uuid = player.uuid();
                    let state = player_state(uuid);
                    let (page, filter) = state
                        .menu
                        .map(|menu| (menu.page, menu.filter))
                        .unwrap_or((0, 0));
                    open_menu(host, uuid, page, filter);
                }
                Ok(1)
            }),
        );
        event.commands.push(
            Command::op("natureza <bioma:string>", 0).executes(|host, source, invocation| {
                if let CommandSource::Player { player, .. } = source {
                    let uuid = player.uuid();
                    if let Some(CommandArgumentValue::String(query)) =
                        invocation.argument("bioma")
                    {
                        match find_biome(&query) {
                            Some(biome) => {
                                let (id, name) = (biome.id, biome.name);
                                start_tracking(host, uuid, id, name);
                            }
                            None if query.contains(':') => {
                                let name = query.clone();
                                start_tracking(host, uuid, &query, &name);
                            }
                            None => {
                                player.tell(
                                    host,
                                    Text::literal(
                                        "🌿 Não conheço esse bioma. Usa /natureza para abrir o menu ou tenta: deserto, selva, neve, cerejeira, cogumelo...",
                                    ),
                                );
                            }
                        }
                    }
                }
                Ok(1)
            }),
        );
        event.commands.push(
            Command::op("bioma <bioma:string>", 0).executes(|host, source, invocation| {
                if let CommandSource::Player { player, .. } = source {
                    let uuid = player.uuid();
                    if let Some(CommandArgumentValue::String(query)) =
                        invocation.argument("bioma")
                    {
                        if let Some(biome) = find_biome(&query) {
                            let (id, name) = (biome.id, biome.name);
                            start_tracking(host, uuid, id, name);
                        }
                    }
                }
                Ok(1)
            }),
        );
        event.commands.push(
            Command::op("natureza_parar", 0).executes(|host, source, _invocation| {
                if let CommandSource::Player { player, .. } = source {
                    reset_tracking(host, player.uuid());
                }
                Ok(1)
            }),
        );
        event.commands.push(
            Command::op("bussola_natureza", 0).executes(|host, source, _invocation| {
                if let CommandSource::Player { player, .. } = source {
                    if let Some(stack) = named_stack(
                        host,
                        ITEM_ID,
                        "Bússola da Natureza Eclipse",
                        &["Usa na mão para escolher o bioma"],
                    ) {
                        let _ = player.give_stack(host, stack);
                    }
                }
                Ok(1)
            }),
        );
    }
}
