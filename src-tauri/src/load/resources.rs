use anyhow::Result;
use std::collections::HashMap;
use crate::load::{archive::*, strip_mc_prefix};
use std::collections::{HashSet};
use serde::Deserialize;

#[derive(Clone, Debug, Default)]
pub struct Resources {
    pub translations: HashMap<String, LangEntry>,
    pub tags: HashMap<String, Vec<String>>,
    pub recipes: HashMap<String, String>
}

impl Resources {
    pub fn from_archive(archive: &mut Box<dyn Archive>) -> Result<Self> {
        let mut translations = HashMap::new();
        let mut tags = HashMap::new();
        let mut recipes = HashMap::new();
        
        let categories = vec![FileCategory::Language, FileCategory::Tags, FileCategory::Recipe];
        let files = archive.list_files(&categories)?;
        
        for file_path in files {
            let content = archive.read_file(&file_path)?;
            
            if FileCategory::Language.matches(&file_path) {
                load_translations(&mut translations, &content)?;
            } else if FileCategory::Tags.matches(&file_path) {
                load_tags(&mut tags, &file_path, &content)?;
            } else if FileCategory::Recipe.matches(&file_path) {
                load_recipes(&mut recipes, &file_path, &content)?;
            }
        }
        
        Ok(Resources { translations, tags, recipes })
    }

    pub fn translate(&self, key: &str) -> Option<String> {
        self.translations.get(key).map(|entry| entry.display_name.clone())
    }

    pub fn translate_entity(&self, key: &str) -> Option<String> {
        self.translations.get(&format!("entity:{}", key)).map(|entry| entry.display_name.clone())
    }

    pub fn merge(vanilla: &Resources, pack: &Resources) -> Resources {
        let mut merged = vanilla.clone();
        merged.translations.extend(pack.translations.clone());
        merged.tags.extend(pack.tags.clone());
        merged.recipes.extend(pack.recipes.clone());
        merged
    }

    pub fn lookup_tag(&self, tag_id: &str, visited: &mut HashSet<String>) -> Vec<String> {
        let mut id = tag_id;
        if tag_id.starts_with("#") {
            id = tag_id.strip_prefix("#").unwrap();
        }
        if visited.contains(id) {
            return Vec::new();
        }
        visited.insert(id.to_string());
        
        let Some(tag_data) = self.tags.get(id) else {
            visited.remove(id);
            return Vec::new();
        };
        
        let mut result = Vec::new();
        for value in tag_data {
            if value.starts_with('#') {
                result.extend(self.lookup_tag(&value, visited));
            } else {
                result.push(strip_mc_prefix(value).to_string());
            }
        }

        // big lists provide little value and a lot of chaos. probably.
        if result.len() > 100 {
            println!("ignoring '{}' with {}", id, result.len());
            return Vec::new();
        }
        
        visited.remove(id);
        result
    }
}


fn load_translations(
    translations: &mut HashMap<String, LangEntry>, 
    content: &str,
) -> Result<()> {
    let lang_data: HashMap<String, String> = serde_json::from_str(content)?;
    
    for (key, display_name) in lang_data {
        if let Some((lang_type, id)) = parse_lang_key(&key) {
            if let Some(existing) = translations.get(&id) {
                if lang_type == LangType::Block && existing.lang_type == LangType::Item {
                    continue;
                }
            }

            let final_key = if lang_type == LangType::Entity {
                format!("entity:{}", id)
            } else {
                id
            };
            
            translations.insert(final_key, LangEntry { lang_type, display_name });
        }
    }
    Ok(())
}

fn load_tags(tags: &mut HashMap<String, Vec<String>>, file_path: &str, content: &str) -> Result<()> {
    let tag_data: TagData = serde_json::from_str(content)?;
    let tag_name = extract_tag_name(file_path)?;
    tags.insert(tag_name, tag_data.values);
    Ok(())
}

fn load_recipes(
    recipe_map: &mut HashMap<String, String>,
    file_path: &str,
    content: &str
) -> Result<()> {
    if let Ok(recipe_json) = serde_json::from_str::<serde_json::Value>(content) {
        let recipe_id = extract_recipe_id(file_path);
        
        if let Some(item_id) = parse_recipe_result(&recipe_json, &recipe_id) {
            recipe_map.insert(recipe_id, item_id);
        }
    }
    Ok(())
}





