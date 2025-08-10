use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use crate::load::{resources::Resources, strip_mc_prefix};

// ===== DATA STRUCTURES =====

#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub id: String,
    pub display_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Entity {
    pub id: String,
    pub display_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Effect {
    pub id: String,
    pub display_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amplifier: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Biome {
    pub id: String,
    pub display_name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Structure {
    pub id: String,
    pub display_name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Dimension {
    pub id: String,
    pub display_name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Location {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub z: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdvancementSubj {
    pub id: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Stat {
    pub stat_type: String,
    pub target: String,
    pub display_name: String,
    pub value: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct Subject {
    #[serde(flatten)]
    pub base: BaseSubject,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub supplements: Vec<Supplement>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum BaseSubject {
    Item(Item),
    Entity(Entity),
    Effect(Effect),
    Biome(Biome),
    Structure(Structure),
    Dimension(Dimension),
    Location(Location),
    Advancement(AdvancementSubj),
    Stat(Stat),
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum Supplement {
    #[serde(rename = "item")]
    Enchantment(Item),
    #[serde(rename = "item")]
    CustomName(Item),
    #[serde(rename = "item")]
    DyeColor(Item),
    #[serde(rename = "entity")]
    Entity(Entity),
    #[serde(rename = "effect")]
    Effect(Effect),
    #[serde(rename = "biome")]
    Biome(Biome),
}

#[derive(Deserialize)]
pub struct Criteria {
    pub trigger: String,
    pub conditions: Option<serde_json::Value>,
}

// ===== UTILITY FUNCTIONS =====

fn to_roman_numeral(num: i32) -> String {
    match num {
        1 => "I".to_string(), 2 => "II".to_string(), 3 => "III".to_string(), 4 => "IV".to_string(), 5 => "V".to_string(),
        6 => "VI".to_string(), 7 => "VII".to_string(), 8 => "VIII".to_string(), 9 => "IX".to_string(), 10 => "X".to_string(),
        _ => num.to_string(),
    }
}

fn title_case(s: &str) -> String {
    s.split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn ensure_array(value: &serde_json::Value) -> Vec<&serde_json::Value> {
    match value {
        serde_json::Value::Array(arr) => arr.iter().collect(),
        other => vec![other],
    }
}

fn extract_min_value(value: Option<&serde_json::Value>) -> Option<i32> {
    value.and_then(|v| match v {
        serde_json::Value::Number(n) => n.as_i64().map(|x| x as i32),
        serde_json::Value::Object(obj) => obj.get("min").and_then(|min| min.as_i64().map(|x| x as i32)),
        _ => None,
    })
}

fn is_inverted_condition(obj: &serde_json::Value) -> bool {
    obj.get("condition").and_then(|v| v.as_str()) == Some("minecraft:inverted")
}

// ===== ID PROCESSING =====

fn expand_id(id: &str, resources: &Resources) -> Vec<String> {
    if id.starts_with('#') {
        resources.lookup_tag(id, &mut HashSet::new())
    } else {
        vec![strip_mc_prefix(id).to_string()]
    }
}

fn extract_ids(value: &serde_json::Value, resources: &Resources) -> Vec<String> {
    match value {
        serde_json::Value::String(s) => expand_id(s, resources),
        serde_json::Value::Array(arr) => arr.iter()
            .filter_map(|v| v.as_str())
            .flat_map(|s| expand_id(s, resources))
            .collect(),
        _ => Vec::new(),
    }
}

fn get_ids_from_fields(obj: &serde_json::Value, fields: &[&str], resources: &Resources) -> Vec<String> {
    fields.iter()
        .find_map(|field| obj.get(field).map(|value| extract_ids(value, resources)))
        .filter(|ids| !ids.is_empty())
        .unwrap_or_default()
}

// ===== EFFECT PROCESSING =====

fn normalize_effect_id(effect_id: &str) -> String {
    match effect_id {
        "swiftness" => "speed".to_string(),
        "healing" => "instant_health".to_string(),
        "harming" => "instant_damage".to_string(),
        "leaping" => "jump_boost".to_string(),
        _ => effect_id.to_string(),
    }
}

fn parse_effect_id(id: &str) -> (String, Option<String>) {
    let (clean_id, variant) = if let Some(stripped) = id.strip_prefix("strong_") {
        (stripped.to_string(), Some("strong".to_string()))
    } else if let Some(stripped) = id.strip_prefix("long_") {
        (stripped.to_string(), Some("long".to_string()))
    } else {
        (id.to_string(), None)
    };
    
    (normalize_effect_id(&clean_id), variant)
}

fn is_potion_variant(potion_id: &str) -> bool {
    matches!(potion_id, "mundane" | "awkward" | "thick" | "water")
}

// ===== DISPLAY NAME BUILDERS =====

fn build_item_display_name(item_id: &str, resources: &Resources) -> String {
    resources.translate(item_id).unwrap_or_else(|| item_id.replace('_', " "))
}

fn build_entity_display_name(entity_id: &str, resources: &Resources) -> String {
    resources.translate_entity(entity_id).unwrap_or_else(|| entity_id.replace('_', " "))
}

fn build_effect_display_name(effect_id: &str, resources: &Resources) -> String {
    resources.translate(effect_id).unwrap_or_else(|| {
        println!("[DISPLAY] effect {} -> NO TRANSLATION", effect_id);
        effect_id.replace('_', " ")
    })
}

fn build_biome_display_name(biome_id: &str, resources: &Resources) -> String {
    resources.translate(biome_id).unwrap_or_else(|| {
        println!("[DISPLAY] biome {} -> NO TRANSLATION", biome_id);
        biome_id.replace('_', " ")
    })
}

fn build_enchantment_display_name(enchant_id: &str, level: Option<i32>, resources: &Resources) -> String {
    let base_name = resources.translate(enchant_id).unwrap_or_else(|| {
        println!("[DISPLAY] enchantment {} -> NO TRANSLATION", enchant_id);
        enchant_id.replace('_', " ")
    });
    
    match level {
        Some(lvl) if lvl > 1 => format!("{} {}", base_name, to_roman_numeral(lvl)),
        _ => base_name,
    }
}

fn build_stat_display_name(stat_type: &str, target: &str, resources: &Resources) -> String {
    let target_name = resources.translate(target)
        .or_else(|| resources.translate_entity(target))
        .unwrap_or_else(|| {
            println!("[DISPLAY] stat target {} -> NO TRANSLATION", target);
            target.replace('_', " ")
        });
    
    if stat_type == "custom" {
        target_name
    } else {
        let type_name = resources.translate(stat_type).unwrap_or_else(|| {
            println!("[DISPLAY] stat type {} -> NO TRANSLATION", stat_type);
            stat_type.replace('_', " ")
        });
        format!("{}: {}", type_name, target_name)
    }
}

fn build_effect_supplement_display_name(effect_id: &str, amplifier: Option<i32>, variant: Option<&str>, resources: &Resources) -> String {
    let base_name = build_effect_display_name(effect_id, resources);
    
    // add amplifier only when no variant present
    if variant.is_none() {
        if let Some(amp) = amplifier {
            if amp > 0 {
                return format!("{} {}", base_name, to_roman_numeral(amp + 1));
            }
        }
    }
    
    base_name
}

// ===== SUBJECT CREATORS =====

fn create_item_subjects(ids: Vec<String>, count: Option<i32>, variant: Option<String>, resources: &Resources) -> Vec<Subject> {
    let transformed_ids: Vec<String> = ids.into_iter()
        .filter_map(|id| this_filter_sucks(&id))
        .collect::<std::collections::HashSet<_>>() // dedupe
        .into_iter()
        .collect();
    
    transformed_ids.into_iter().map(|id| {
        let display_name = build_item_display_name(&id, resources);
        Subject {
            base: BaseSubject::Item(Item { id, display_name, count, variant: variant.clone() }),
            supplements: Vec::new(),
        }
    }).collect()
}

// llm ezpz
fn this_filter_sucks(item: &str) -> Option<String> {
    let current = item;

    let after_patterns = if current.ends_with("_wall_fan") {
        current.replace("_wall_fan", "_fan")
    } else if current.ends_with("_wall_sign") {
        current.replace("_wall_sign", "_sign")
    } else if current.contains("_wall_") {
        current.replace("_wall_", "_")
    } else if current.starts_with("potted_") {
        current.replace("potted_", "")
    } else if current.ends_with("_candle_cake") {
        "cake".to_string()
    } else {
        current.to_string()
    };

    let final_result = match after_patterns.as_str() {
        "cave_air" | "void_air" | "powder_snow" => return None,
        "potatoes" => "potato",
        "carrots" => "carrot", 
        "beetroots" => "beetroot",
        "melon_stem" => "melon_seeds",
        "pumpkin_stem" => "pumpkin_seeds",
        "attached_melon_stem" => "melon_seeds",
        "attached_pumpkin_stem" => "pumpkin_seeds",
        "pitcher_crop" => "pitcher_pod",
        "torchflower_crop" => "torchflower_seeds",
        "cocoa" => "cocoa_beans",
        "twisting_vines_plant" => "twisting_vines",
        "weeping_vines_plant" => "weeping_vines", 
        "cave_vines" => "glow_berries",
        "cave_vines_plant" => "glow_berries",
        "kelp_plant" => "kelp",
        "big_dripleaf_stem" => "big_dripleaf",
        "azalea_bush" => "azalea",
        "flowering_azalea_bush" => "flowering_azalea",
        "tall_seagrass" => "seagrass",

        "fire" => return None,
        "soul_fire" => return None, 
        "lava" => return None, 
        "flowing_lava" => return None, 
        // "nether_portal" => "obsidian", 
        "redstone_wire" => "redstone",
        "tripwire" => "string",
        "bamboo_sapling" => "bamboo",
        "water_cauldron" => "cauldron", // + lava and water. whatever
        "lava_cauldron" => "cauldron",
        "frosted_ice" => "ice",

        // materials from trims
        "iron" => "iron_ore",
        "gold" => "gold_ore",
        "copper" => "copper_ore", 
        "lapis" => "lapis_ore",
        "amethyst" => "amethyst_shard",
        "netherite" => "netherite_ingot",
        "resin" => "resin_clump",
        _ => &after_patterns,
    };
    
    Some(final_result.to_string())
}

fn create_entity_subject(id: String, variant: Option<String>, resources: &Resources) -> Subject {
    let display_name = build_entity_display_name(&id, resources);
    Subject {
        base: BaseSubject::Entity(Entity { id, display_name, variant }),
        supplements: Vec::new(),
    }
}

fn create_effect_subject(id: String, amplifier: Option<i32>, resources: &Resources) -> Subject {
    let (clean_id, variant) = parse_effect_id(&id);
    let display_name = build_effect_supplement_display_name(&clean_id, amplifier, variant.as_deref(), resources);
    Subject {
        base: BaseSubject::Effect(Effect { id: clean_id, display_name, amplifier, variant }),
        supplements: Vec::new(),
    }
}

fn create_biome_subject(id: String, resources: &Resources) -> Subject {
    let display_name = build_biome_display_name(&id, resources);
    Subject {
        base: BaseSubject::Biome(Biome { id, display_name }),
        supplements: Vec::new(),
    }
}

fn create_structure_subject(id: String) -> Subject {
    let display_name = title_case(&id.replace('_', " "));
    Subject {
        base: BaseSubject::Structure(Structure { id, display_name }),
        supplements: Vec::new(),
    }
}

fn create_dimension_subject(id: String) -> Subject {
    let display_name = title_case(&id.replace('_', " "));
    Subject {
        base: BaseSubject::Dimension(Dimension { id, display_name }),
        supplements: Vec::new(),
    }
}

// ===== SUPPLEMENT CREATORS =====

fn create_enchantment_supplement(id: String, level: Option<i32>, resources: &Resources) -> Supplement {
    let display_name = build_enchantment_display_name(&id, level, resources);
    
    Supplement::Enchantment(Item {
        id: "enchanted_book".to_string(),
        display_name,
        count: None,
        variant: None,
    })
}

fn create_custom_name_supplement(name: String) -> Supplement {
    Supplement::CustomName(Item {
        id: "name_tag".to_string(),
        display_name: name,
        count: None,
        variant: None,
    })
}

fn create_dye_color_supplement(color: String, resources: &Resources) -> Supplement {
    let display_name = resources.translate(&color).unwrap_or_else(|| title_case(&color.replace('_', " ")));
    
    Supplement::DyeColor(Item {
        id: format!("{}_dye", color),
        display_name,
        count: None,
        variant: None,
    })
}

fn create_effect_supplement(id: String, amplifier: Option<i32>, resources: &Resources) -> Supplement {
    // special case: turtle master becomes turtle helmet item
    if id.contains("turtle_master") {
        let variant = if id.starts_with("strong_") {
            Some("strong".to_string())
        } else if id.starts_with("long_") {
            Some("long".to_string())
        } else {
            None
        };
        // enchantments turn to items anyway :)
        return Supplement::Enchantment(Item {
            id: "turtle_helmet".to_string(),
            display_name: "Turtle Master".to_string(),
            count: None,
            variant,
        });
    }
    
    let (clean_id, variant) = parse_effect_id(&id);
    let display_name = build_effect_supplement_display_name(&clean_id, amplifier, variant.as_deref(), resources);
    
    Supplement::Effect(Effect {
        id: clean_id,
        display_name,
        amplifier,
        variant,
    })
}

fn create_entity_supplement(id: String, variant: Option<String>, resources: &Resources) -> Supplement {
    let display_name = build_entity_display_name(&id, resources);
    Supplement::Entity(Entity { id, display_name, variant })
}

fn create_biome_supplement(id: String, resources: &Resources) -> Supplement {
    let display_name = build_biome_display_name(&id, resources);
    Supplement::Biome(Biome { id, display_name })
}

// ===== MAIN EXTRACTION =====

pub fn extract_subjects(conditions: &serde_json::Value, trigger: Option<&str>, resources: &Resources) -> Vec<Subject> {
    let Some(obj) = conditions.as_object() else { return Vec::new() };
    
    let mut subjects = Vec::new();
    
    if let Some(trigger_str) = trigger {
        subjects.extend(extract_trigger_subjects(trigger_str, resources));
    }
    
    for (key, value) in obj {
        subjects.extend(match key.as_str() {
            "items" | "item" | "blocks" | "block" | "fired_from_weapon" => extract_items(value, resources),
            "entity" | "source" | "cause" | "bystander" | "lightning" | "victims" | 
            "parent" | "partner" | "child" | "projectile" => extract_entities(value, resources),
            "villager" => extract_entities_with_type(value, Some("villager"), resources),
            "player" => extract_players(value, resources),
            "damage" | "killing_blow" => extract_damage(value, resources),
            "effects" => extract_effects(value, resources),
            "potion" => extract_stored_potions(value, resources),
            "location" => extract_location(value, resources),
            "recipe_id" => extract_recipes(value, resources),
            "loot_table" => extract_loot_tables(value, resources),
            "advancement" => extract_advancement_conditions(value),
            _ => Vec::new(),
        });
    }
    
    subjects
}

fn extract_trigger_subjects(trigger: &str, resources: &Resources) -> Vec<Subject> {
    match strip_mc_prefix(trigger) {
        "fishing_rod_hooked" => create_item_subjects(vec!["fishing_rod".to_string()], None, None, resources),
        "cured_zombie_villager" => vec![create_entity_subject("zombie_villager".to_string(), None, resources)],
        _ => Vec::new(),
    }
}

// ===== ITEM EXTRACTION =====

fn extract_items(value: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    match value {
        serde_json::Value::String(id) => {
            let item_ids = expand_id(id, resources);
            create_item_subjects(item_ids, None, None, resources)
        },
        _ => ensure_array(value).into_iter().flat_map(|obj| extract_single_item(obj, resources)).collect()
    }
}

fn extract_single_item(item_obj: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    let mut item_ids = get_ids_from_fields(item_obj, &["items", "item"], resources);
    let count = extract_min_value(item_obj.get("count"));
    let (mut variant, custom_name) = extract_item_properties(item_obj);
    let mut supplements = Vec::new();
    
    if let Some(predicates) = item_obj.get("predicates") {
        let stored_enchantment_subjects = extract_stored_enchantments(predicates, resources);
        if !stored_enchantment_subjects.is_empty() {
            return stored_enchantment_subjects;
        }


        supplements.extend(extract_item_predicates(predicates, resources));
        if item_ids.is_empty() {
            if let Some(trim_material) = extract_trim_material(predicates) {
                item_ids.push(trim_material);
            }
        }
    }
    
    if let Some(components) = item_obj.get("components") {
        supplements.extend(extract_item_components(components, resources));
    }
    
    // check for potion variants if no variant yet
    if variant.is_none() && item_ids.iter().any(|id| id.contains("potion")) {
        if let Some(predicates) = item_obj.get("predicates") {
            variant = extract_potion_variant(predicates, item_obj.get("components"));
        }
    }
    
    if item_ids.is_empty() && supplements.iter().any(|s| matches!(s, Supplement::Enchantment(_))) {
        let subjects = vec![Subject {
            base: BaseSubject::Item(Item {
                id: "anvil".to_string(),
                display_name: "Enchanted item".to_string(),
                count: None,
                variant: None,
            }),
            supplements: supplements.clone(),
        }];
        return subjects;
    }
    
    if item_ids.is_empty() { return Vec::new() }
    
    let mut subjects = create_item_subjects(item_ids, count, variant, resources);
    
    // apply supplements to all subjects
    for subject in &mut subjects {
        subject.supplements.extend(supplements.clone());
        if let Some(ref name) = custom_name {
            subject.supplements.push(create_custom_name_supplement(name.clone()));
        }
    }
    
    subjects
}

fn extract_item_properties(item_obj: &serde_json::Value) -> (Option<String>, Option<String>) {
    let mut variant = None;
    let mut custom_name = None;
    
    if let Some(components) = item_obj.get("components") {
        if let Some(instrument) = components.get("minecraft:instrument").and_then(|v| v.as_str()) {
            variant = Some(strip_mc_prefix(instrument).to_string());
        }
        if let Some(name) = components.get("minecraft:custom_name").and_then(|v| v.as_str()) {
            custom_name = Some(name.to_string());
        }
    }
    
    if custom_name.is_none() {
        if let Some(predicates) = item_obj.get("predicates") {
            if let Some(name) = predicates.get("minecraft:custom_name").and_then(|v| v.as_str()) {
                custom_name = Some(name.to_string());
            }
            
            if variant.is_none() {
                variant = extract_firework_variant(predicates)
                    .or_else(|| extract_potion_variant(predicates, item_obj.get("components")));
            }
        }
    }
    
    (variant, custom_name)
}

fn extract_stored_enchantments(predicates: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    let mut subjects = Vec::new();
    
    if let Some(enchant_array) = predicates.get("stored_enchantments").and_then(|v| v.as_array()) {
        for enchantment in enchant_array {
            if let Some(enchant_id) = enchantment.get("enchantments").and_then(|v| v.as_str()) {
                let id = strip_mc_prefix(enchant_id).to_string();
                let level = extract_min_value(enchantment.get("levels"));
                let display_name = build_enchantment_display_name(&id, level, resources);
                
                subjects.push(Subject {
                    base: BaseSubject::Item(Item {
                        id: "enchanted_book".to_string(),
                        display_name,
                        count: None,
                        variant: None,
                    }),
                    supplements: Vec::new(),
                });
            }
        }
    }
    
    subjects
}

fn extract_item_predicates(predicates: &serde_json::Value, resources: &Resources) -> Vec<Supplement> {
    let mut supplements = Vec::new();
    
    // handle enchantments
    if let Some(enchant_array) = predicates.get("enchantments").and_then(|v| v.as_array()) {
        for enchantment in enchant_array {
            if let Some(enchant_id) = enchantment.get("enchantments").and_then(|v| v.as_str()) {
                let id = strip_mc_prefix(enchant_id).to_string();
                let level = extract_min_value(enchantment.get("levels"));
                supplements.push(create_enchantment_supplement(id, level, resources));
            }
        }
    }
    
    // handle potion contents
    if let Some(potion_contents) = predicates.get("potion_contents") {
        let potion_id = match potion_contents {
            serde_json::Value::String(s) => Some(s.as_str()),
            serde_json::Value::Object(obj) => obj.get("potion").and_then(|v| v.as_str()),
            _ => None,
        };
        
        if let Some(id) = potion_id {
            let clean_id = strip_mc_prefix(id).to_string();
            // skip potion variants - they become item variants instead
            if !is_potion_variant(&clean_id) {
                let normalized_id = normalize_effect_id(&clean_id);
                supplements.push(create_effect_supplement(normalized_id, None, resources));
            }
        }
    }
    
    supplements
}

fn extract_item_components(components: &serde_json::Value, resources: &Resources) -> Vec<Supplement> {
    let mut supplements = Vec::new();
    
    // suspicious stew effects
    if let Some(stew_effects) = components.get("minecraft:suspicious_stew_effects").and_then(|v| v.as_array()) {
        for effect in stew_effects {
            if let Some(effect_id) = effect.get("id").and_then(|v| v.as_str()) {
                let clean_id = strip_mc_prefix(effect_id).to_string();
                let normalized_id = normalize_effect_id(&clean_id);
                let amplifier = extract_min_value(effect.get("amplifier"));
                supplements.push(create_effect_supplement(normalized_id, amplifier, resources));
            }
        }
    }
    
    // potion contents
    if let Some(potion_contents) = components.get("minecraft:potion_contents") {
        if let Some(potion_id) = potion_contents.get("potion").and_then(|v| v.as_str()) {
            let clean_id = strip_mc_prefix(potion_id).to_string();
            if !is_potion_variant(&clean_id) {
                let normalized_id = normalize_effect_id(&clean_id);
                supplements.push(create_effect_supplement(normalized_id, None, resources));
            }
        }
    }
    
    // dyed color
    if let Some(dyed_color) = components.get("minecraft:dyed_color").and_then(|v| v.as_i64()) {
        if let Some(color_name) = get_dye_color_name(dyed_color as i32) {
            supplements.push(create_dye_color_supplement(color_name, resources));
        }
    }
    
    supplements
}

fn get_dye_color_name(decimal_value: i32) -> Option<String> {
    let color = match decimal_value {
        16383998 | 15790320 => "white", 16351261 => "orange", 13061821 => "magenta", 
        3847130 => "light_blue", 16701501 => "yellow", 8439583 => "lime", 15961002 => "pink",
        4673362 => "gray", 10329495 => "light_gray", 1481884 => "cyan", 8991416 => "purple",
        3949738 => "blue", 8606770 => "brown", 6192150 => "green", 11546150 => "red", 1908001 => "black",
        _ => return None,
    };
    Some(color.to_string())
}

fn extract_firework_variant(predicates: &serde_json::Value) -> Option<String> {
    predicates.get("minecraft:fireworks")?
        .get("explosions")?
        .get("contains")?.as_array()?
        .iter()
        .find_map(|explosion| explosion.get("shape")?.as_str())
        .map(|s| s.to_string())
}

fn extract_potion_variant(predicates: &serde_json::Value, components: Option<&serde_json::Value>) -> Option<String> {
    // check predicates first
    if let Some(potion_contents) = predicates.get("potion_contents") {
        let potion_id = match potion_contents {
            serde_json::Value::String(s) => Some(s.as_str()),
            serde_json::Value::Object(obj) => obj.get("potion").and_then(|v| v.as_str()),
            _ => None,
        };
        
        if let Some(id) = potion_id {
            let clean_id = strip_mc_prefix(id).to_string();
            if is_potion_variant(&clean_id) {
                return Some(clean_id);
            }
        }
    }
    
    // check components
    if let Some(components) = components {
        if let Some(potion_contents) = components.get("minecraft:potion_contents") {
            if let Some(potion_id) = potion_contents.get("potion").and_then(|v| v.as_str()) {
                let clean_id = strip_mc_prefix(potion_id).to_string();
                if is_potion_variant(&clean_id) {
                    return Some(clean_id);
                }
            }
        }
    }
    
    None
}

fn extract_trim_material(predicates: &serde_json::Value) -> Option<String> {
    let material = predicates.get("minecraft:trim")?.get("material")?.as_str()?;
    let material_id = strip_mc_prefix(material).to_string();
    Some(material_id)
}

// ===== ENTITY EXTRACTION =====

fn extract_entities(value: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    extract_entities_with_type(value, None, resources)
}

fn extract_entities_with_type(value: &serde_json::Value, hardcoded_type: Option<&str>, resources: &Resources) -> Vec<Subject> {
    let mut subjects = Vec::new();
    
    for entity_obj in ensure_array(value) {
        if is_inverted_condition(entity_obj) { continue }
        
        let entity_types = match hardcoded_type {
            Some(fixed_type) => vec![fixed_type.to_string()],
            None => find_entity_types(entity_obj, resources),
        };
        
        if !entity_types.is_empty() {
            for entity_type in entity_types {
                if let Some(subject) = extract_single_entity(entity_obj, &entity_type, resources) {
                    subjects.push(subject);
                }
                subjects.extend(extract_nbt_subjects(entity_obj, &entity_type, resources));
            }
        } else {
            subjects.extend(extract_standalone_effects(entity_obj, resources));
        }
        
        subjects.extend(extract_entity_resources(entity_obj, resources));
    }
    
    subjects
}

fn find_entity_types(value: &serde_json::Value, resources: &Resources) -> Vec<String> {
    let serde_json::Value::Object(obj) = value else { return Vec::new() };
    
    // check direct type field
    if let Some(type_value) = obj.get("type") {
        let types = extract_ids(type_value, resources).into_iter()
            .filter(|type_str| !type_str.contains("player"))
            .collect::<Vec<_>>();
        if !types.is_empty() { return types }
    }
    
    // check component variants
    if let Some(components) = obj.get("components").and_then(|v| v.as_object()) {
        for (key, _) in components {
            if key.ends_with("/variant") {
                let entity_type = key.replace("/variant", "");
                let clean_type = strip_mc_prefix(&entity_type);
                if !clean_type.contains("player") {
                    return vec![clean_type.to_string()];
                }
            }
        }
    }
    
    // recursively check nested objects
    for key in ["predicate", "type_specific"] {
        if let Some(nested_value) = obj.get(key) {
            let nested_types = find_entity_types(nested_value, resources);
            if !nested_types.is_empty() { return nested_types }
        }
    }
    
    // check all other nested values
    for (key, nested_value) in obj {
        if !["predicate", "type_specific"].contains(&key.as_str()) {
            let nested_types = find_entity_types(nested_value, resources);
            if !nested_types.is_empty() { return nested_types }
        }
    }
    
    Vec::new()
}

fn extract_single_entity(entity_obj: &serde_json::Value, entity_type: &str, resources: &Resources) -> Option<Subject> {
    let mut variant = extract_entity_variant(entity_obj);
    let mut custom_name = None;
    let mut supplements = Vec::new();
    
    let effects_source = if entity_obj.get("condition").and_then(|v| v.as_str()) == Some("minecraft:entity_properties") {
        entity_obj.get("predicate")
    } else {
        Some(entity_obj)
    };
    
    if let Some(effects_obj) = effects_source.and_then(|src| src.get("effects")) {
        supplements.extend(extract_effects_from_entity(effects_obj, resources));
    }
    
    if let Some(nbt) = get_entity_nbt(entity_obj) {
        if let Some(name) = extract_custom_name_from_nbt(nbt) {
            custom_name = Some(name);
        }
        if let Some(nbt_variant) = extract_variant_from_nbt(nbt, entity_type) {
            variant = Some(nbt_variant);
        }
        supplements.extend(extract_nbt_supplements(nbt, entity_type, resources));
    }
    
    if let Some(name) = custom_name {
        supplements.push(create_custom_name_supplement(name));
    }
    
    let mut subject = create_entity_subject(entity_type.to_string(), variant, resources);
    subject.supplements = supplements;
    Some(subject)
}

fn extract_entity_variant(entity_obj: &serde_json::Value) -> Option<String> {
    for source in [entity_obj, entity_obj.get("predicate").unwrap_or(&serde_json::Value::Null)] {
        // check components for variant
        if let Some(components) = source.get("components").and_then(|v| v.as_object()) {
            for (key, value) in components {
                if key.ends_with("/variant") {
                    if let Some(variant_str) = value.as_str() {
                        return Some(strip_mc_prefix(variant_str).to_string());
                    }
                }
            }
        }
        
        // check direct variant field
        if let Some(variant_str) = source.get("variant").and_then(|v| v.as_str()) {
            return Some(strip_mc_prefix(variant_str).to_string());
        }
        
        // check type_specific variant
        if let Some(type_specific) = source.get("type_specific") {
            if let Some(variant_str) = type_specific.get("variant").and_then(|v| v.as_str()) {
                return Some(strip_mc_prefix(variant_str).to_string());
            }
        }
    }
    None
}

fn extract_entity_resources(entity_obj: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    let mut subjects = Vec::new();
    
    // extract location resources
    for source in [entity_obj, entity_obj.get("predicate").unwrap_or(&serde_json::Value::Null)] {
        if let Some(location) = source.get("location") {
            subjects.extend(extract_location_predicate(location, resources));
            break;
        }
    }
    
    // extract equipment resources
    for source in [entity_obj, entity_obj.get("predicate").unwrap_or(&serde_json::Value::Null)] {
        if let Some(equipment) = source.get("equipment") {
            subjects.extend(extract_equipment(equipment, resources));
            break;
        }
    }
    
    subjects
}

fn extract_standalone_effects(entity_obj: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    let predicate = entity_obj.get("predicate").unwrap_or(entity_obj);
    
    if let Some(effects_obj) = predicate.get("effects") {
        extract_effects_from_entity(effects_obj, resources).into_iter()
            .filter_map(|supplement| match supplement {
                Supplement::Effect(effect) => Some(Subject {
                    base: BaseSubject::Effect(effect),
                    supplements: Vec::new(),
                }),
                _ => None,
            })
            .collect()
    } else {
        Vec::new()
    }
}

// ===== PLAYER EXTRACTION =====

fn extract_players(value: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    let mut subjects = Vec::new();
    
    for player_obj in ensure_array(value) {
        if is_inverted_condition(player_obj) { continue }
        
        let predicate = player_obj.get("predicate").unwrap_or(player_obj);
        
        // extract effects as standalone subjects
        if let Some(effects_obj) = predicate.get("effects") {
            subjects.extend(extract_effects_from_entity_as_subjects(effects_obj, resources));
        }
        
        // extract equipment
        for equipment_source in [player_obj, predicate] {
            if let Some(equipment) = equipment_source.get("equipment") {
                subjects.extend(extract_equipment(equipment, resources));
            }
        }
        
        // extract vehicle info
        if let Some(vehicle) = predicate.get("vehicle") {
            subjects.extend(extract_vehicle_with_location(vehicle, resources));
        }
        
        subjects.extend(extract_player_resources(predicate, resources));
        
        // extract player terms
        if let Some(terms) = player_obj.get("terms").and_then(|v| v.as_array()) {
            subjects.extend(extract_player_terms(terms, resources));
        }
    }
    
    subjects
}

fn extract_player_resources(predicate: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    let mut subjects = Vec::new();
    
    if let Some(location) = predicate.get("location") {
        subjects.extend(extract_location(location, resources));
    }
    
    // extract stepping_on blocks
    if let Some(stepping_on) = predicate.get("stepping_on") {
        if let Some(block_data) = stepping_on.get("block") {
            match block_data {
                serde_json::Value::String(block_str) => {
                    let block_ids = expand_id(block_str, resources);
                    subjects.extend(create_item_subjects(block_ids, None, None, resources));
                }
                serde_json::Value::Object(_) => {
                    if let Some(blocks) = block_data.get("blocks") {
                        let block_ids = extract_ids(blocks, resources);
                        if !block_ids.is_empty() {
                            let variant = extract_block_state_variant(block_data);
                            subjects.extend(create_item_subjects(block_ids, None, variant, resources));
                        }
                    }
                }
                _ => {}
            }
        }
    }
    
    if let Some(type_specific) = predicate.get("type_specific") {
        subjects.extend(extract_type_specific_data(type_specific, resources));
    }
    
    subjects
}

fn extract_player_terms(terms: &[serde_json::Value], resources: &Resources) -> Vec<Subject> {
    let mut subjects = Vec::new();
    
    for term in terms {
        if is_inverted_condition(term) { continue }
        
        if let Some(predicate) = term.get("predicate") {
            if let Some(location) = predicate.get("location") {
                subjects.extend(extract_location_predicate(location, resources));
            }
            
            if let Some(vehicle) = predicate.get("vehicle") {
                subjects.extend(extract_vehicle_with_location(vehicle, resources));
            }
            
            if let Some(equipment) = predicate.get("equipment") {
                subjects.extend(extract_equipment(equipment, resources));
            }
        }
        
        if let Some(nested_terms) = term.get("terms").and_then(|v| v.as_array()) {
            subjects.extend(extract_player_terms(nested_terms, resources));
        }
    }
    
    subjects
}

fn extract_vehicle_with_location(vehicle: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    let mut subjects = Vec::new();
    
    if let Some(vehicle_type) = vehicle.get("type").and_then(|v| v.as_str()) {
        for entity_id in expand_id(vehicle_type, resources) {
            subjects.push(create_entity_subject(entity_id, None, resources));
        }
    }
    
    if let Some(location) = vehicle.get("location") {
        subjects.extend(extract_location_predicate(location, resources));
    }
    
    if let Some(passenger) = vehicle.get("passenger") {
        if let Some(passenger_type) = passenger.get("type").and_then(|v| v.as_str()) {
            subjects.push(create_entity_subject(strip_mc_prefix(passenger_type).to_string(), None, resources));
        }
    }
    
    if let Some(passengers) = vehicle.get("passengers") {
        subjects.extend(extract_entities(passengers, resources));
    }
    
    if let Some(equipment) = vehicle.get("equipment") {
        subjects.extend(extract_equipment(equipment, resources));
    }
    
    subjects
}

// ===== DAMAGE EXTRACTION =====

fn extract_damage(value: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    let mut subjects = Vec::new();
    
    for role in ["source_entity", "direct_entity"] {
        if let Some(entity_data) = value.get(role) {
            let initial_count = subjects.len();
            subjects.extend(extract_entities(entity_data, resources));
            
            // fallback to equipment if no entities found
            if subjects.len() == initial_count {
                if let Some(equipment) = entity_data.get("equipment") {
                    subjects.extend(extract_equipment(equipment, resources));
                }
            }
        }
    }
    
    // check nested type data
    if let Some(type_data) = value.get("type") {
        for role in ["source_entity", "direct_entity"] {
            if let Some(entity_data) = type_data.get(role) {
                let initial_count = subjects.len();
                subjects.extend(extract_entities(entity_data, resources));
                
                if subjects.len() == initial_count {
                    if let Some(equipment) = entity_data.get("equipment") {
                        subjects.extend(extract_equipment(equipment, resources));
                    }
                }
            }
        }
    }
    
    subjects
}

// ===== EFFECT EXTRACTION =====

fn extract_effects(value: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    let Some(effects_obj) = value.as_object() else { return Vec::new() };
    
    effects_obj.iter()
        .filter_map(|(effect_id, props)| {
            let clean_id = strip_mc_prefix(effect_id).to_string();
            let normalized_id = normalize_effect_id(&clean_id);
            let amplifier = extract_min_value(props.get("amplifier"));
            Some(create_effect_subject(normalized_id, amplifier, resources))
        })
        .collect()
}

fn extract_effects_from_entity(effects_obj: &serde_json::Value, resources: &Resources) -> Vec<Supplement> {
    let Some(effects_map) = effects_obj.as_object() else { return Vec::new() };
    
    effects_map.iter()
        .filter_map(|(effect_id, props)| {
            let clean_id = strip_mc_prefix(effect_id).to_string();
            let normalized_id = normalize_effect_id(&clean_id);
            let amplifier = extract_min_value(props.get("amplifier"));
            Some(create_effect_supplement(normalized_id, amplifier, resources))
        })
        .collect()
}

fn extract_effects_from_entity_as_subjects(effects_obj: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    extract_effects_from_entity(effects_obj, resources).into_iter()
        .filter_map(|supplement| match supplement {
            Supplement::Effect(effect) => Some(Subject {
                base: BaseSubject::Effect(effect),
                supplements: Vec::new(),
            }),
            _ => None,
        })
        .collect()
}

fn extract_stored_potions(value: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    if let Some(effect_id) = value.as_str() {
        let clean_id = strip_mc_prefix(effect_id).to_string();
        
        // potion variants become item variants instead of effect supplements
        if is_potion_variant(&clean_id) {
            create_item_subjects(vec!["potion".to_string()], None, Some(clean_id), resources)
        } else {
            let normalized_id = normalize_effect_id(&clean_id);
            let supplements = vec![create_effect_supplement(normalized_id, None, resources)];
            let mut potion_subjects = create_item_subjects(vec!["potion".to_string()], None, None, resources);
            for subject in &mut potion_subjects {
                subject.supplements = supplements.clone();
            }
            potion_subjects
        }
    } else {
        Vec::new()
    }
}

// ===== LOCATION EXTRACTION =====

fn extract_location(value: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    let mut subjects = Vec::new();
    
    for location_obj in ensure_array(value) {
        if let Some(block_str) = location_obj.get("block").and_then(|v| v.as_str()) {
            let block_ids = expand_id(block_str, resources);
            subjects.extend(create_item_subjects(block_ids, None, None, resources));
        }
        
        let condition = location_obj.get("condition").and_then(|v| v.as_str());
        let predicate = location_obj.get("predicate").unwrap_or(location_obj);
        
        match condition {
            Some("minecraft:match_tool") => {
                if let Some(items) = predicate.get("items") {
                    subjects.extend(extract_items(&serde_json::json!({"items": items}), resources));
                }
            },
            Some("minecraft:location_check") => {
                subjects.extend(extract_location_predicate(predicate, resources));
            },
            Some("minecraft:inverted") => continue,
            _ => {
                subjects.extend(extract_location_predicate(predicate, resources));
            }
        }
        
        if let Some(terms) = location_obj.get("terms").and_then(|v| v.as_array()) {
            subjects.extend(extract_location_terms(terms, resources));
        }
    }
    
    subjects
}

fn extract_location_predicate(predicate: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    let mut subjects = Vec::new();
    
    subjects.extend(extract_location_components(predicate, resources));
    
    // extract fluid blocks
    if let Some(fluid_data) = predicate.get("fluid") {
        if let Some(fluids) = fluid_data.get("fluids") {
            let fluid_ids = extract_ids(fluids, resources);
            if !fluid_ids.is_empty() {
                subjects.extend(create_item_subjects(fluid_ids, None, None, resources));
            }
        }
    }
    
    if let Some(items) = predicate.get("items") {
        subjects.extend(extract_items(items, resources));
    }
    
    // extract blocks
    if let Some(block_data) = predicate.get("block") {
        if let Some(blocks) = block_data.get("blocks") {
            let block_ids = extract_ids(blocks, resources);
            if !block_ids.is_empty() {
                let variant = extract_block_state_variant(block_data);
                subjects.extend(create_item_subjects(block_ids, None, variant, resources));
            }
        }
    }
    
    subjects
}

fn extract_location_components(predicate: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    let mut subjects = Vec::new();
    
    // biomes
    if let Some(biome_value) = predicate.get("biomes") {
        let biome_ids = extract_ids(biome_value, resources);
        for biome_id in biome_ids {
            subjects.push(create_biome_subject(biome_id, resources));
        }
    }
    
    // structures
    if let Some(structure_value) = predicate.get("structures") {
        let structure_ids = extract_ids(structure_value, resources);
        for structure_id in structure_ids {
            subjects.push(create_structure_subject(structure_id));
        }
    }
    
    // dimension
    if let Some(dimension_str) = predicate.get("dimension").and_then(|v| v.as_str()) {
        let dimension_id = strip_mc_prefix(dimension_str).to_string();
        subjects.push(create_dimension_subject(dimension_id));
    }
    
    // positional coordinates
    if let Some(position) = predicate.get("position") {
        let x = position.get("x").cloned();
        let y = position.get("y").cloned();
        let z = position.get("z").cloned();
        
        if x.is_some() || y.is_some() || z.is_some() {
            subjects.push(Subject {
                base: BaseSubject::Location(Location {
                    x, y, z,
                }),
                supplements: Vec::new(),
            });
        }
    }
    
    subjects
}

fn extract_block_state_variant(block_data: &serde_json::Value) -> Option<String> {
    let state = block_data.get("state")?;
    let mut variant_parts = Vec::new();
    
    if let Some(instrument) = state.get("instrument").and_then(|v| v.as_str()) {
        variant_parts.push(instrument.to_string());
    }
    
    if let Some(note_value) = state.get("note") {
        let note_str = match note_value {
            serde_json::Value::String(s) => Some(s.clone()),
            serde_json::Value::Number(n) => Some(n.to_string()),
            _ => None,
        };
        if let Some(note) = note_str {
            variant_parts.push(note);
        }
    }
    
    if !variant_parts.is_empty() {
        Some(variant_parts.join("_"))
    } else {
        None
    }
}

fn extract_location_terms(terms: &[serde_json::Value], resources: &Resources) -> Vec<Subject> {
    let mut subjects = Vec::new();
    
    for term in terms {
        if let Some(block_str) = term.get("block").and_then(|v| v.as_str()) {
            let block_ids = expand_id(block_str, resources);
            subjects.extend(create_item_subjects(block_ids, None, None, resources));
        }
        
        if let Some(predicate) = term.get("predicate") {
            if let Some(items) = predicate.get("items") {
                subjects.extend(extract_items(&serde_json::json!({"items": items}), resources));
            }
            
            if let Some(block_data) = predicate.get("block") {
                if let Some(blocks) = block_data.get("blocks") {
                    let block_ids = extract_ids(blocks, resources);
                    if !block_ids.is_empty() {
                        let variant = extract_block_state_variant(block_data);
                        subjects.extend(create_item_subjects(block_ids, None, variant, resources));
                    }
                }
            }
        }
        
        if let Some(nested_terms) = term.get("terms").and_then(|v| v.as_array()) {
            subjects.extend(extract_location_terms(nested_terms, resources));
        }
    }
    
    subjects
}

// ===== MISC EXTRACTION =====

fn extract_recipes(value: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    if let Some(recipe_id) = value.as_str() {
        if let Some(item_id) = resources.recipes.get(recipe_id) {
            create_item_subjects(vec![item_id.clone()], None, None, resources)
        } else {
            println!("[WARN] Recipe not found: {}", recipe_id);
            Vec::new()
        }
    } else {
        Vec::new()
    }
}

fn extract_loot_tables(value: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    if let Some(loot_table_id) = value.as_str() {
        create_item_subjects(vec!["chest".to_string()], None, Some(loot_table_id.to_string()), resources)
    } else {
        Vec::new()
    }
}

fn extract_advancement_conditions(value: &serde_json::Value) -> Vec<Subject> {
    ensure_array(value).into_iter()
        .filter_map(|adv_obj| {
            adv_obj.as_str().map(|adv_id| {
                let clean_id = strip_mc_prefix(adv_id).to_string();
                Subject {
                    base: BaseSubject::Advancement(AdvancementSubj { id: clean_id }),
                    supplements: Vec::new(),
                }
            })
        })
        .collect()
}

fn extract_equipment(equipment: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    let Some(equipment_obj) = equipment.as_object() else { return Vec::new() };
    
    equipment_obj.values()
        .flat_map(|data| {
            if let Some(items_value) = data.get("items") {
                extract_items(&serde_json::json!({"items": items_value}), resources)
            } else if let Some(predicates) = data.get("predicates") {
                if let Some(trim_material) = extract_trim_material(predicates) {
                    create_item_subjects(vec![trim_material], None, None, resources)
                } else {
                    Vec::new()
                }
            } else {
                Vec::new()
            }
        })
        .collect()
}

fn extract_type_specific_data(type_specific: &serde_json::Value, resources: &Resources) -> Vec<Subject> {
    let mut subjects = Vec::new();
    
    // extract required advancements
    if let Some(advancements) = type_specific.get("advancements").and_then(|v| v.as_object()) {
        for (adv_id, required) in advancements {
            if required.as_bool() == Some(true) {
                let clean_id = strip_mc_prefix(adv_id).to_string();
                subjects.push(Subject {
                    base: BaseSubject::Advancement(AdvancementSubj { id: clean_id }),
                    supplements: Vec::new(),
                });
            }
        }
    }
    
    // extract stats
    if let Some(stats) = type_specific.get("stats").and_then(|v| v.as_array()) {
        for stat in stats {
            if let (Some(stat_type), Some(stat_target), Some(value)) = (
                stat.get("type").and_then(|v| v.as_str()),
                stat.get("stat").and_then(|v| v.as_str()),
                extract_min_value(stat.get("value"))
            ) {
                let clean_type = strip_mc_prefix(stat_type).to_string();
                let clean_target = strip_mc_prefix(stat_target).to_string();
                let display_name = build_stat_display_name(&clean_type, &clean_target, resources);
                subjects.push(Subject {
                    base: BaseSubject::Stat(Stat {
                        stat_type: clean_type,
                        target: clean_target,
                        display_name,
                        value,
                    }),
                    supplements: Vec::new(),
                });
            }
        }
    }
    
    // extract looking_at entities
    if let Some(looking_at) = type_specific.get("looking_at") {
        subjects.extend(extract_entities(&serde_json::json!([looking_at]), resources));
    }
    
    subjects
}

// ===== NBT PROCESSING =====

fn get_entity_nbt(entity_obj: &serde_json::Value) -> Option<&str> {
    for source in [entity_obj, entity_obj.get("predicate").unwrap_or(&serde_json::Value::Null)] {
        if let Some(nbt) = source.get("nbt").and_then(|v| v.as_str()) {
            return Some(nbt);
        }
    }
    None
}

fn extract_nbt_subjects(entity_obj: &serde_json::Value, entity_id: &str, resources: &Resources) -> Vec<Subject> {
    if let Some(nbt) = get_entity_nbt(entity_obj) {
        extract_additional_subjects_from_nbt(nbt, entity_id, resources)
    } else {
        Vec::new()
    }
}

fn extract_nbt_supplements(nbt: &str, entity_type: &str, resources: &Resources) -> Vec<Supplement> {
    let mut supplements = Vec::new();
    
    if entity_type == "panda" {
        if let Some(captures) = regex::Regex::new(r#"HiddenGene:\s*["\']([^"\']+)["\']"#)
            .ok().and_then(|re| re.captures(nbt))
        {
            if let Some(hidden_gene) = captures.get(1) {
                let variant = strip_mc_prefix(hidden_gene.as_str()).to_string();
                supplements.push(create_entity_supplement("panda".to_string(), Some(variant), resources));
            }
        }
    }
    
    if entity_type == "villager" {
        if let Some(captures) = regex::Regex::new(r#"type:\s*["\']([^"\']+)["\']"#)
            .ok().and_then(|re| re.captures(nbt))
        {
            if let Some(biome_type) = captures.get(1) {
                let biome_id = strip_mc_prefix(biome_type.as_str()).to_string();
                supplements.push(create_biome_supplement(biome_id, resources));
            }
        }
    }
    
    supplements
}

fn extract_custom_name_from_nbt(nbt: &str) -> Option<String> {
    regex::Regex::new(r#"CustomName:\s*["\']([^"\']+)["\']"#)
        .ok()?.captures(nbt)?.get(1)
        .map(|m| m.as_str().to_string())
}

fn extract_variant_from_nbt(nbt: &str, entity_id: &str) -> Option<String> {
    match entity_id {
        "villager" => extract_nbt_string(nbt, r#"profession:\s*["\']([^"\']+)["\']"#),
        "panda" => extract_nbt_string(nbt, r#"MainGene:\s*["\']([^"\']+)["\']"#)
            .or_else(|| extract_nbt_string(nbt, r#"Gene:\s*["\']([^"\']+)["\']"#)),
        "fox" => extract_nbt_string(nbt, r#"Type:\s*([^,}]+)"#)
            .map(|s| strip_mc_prefix(&s.trim_matches('"')).to_string()),
        "goat" => regex::Regex::new(r"IsScreamingGoat:\s*1b?").ok()
            .and_then(|re| re.is_match(nbt).then_some("screaming".to_string())),
        "horse" | "tropical_fish" => extract_nbt_number(nbt, r"Variant:\s*(\d+)"),
        "axolotl" | "parrot" | "rabbit" | "cat" | "llama" | "trader_llama" => extract_mapped_variant(nbt, entity_id),
        _ => None,
    }
}

fn extract_nbt_string(nbt: &str, pattern: &str) -> Option<String> {
    regex::Regex::new(pattern).ok()?.captures(nbt)?.get(1)
        .map(|m| strip_mc_prefix(m.as_str()).to_string())
}

fn extract_nbt_number(nbt: &str, pattern: &str) -> Option<String> {
    regex::Regex::new(pattern).ok()?.captures(nbt)?.get(1)
        .map(|m| m.as_str().to_string())
}

fn extract_mapped_variant(nbt: &str, entity_id: &str) -> Option<String> {
    let patterns = [r"Variant:\s*(\d+)", r"RabbitType:\s*(\d+)", r"CatType:\s*(\d+)", r"Type:\s*(\d+)"];
    
    for pattern in patterns {
        if let Some(captures) = regex::Regex::new(pattern).ok()?.captures(nbt) {
            if let Some(variant_str) = captures.get(1) {
                if let Ok(variant_num) = variant_str.as_str().parse::<i32>() {
                    if let Some(variant_name) = get_entity_variant_name(entity_id, variant_num) {
                        return Some(variant_name);
                    }
                }
            }
        }
    }
    None
}

fn get_entity_variant_name(entity: &str, variant_num: i32) -> Option<String> {
    let variant = match entity {
        "axolotl" => match variant_num {
            0 => "lucy", 1 => "wild", 2 => "gold", 3 => "cyan", 4 => "blue", _ => return None,
        },
        "parrot" => match variant_num {
            0 => "red_blue", 1 => "blue", 2 => "green", 3 => "yellow_blue", 4 => "gray", _ => return None,
        },
        "rabbit" => match variant_num {
            0 => "brown", 1 => "white", 2 => "black", 3 => "white_splotched", 
            4 => "gold", 5 => "salt", 99 => "evil", _ => return None,
        },
        "cat" => match variant_num {
            0 => "white", 1 => "tuxedo", 2 => "ginger", 3 => "siamese", 4 => "british_shorthair",
            5 => "calico", 6 => "persian", 7 => "ragdoll", 8 => "tabby", 9 => "black", 
            10 => "jellie", _ => return None,
        },
        "llama" | "trader_llama" => match variant_num {
            0 => "creamy", 1 => "white", 2 => "brown", 3 => "gray", _ => return None,
        },
        _ => return None,
    };
    Some(variant.to_string())
}

fn extract_additional_subjects_from_nbt(nbt: &str, entity_id: &str, resources: &Resources) -> Vec<Subject> {
    let mut subjects = Vec::new();
    
    // passengers
    if nbt.contains("Passengers:") {
        let passenger_matches = regex::Regex::new(r#"id:\s*["\']([^"\']+)["\']"#)
            .ok().map(|re| re.find_iter(nbt).collect::<Vec<_>>())
            .unwrap_or_default();
        
        for passenger_match in passenger_matches {
            let passenger_id = strip_mc_prefix(passenger_match.as_str()
                .trim_start_matches("id:")
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
            ).to_string();
            
            if passenger_id != entity_id {
                subjects.push(create_entity_subject(passenger_id, None, resources));
            }
        }
    }
    
    // items from nbt
    let item_patterns = [
        r#"Item:\s*\{[^}]*id:\s*["\']([^"\']+)["\']"#,
        r#"weapon:\s*\{[^}]*id:\s*["\']([^"\']+)["\']"#,
    ];
    
    for pattern in item_patterns {
        if let Some(regex) = regex::Regex::new(pattern).ok() {
            for captures in regex.captures_iter(nbt) {
                if let Some(item_id) = captures.get(1) {
                    subjects.extend(create_item_subjects(
                        vec![strip_mc_prefix(item_id.as_str()).to_string()], 
                        None, None, resources
                    ));
                }
            }
        }
    }
    
    // potions from nbt
    if let Some(regex) = regex::Regex::new(r#"potion:\s*["\']([^"\']+)["\']"#).ok() {
        for captures in regex.captures_iter(nbt) {
            if let Some(potion_id) = captures.get(1) {
                let clean_id = strip_mc_prefix(potion_id.as_str()).to_string();
                let normalized_id = normalize_effect_id(&clean_id);
                let supplements = vec![create_effect_supplement(normalized_id, None, resources)];
                let mut potion_subjects = create_item_subjects(vec!["potion".to_string()], None, None, resources);
                for subject in &mut potion_subjects {
                    subject.supplements = supplements.clone();
                }
                subjects.extend(potion_subjects);
            }
        }
    }
    
    // carried blocks for enderman
    if entity_id == "enderman" {
        let block_patterns = [
            r#"carriedBlockState:\s*\{[^}]*Name:\s*["\']([^"\']+)["\']"#,
            r#"carriedBlockState:\s*["\']([^"\']+)["\']"#,
        ];
        
        for pattern in block_patterns {
            if let Some(regex) = regex::Regex::new(pattern).ok() {
                if let Some(captures) = regex.captures(nbt) {
                    if let Some(block_id) = captures.get(1) {
                        subjects.extend(create_item_subjects(vec![strip_mc_prefix(block_id.as_str()).to_string()], None, None, resources));
                        break;
                    }
                }
            }
        }
    }
    
    subjects
}

// ===== HELPER FUNCTIONS =====

fn deduplicate_subjects(subjects: Vec<Subject>) -> Vec<Subject> {
    let mut seen = HashSet::new();
    subjects.into_iter()
        .filter(|subject| {
            let subject_key = format!("{:?}", subject);
            if seen.contains(&subject_key) {
                false
            } else {
                seen.insert(subject_key);
                true
            }
        })
        .collect()
}

fn extract_common_subjects(
    requirements_map: &mut BTreeMap<String, Vec<Subject>>,
    requirement_groups: &Option<Vec<Vec<String>>>
) -> Option<Vec<Subject>> {
    if requirements_map.len() <= 1 { return None }
    if let Some(groups) = requirement_groups {
        if groups.len() == 1 { return None }
    }
    
    let criteria_with_subjects: BTreeMap<String, &Vec<Subject>> = requirements_map.iter()
        .filter(|(_, subjects)| !subjects.is_empty())
        .map(|(name, subjects)| (name.clone(), subjects))
        .collect();
    
    if criteria_with_subjects.len() < 2 { return None }
    
    let mut subject_appearances: HashMap<String, HashSet<String>> = HashMap::new();
    let all_criteria_names: HashSet<String> = criteria_with_subjects.keys().cloned().collect();
    
    // track which criteria each subject appears in
    for (criteria_name, subjects) in &criteria_with_subjects {
        for subject in subjects.iter() {
            let subject_hash = format!("{:?}", subject);
            subject_appearances.entry(subject_hash)
                .or_insert_with(HashSet::new)
                .insert(criteria_name.clone());
        }
    }
    
    // find subjects that appear in all criteria
    let common_subject_hashes: Vec<String> = subject_appearances.iter()
        .filter(|(_, appearing_criteria)| **appearing_criteria == all_criteria_names)
        .map(|(hash, _)| hash.clone())
        .collect();
    
    if common_subject_hashes.is_empty() { return None }
    
    let mut common_subjects = Vec::new();
    let common_hashes_set: HashSet<String> = common_subject_hashes.into_iter().collect();
    
    // collect actual common subjects from first criteria
    if let Some((_, first_subjects)) = criteria_with_subjects.iter().next() {
        for subject in first_subjects.iter() {
            let subject_hash = format!("{:?}", subject);
            if common_hashes_set.contains(&subject_hash) {
                common_subjects.push(subject.clone());
            }
        }
    }
    
    // remove common subjects from individual criteria
    let criteria_names: Vec<String> = criteria_with_subjects.keys().cloned().collect();
    for criteria_name in criteria_names {
        if let Some(subjects) = requirements_map.get_mut(&criteria_name) {
            subjects.retain(|subject| {
                let subject_hash = format!("{:?}", subject);
                !common_hashes_set.contains(&subject_hash)
            });
        }
    }
    
    Some(common_subjects)
}

// ===== PUBLIC API =====

pub fn get_requirements(
    criteria_json: &HashMap<String, Criteria>, 
    requirement_groups: Option<Vec<Vec<String>>>,
    advancement_id: &str,
    resources: &Resources
) -> (BTreeMap<String, Vec<Subject>>, Option<Vec<Subject>>, i32, Option<Vec<Vec<String>>>) {
    let mut requirements_map = BTreeMap::new();
    
    for (key, criterion) in criteria_json {
        let default_conditions = serde_json::Value::Object(serde_json::Map::new());
        let conditions = criterion.conditions.as_ref().unwrap_or(&default_conditions);
        let subjects = extract_subjects(conditions, Some(&criterion.trigger), resources);
        let deduplicated = deduplicate_subjects(subjects);
        if !deduplicated.is_empty() {
            requirements_map.insert(strip_mc_prefix(key).to_string(), deduplicated);
        }
    }

    if criteria_json.len() > 1 && requirement_groups.is_some() && !requirement_groups.as_ref().unwrap().is_empty() {
        for (req_name, subjects) in &requirements_map {
            if subjects.is_empty() {
                println!("{}: {} NOT ADDED (added but empty)", advancement_id, req_name);
            }
        }
    }

    let requirement_count = match &requirement_groups {
        None => criteria_json.len() as i32,
        Some(groups) => groups.len() as i32,
    };

    // wtf man, why are these namespaced
    let requirement_groups = requirement_groups.map(|groups| {
        groups.into_iter()
            .map(|group| {
                group.into_iter()
                    .map(|req_name| strip_mc_prefix(&req_name).to_string())
                    .collect()
            })
            .collect()
    });
    
    let common_subjects = extract_common_subjects(&mut requirements_map, &requirement_groups);
    
    (requirements_map, common_subjects, requirement_count, requirement_groups)
}