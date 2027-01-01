//! Bússola da Natureza Eclipse v2.2.2 — versão enxuta para compilar rápido
//! no Starling do celular. Menu de biomas, HUD com quantos blocos faltam,
//! criativo e craft (conteúdo). Código original sobre `mod_api`.

use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::{
    Command, CommandArgumentValue, CommandSource, Flow, Hooks, HostSide, Identifier,
    InteractionResult, ItemStack, MenuClickedEvent, MenuReplace, PermissionLevel,
    MenuPart, RegisterCommandsEvent, RegistrationContext, Registrar,
    RightClickItemEvent, ServerHost, ServerStoppedEvent, ServerTickEvent, Text,
};

const ITEM_ID: &str = "eclipse_natures_compass:natures_compass";
const PAGE: usize = 36;

// id|nome|ícone (sem o prefixo minecraft:)
const BIOMES: &str = "\
plains|Planície|grass_block
sunflower_plains|Planície de Girassóis|sunflower
snowy_plains|Planície Nevosa|snow_block
ice_spikes|Picos de Gelo|packed_ice
desert|Deserto|sand
swamp|Pântano|lily_pad
mangrove_swamp|Pântano de Mangue|mangrove_propagule
forest|Floresta|oak_sapling
flower_forest|Floresta de Flores|poppy
birch_forest|Floresta de Bétulas|birch_sapling
dark_forest|Floresta Sombria|dark_oak_sapling
old_growth_birch_forest|Floresta Antiga de Bétulas|birch_log
old_growth_pine_taiga|Taiga Antiga de Pinheiros|podzol
old_growth_spruce_taiga|Taiga Antiga de Abetos|spruce_log
taiga|Taiga|spruce_sapling
snowy_taiga|Taiga Nevosa|snowball
savanna|Savana|acacia_sapling
savanna_plateau|Platô de Savana|acacia_log
windswept_hills|Colinas Ventosas|stone
windswept_gravelly_hills|Colinas de Cascalho|gravel
windswept_forest|Floresta Ventosa|oak_log
windswept_savanna|Savana Ventosa|coarse_dirt
jungle|Selva|jungle_sapling
sparse_jungle|Selva Esparsa|melon_slice
bamboo_jungle|Selva de Bambu|bamboo
badlands|Mesa (Badlands)|red_sand
eroded_badlands|Mesa Erodida|terracotta
wooded_badlands|Mesa Arborizada|red_sandstone
meadow|Prado|allium
grove|Bosque Nevoso|powder_snow_bucket
snowy_slopes|Encostas Nevosas|snow
frozen_peaks|Picos Congelados|blue_ice
jagged_peaks|Picos Serrilhados|calcite
stony_peaks|Picos Pedregosos|andesite
river|Rio|water_bucket
frozen_river|Rio Congelado|ice
beach|Praia|sandstone
snowy_beach|Praia Nevosa|snow_block
stony_shore|Costa Pedregosa|cobblestone
warm_ocean|Oceano Quente|brain_coral
lukewarm_ocean|Oceano Morno|kelp
deep_lukewarm_ocean|Oceano Morno Profundo|sea_pickle
ocean|Oceano|cod
deep_ocean|Oceano Profundo|prismarine_shard
cold_ocean|Oceano Frio|salmon
deep_cold_ocean|Oceano Frio Profundo|dark_prismarine
frozen_ocean|Oceano Congelado|ice
deep_frozen_ocean|Oceano Congelado Profundo|packed_ice
mushroom_fields|Ilha de Cogumelos|red_mushroom
cherry_grove|Bosque de Cerejeiras|cherry_sapling
pale_garden|Jardim Pálido|pale_oak_sapling
dripstone_caves|Cavernas de Estalactites|pointed_dripstone
lush_caves|Cavernas Exuberantes|glow_berries
deep_dark|Escuridão Profunda|sculk
nether_wastes|Ermos do Nether|netherrack
soul_sand_valley|Vale da Areia das Almas|soul_sand
crimson_forest|Floresta Carmesim|crimson_fungus
warped_forest|Floresta Distorcida|warped_fungus
basalt_deltas|Deltas de Basalto|basalt
the_end|O Fim (The End)|end_stone
end_highlands|Terras Altas do Fim|chorus_fruit
end_midlands|Terras Médias do Fim|end_stone_bricks
small_end_islands|Ilhotas do Fim|chorus_flower
end_barrens|Ermos do Fim|purpur_block";