#[derive(Debug, Clone, PartialEq)]
pub enum LangType {
    Advancement,
    Biome,
    Block,
    Effect,
    Enchantment,
    Entity,
    Instrument,
    Item,
    Stat,
    StatType,
    TrimPattern,
    Color,
}

#[derive(Debug, Clone)]
pub struct LangEntry {
    pub lang_type: LangType,
    pub display_name: String,
}

// lang
fn parse_lang_key(key: &str) -> Option<(LangType, String)> {
    let parts: Vec<&str> = key.split('.').collect();
    if parts.len() < 3 {
        return None;
    }
    
    let lang_type = match parts[0] {
        "advancements" => LangType::Advancement,
        "biome" => LangType::Biome,
        "block" => LangType::Block,
        "effect" => LangType::Effect,
        "enchantment" => LangType::Enchantment,
        "entity" => LangType::Entity,
        "instrument" => LangType::Instrument,
        "item" => LangType::Item,
        "stat" => LangType::Stat,
        "stat_type" => LangType::StatType,
        "trim_pattern" => LangType::TrimPattern,
        "color" => LangType::Color,
        _ => return None,
    };
    
    // For advancement keys, keep the original key format
    let id = if lang_type == LangType::Advancement {
        key.to_string()
    } else if parts.len() >= 3 {
        let mut item = parts[2..].join(".");
        if parts[1] != "minecraft" {
            item = format!("{}:{}", parts[1], item)
        }
        item
    } else {
        return None;
    };
    
    Some((lang_type, id))
}

/// get recipe id from path
fn extract_recipe_id(file_path: &str) -> String {
    // "data/minecraft/recipe/stone_sword.json" -> "minecraft:stone_sword"
    // "data/other/recipe/item.json" -> "other:item"
    
    let parts: Vec<&str> = file_path.split('/').collect();
    if parts.len() >= 4 && parts[0] == "data" && parts[2] == "recipe" {
        let namespace = parts[1];
        let recipe_name = parts[3]
            .strip_suffix(".json")
            .unwrap_or(parts[3]);
        
        format!("{}:{}", namespace, recipe_name)
    } else {
        file_path.strip_suffix(".json").unwrap_or(file_path).to_string()
    }
}

fn parse_recipe_result(recipe_json: &serde_json::Value, recipe_id: &str) -> Option<String> {
    if let Some(result) = recipe_json.get("result") {
        match result {
            serde_json::Value::String(item_id) => {
                return Some(strip_mc_prefix(item_id).to_string());
            }
            serde_json::Value::Object(result_obj) => {
                if let Some(item_id) = result_obj.get("id").and_then(|v| v.as_str()) {
                    return Some(strip_mc_prefix(item_id).to_string());
                }
            }
            _ => {}
        }
    }
    
    if recipe_json.get("type").and_then(|v| v.as_str()) == Some("minecraft:smithing_trim") {
        if let Some(template) = recipe_json.get("template").and_then(|v| v.as_str()) {
            return Some(strip_mc_prefix(template).to_string());
        }
    }
    
    let recipe_name = recipe_id.split(':').last().unwrap_or(recipe_id);
    if recipe_name == "decorated_pot" || recipe_name == "tipped_arrow" {
        return Some(recipe_name.to_string());
    }
    
    None
}

// TAGS
#[derive(Deserialize, Debug)]
pub struct TagData {
    pub values: Vec<String>,
}

fn extract_tag_name(file_path: &str) -> Result<String> {
    let parts: Vec<&str> = file_path.split('/').collect();
    if parts.len() >= 5 && parts[0] == "data" && parts[2] == "tags" {
        let namespace = parts[1];
        let tag_path = parts[4..]
            .join("/")
            .strip_suffix(".json")
            .unwrap_or("")
            .to_string();
        
        let full_tag_name = if namespace == "minecraft" {
            format!("minecraft:{}", tag_path)
        } else {
            format!("{}:{}", namespace, tag_path)
        };
        
        Ok(full_tag_name)
    } else {
        Err(anyhow::anyhow!("Invalid tag file path format: {}", file_path))
    }
}