fn biome(index: usize) -> Option<(&'static str, &'static str, &'static str)> {
    let line = BIOMES.lines().nth(index)?;
    let mut parts = line.split('|');
    Some((parts.next()?, parts.next()?, parts.next()?))
}

fn biome_count() -> usize {
    BIOMES.lines().count()
}

fn find_biome(query: &str) -> Option<(String, String)> {
    let q = query.trim().to_lowercase().replace([' ', '-'], "_");
    let wanted = match q.as_str() {
        "planicie" => "plains",
        "deserto" => "desert",
        "selva" => "jungle",
        "neve" | "gelo" => "snowy_plains",
        "cogumelo" | "cogumelos" => "mushroom_fields",
        "mesa" => "badlands",
        "oceano" => "ocean",
        "floresta" => "forest",
        "floresta_sombria" | "floresta_escura" => "dark_forest",
        "pantano" => "swamp",
        "savana" => "savanna",
        "cerejeira" | "cerejeiras" => "cherry_grove",
        "montanha" | "montanhas" => "stony_peaks",
        "mangue" => "mangrove_swamp",
        "bambu" => "bamboo_jungle",
        "praia" => "beach",
        "rio" => "river",
        "caverna" | "cavernas" => "lush_caves",
        "nether" => "nether_wastes",
        "end" | "fim" => "the_end",
        other => other.strip_prefix("minecraft:").unwrap_or(other),
    };
    (0..biome_count()).filter_map(biome).find_map(|(id, name, _)| {
        (id == wanted).then(|| (format!("minecraft:{id}"), name.to_string()))
    })
}

#[derive(Clone, Default)]
struct State {
    target: Option<(String, i64, i64, bool)>, // nome, x, z, chegou
    window: i32,
    page: usize,
}

static STATE: Mutex<Option<HashMap<u128, State>>> = Mutex::new(None);
static TICKS: Mutex<u64> = Mutex::new(0);

fn state(uuid: u128) -> State {
    let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    guard
        .get_or_insert_with(HashMap::new)
        .get(&uuid)
        .cloned()
        .unwrap_or_default()
}

fn save(uuid: u128, value: State) {
    let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    guard.get_or_insert_with(HashMap::new).insert(uuid, value);
}

fn blocks_left(x: f64, z: f64, tx: i64, tz: i64) -> i64 {
    let (dx, dz) = (tx as f64 - x, tz as f64 - z);
    (dx * dx + dz * dz).sqrt().round() as i64
}

fn direction(x: f64, z: f64, tx: i64, tz: i64) -> &'static str {
    let (dx, dz) = (tx as f64 - x, tz as f64 - z);
    let sector = ((dz.atan2(dx).to_degrees() + 22.5).rem_euclid(360.0) / 45.0) as usize;
    ["leste ➤", "sudeste ↘", "sul ⬇", "sudoeste ↙", "oeste ⬅", "noroeste ↖", "norte ⬆", "nordeste ↗"][sector.min(7)]
}

fn hud(x: f64, z: f64, name: &str, tx: i64, tz: i64) -> String {
    let left = blocks_left(x, z, tx, tz);
    if left <= 16 {
        format!("🌿 {name} • você chegou! (faltam {left} blocos) • X {tx} Z {tz}")
    } else {
        format!("🌿 {name} • faltam {left} blocos • direção: {} • X {tx} Z {tz}", direction(x, z, tx, tz))
    }
}

fn stack(host: &dyn ServerHost, id: &str, name: &str) -> Option<ItemStack> {
    let identifier = Identifier::parse(id).ok()?;
    let mut item = ItemStack::new(host.item_key(&identifier)?, 1)?;
    let _ = item.set_custom_name(host, Some(&Text::literal(name)));
    Some(item)
}

fn open_menu(host: &mut dyn ServerHost, uuid: u128, page: usize) {
    let pages = biome_count().div_ceil(PAGE).max(1);
    let page = page.min(pages - 1);
    let current = state(uuid);
    let mut items: Vec<Option<ItemStack>> = (0..54).map(|_| None).collect();
    let info = match &current.target {
        Some((name, tx, tz, _)) => format!("🌿 {name} • X {tx} Z {tz}"),
        None => "🌿 Escolha um bioma".to_string(),
    };
    items[0] = stack(host, "minecraft:compass", &info);
    items[1] = stack(host, "minecraft:spyglass", "Buscar: /natureza <nome>");
    items[2] = stack(host, "minecraft:ender_pearl", "Teleportar pro bioma");
    items[3] = stack(host, "minecraft:barrier", "Resetar bússola");
    items[8] = stack(host, "minecraft:red_stained_glass_pane", "Fechar");
    for slot in 0..PAGE {
        if let Some((_, name, icon)) = biome(page * PAGE + slot) {
            items[9 + slot] = stack(host, &format!("minecraft:{icon}"), name);
        }
    }
    items[45] = stack(host, "minecraft:arrow", "◀ Página anterior");
    items[49] = stack(host, "minecraft:paper", &format!("Página {} de {pages}", page + 1));
    items[53] = stack(host, "minecraft:arrow", "Próxima página ▶");
    let title = Text::literal("💚 Bússola da Natureza Eclipse");
    if let Some(player) = host.player(uuid) {
        if let Ok(menu) = player.open_chest_menu(host, 6, title, items, MenuReplace::CloseFirst) {
            let mut next = state(uuid);
            next.window = menu.container_id(host).unwrap_or(0);
            next.page = page;
            save(uuid, next);
        }
    }
}

fn track(host: &mut dyn ServerHost, uuid: u128, id: &str, name: &str) {
    let Some(player) = host.player(uuid) else { return };
    let output = player.entity().run_command_with_output(
        host,
        &format!("locate biome {id}"),
        PermissionLevel::Gamemasters,
        true,
    );
    let text = format!("{output:?}");
    let coords = text.find('[').and_then(|start| {
        let end = text[start..].find(']')? + start;
        let numbers: Vec<i64> = text[start + 1..end]
            .split(',')
            .filter_map(|part| part.trim().parse().ok())
            .collect();
        (numbers.len() >= 2).then(|| (numbers[0], numbers[numbers.len() - 1]))
    });
    match coords {
        Some((tx, tz)) => {
            let mut next = state(uuid);
            next.target = Some((name.to_string(), tx, tz, false));
            save(uuid, next);
            if let Some(pos) = player.entity().position(host) {
                player.tell(host, Text::literal(&format!(
                    "🌿 {name} encontrado! Faltam {} blocos • direção: {} • X {tx} Z {tz}",
                    blocks_left(pos[0], pos[2], tx, tz),
                    direction(pos[0], pos[2], tx, tz)
                )));
                player.action_bar(host, Text::literal(&hud(pos[0], pos[2], name, tx, tz)));
            }
        }
        None => {
            let _ = player.tell(host, Text::literal(&format!(
                "🌿 Não achei {name} nesta dimensão. Tenta outro bioma."
            )));
        }
    }
}

fn close_menu(host: &mut dyn ServerHost, uuid: u128) {
    if let Some(player) = host.player(uuid) {
        if let Some(menu) = player.container_menu(host) {
            menu.close_container(host);
        }
    }
}

fn reset(host: &mut dyn ServerHost, uuid: u128) {
    let mut next = state(uuid);
    next.target = None;
    save(uuid, next);
    if let Some(player) = host.player(uuid) {
        player.action_bar(host, Text::literal("🌿 Bússola resetada"));
    }
}

#[derive(Default)]
struct EclipseNatureCompass;

struct CompassMenuPart;

#[mod_api::sunrise_mod]
impl MenuPart for CompassMenuPart {
    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent<'_>) -> Flow {
        let uuid = event.uuid;
        let current = state(uuid);
        if current.window != event.window {
            return Flow::Continue;
        }
        match event.slot as usize {
            1 => {
                if let Some(player) = host.player(uuid) {
                    let _ = player.tell(host, Text::literal("🌿 Busca: /natureza deserto"));
                }
            }
            2 => {
                close_menu(host, uuid);
                if let (Some(player), Some((_, tx, tz, _))) = (host.player(uuid), current.target) {
                    player.entity().run_command(
                        host,
                        &format!("spreadplayers {tx} {tz} 0 8 false @s"),
                        PermissionLevel::Gamemasters,
                        true,
                    );
                }
            }
            3 => {
                reset(host, uuid);
                open_menu(host, uuid, current.page);
            }
            8 => close_menu(host, uuid),
            45 => open_menu(host, uuid, current.page.saturating_sub(1)),
            53 => open_menu(host, uuid, current.page + 1),
            slot @ 9..=44 => {
                if let Some((id, name, _)) = biome(current.page * PAGE + slot - 9) {
                    close_menu(host, uuid);
                    track(host, uuid, &format!("minecraft:{id}"), name);
                }
            }
            _ => {}
        }
        Flow::Cancel
    }
}

#[mod_api::sunrise_mod]
impl Hooks for EclipseNatureCompass {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.menu_part("minecraft:generic_9x6", CompassMenuPart);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        if let Ok(mut guard) = STATE.lock() {
            *guard = None;
        }
        if let Ok(mut ticks) = TICKS.lock() {
            *ticks = 0;
        }
    }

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
            let mut current = state(uuid);
            let Some((name, tx, tz, arrived)) = current.target.clone() else { continue };
            let Some(pos) = player.entity().position(host) else { continue };
            player.action_bar(host, Text::literal(&hud(pos[0], pos[2], &name, tx, tz)));
            if !arrived && blocks_left(pos[0], pos[2], tx, tz) <= 16 {
                current.target = Some((name.clone(), tx, tz, true));
                save(uuid, current);
                player.tell(host, Text::literal(&format!("🎉 Você chegou em {name}! X {tx} Z {tz}")));
            }
        }
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent) -> Flow {
        let is_compass = |id: Option<String>| id.as_deref() == Some(ITEM_ID);
        let found = match &host {
            HostSide::Server(server) => is_compass(
                event.click.stack.item().id(*server).map(str::to_string),
            ),
            HostSide::Client(client) => is_compass(
                event.click.stack.item().id(*client).map(str::to_string),
            ),
        };
        if !found {
            return Flow::Continue;
        }
        match host {
            HostSide::Server(server) => {
                let uuid = event.click.player;
                open_menu(server, uuid, state(uuid).page);
                *event.cancellation_result = InteractionResult::SuccessServer;
            }
            HostSide::Client(_) => *event.cancellation_result = InteractionResult::Success,
        }
        Flow::Cancel
    }


    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::op("natureza", 0).executes(|host, source, _| {
            if let CommandSource::Player { player, .. } = source {
                open_menu(host, player.uuid(), state(player.uuid()).page);
            }
            Ok(1)
        }));
        for name in ["natureza <bioma:string>", "bioma <bioma:string>"] {
            event.commands.push(Command::op(name, 0).executes(|host, source, invocation| {
                if let CommandSource::Player { player, .. } = source {
                    if let Some(CommandArgumentValue::String(query)) = invocation.argument("bioma") {
                        match find_biome(&query) {
                            Some((id, biome_name)) => track(host, player.uuid(), &id, &biome_name),
                            None if query.contains(':') => {
                                track(host, player.uuid(), &query, &query)
                            }
                            None => {
                                let _ = player.tell(
                                    host,
                                    Text::literal("🌿 Não conheço esse bioma. Usa /natureza."),
                                );
                            }
                        }
                    }
                }
                Ok(1)
            }));
        }
        event.commands.push(Command::op("natureza_parar", 0).executes(|host, source, _| {
            if let CommandSource::Player { player, .. } = source {
                reset(host, player.uuid());
            }
            Ok(1)
        }));
        event.commands.push(Command::op("bussola_natureza", 0).executes(|host, source, _| {
            if let CommandSource::Player { player, .. } = source {
                if let Some(item) = stack(host, ITEM_ID, "Bússola da Natureza Eclipse") {
                    let _ = player.give_stack(host, item);
                }
            }
            Ok(1)
        }));
    }
}
