
use crate::load::*;
use base64::Engine;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::load::archive::*;
use anyhow::{Context, Result};
use std::collections::BTreeMap;
use crate::load::requirements::*;
use crate::load::resources::Resources;
use std::{collections::HashMap, path::Path};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Advancement {
    pub key: String,
    pub icon: Icon,
    pub advancement_type: AdvancementType,
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub parent: Option<String>,
    pub category: String,

    pub requirements: BTreeMap<String, Vec<Subject>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub common_subjects: Option<Vec<Subject>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement_groups: Option<Vec<Vec<String>>>,
    pub requirement_count: i32,
    
    pub display_name: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum Icon {
    Item { id: String },
    PlayerHead { id: String },
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum AdvancementType {
    Root,
    Task,
    Goal,
    Challenge,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancementCategory {
    pub display_name: String,
    pub icon: Icon,
}

#[derive(Debug, Default)]
pub struct AdvancementPack {
    pub advancements: HashMap<String, Advancement>,
    pub categories: HashMap<String, AdvancementCategory>,
}

#[derive(Debug, Default)]
pub struct AdvancementManager {
    vanilla_resources: Resources,
    pub vanilla: AdvancementPack,
    pub instance_datapacks: HashMap<String, AdvancementPack>,
    pub world_datapacks: HashMap<String, AdvancementPack>,
}

impl AdvancementManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_new_instance(&mut self, jar_path: &Path, instance_path: &Path) -> Result<()> {
        // base game advancements
        let mut jar = archive_from_jar(jar_path)?;
        let vanilla_resources = Resources::from_archive(&mut jar)?;
        let vanilla = load_from_jar(&mut jar, &vanilla_resources)?;

        // from instance folder/datapacks
        let instance_datapacks = load_datapacks(&instance_path.join("datapacks"), &vanilla_resources)?;

        *self = AdvancementManager {
            vanilla_resources,
            vanilla,
            instance_datapacks,
            world_datapacks: HashMap::new(),
        };

        Ok(())
    }

    // loads advancements for a world pateh into the manager
    pub fn load_new_world(&mut self, world_path: &Path) -> Result<()> {
        self.world_datapacks = load_datapacks(&world_path.join("datapacks"), &self.vanilla_resources)?;
        Ok(())
    }

    pub fn get_advancements(&self) -> (AdvancementData, String) {
        let mut advancements = HashMap::new();
        let mut categories = HashMap::new();

        // Add vanilla
        advancements.extend(self.vanilla.advancements.clone());
        categories.extend(self.vanilla.categories.clone());

        // Add instance datapacks
        for pack in self.instance_datapacks.values() {
            advancements.extend(pack.advancements.clone());
            categories.extend(pack.categories.clone());
        }

        // Add world datapacks
        for pack in self.world_datapacks.values() {
            advancements.extend(pack.advancements.clone());
            categories.extend(pack.categories.clone());
        }

        let index = build_subject_index(&advancements);
        let advancement_data = AdvancementData { advancements, categories, index };
        let hash = crate::load::hash();

        (advancement_data, hash)
    }
}

fn load_from_jar(jar_archive: &mut Box<dyn Archive>, resources: &Resources) -> Result<AdvancementPack> {
    let mut advancements = HashMap::new();
    
    let advancement_files = jar_archive.list_files(&[FileCategory::Advancement])?;
    
    for file_path in advancement_files {
        let (advancement_id, _) = kasdjfkasdflkasdjflkasdjf(&file_path);
        if let Ok(advancement) = load_advancement(jar_archive, &file_path, &advancement_id, resources) {
            advancements.insert(advancement_id, advancement);
        }
    }
    
    let categories = assign_categories(&mut advancements);
    
    Ok(AdvancementPack { advancements, categories })
}

fn load_datapacks(
    datapacks_dir: &Path,
    vanilla_resources: &Resources
    ) -> Result<HashMap<String, AdvancementPack>> {
    let mut all_packs = HashMap::new();
    
    if datapacks_dir.exists() {
        for entry in std::fs::read_dir(datapacks_dir)? {
            let entry = entry?;
            let pack_name = entry.file_name().to_string_lossy().to_string();
            
            if let Ok(pack) = load_datapack(&entry.path(), vanilla_resources) {
                all_packs.insert(pack_name, pack);
            }
        }
    }
    
    Ok(all_packs)
}

fn load_datapack(datapack_path: &Path, vanilla_resources: &Resources) -> Result<AdvancementPack> {
    let mut pack_archive = open_archive(datapack_path)?;
    let pack_resources = Resources::from_archive(&mut pack_archive)?;
    let merged_resources = Resources::merge(vanilla_resources, &pack_resources);
    
    let mut advancements = HashMap::new();
    let advancement_files = pack_archive.list_files(&[FileCategory::Advancement])?;
    
    for file_path in advancement_files {
        let (advancement_id, _) = kasdjfkasdflkasdjflkasdjf(&file_path);
        if let Ok(advancement) = load_advancement(&mut pack_archive, &file_path, &advancement_id, &merged_resources) {
            advancements.insert(advancement_id, advancement);
        }
    }
    
    let categories = assign_categories(&mut advancements);
    
    println!("Finished datapack load, vanilla_resources still valid: {:?}", !vanilla_resources.translations.is_empty());
    Ok(AdvancementPack { advancements, categories })
}

fn load_advancement(
    archive: &mut Box<dyn Archive>,
    file_path: &str,
    advancement_id: &str,
    resources: &Resources
) -> Result<Advancement> {
    let content = archive.read_file(file_path)?;
    let json: AdvancementJson = serde_json::from_str(&content)?;
    json_to_advancement(resources, &json, advancement_id)
}

fn kasdjfkasdflkasdjflkasdjf(file_path: &str) -> (String, String) {
   let parts: Vec<&str> = file_path.split('/').collect();
   
   if parts.len() >= 5 && parts[0] == "data" && parts[2] == "advancement" {
       let namespace = parts[1];
       let category = parts[3];
       let advancement_path = parts[3..]
           .join("/")
           .strip_suffix(".json")
           .unwrap_or("")
           .to_string();
       
       let id = if namespace == "minecraft" {
           advancement_path
       } else {
           format!("{}:{}", namespace, advancement_path)
       };
       
       (id, category.to_string())
   } else {
       let id = file_path.strip_suffix(".json").unwrap_or(file_path).to_string();
       (id, "unknown".to_string())
   }
}

fn assign_categories(advancements: &mut HashMap<String, Advancement>) -> HashMap<String, AdvancementCategory> {
    let mut categories = HashMap::new();
    
    for (id, advancement) in advancements.iter() {
        if advancement.advancement_type == AdvancementType::Root {
            categories.insert(
                id.clone(),
                AdvancementCategory {
                    display_name: advancement.display_name.clone(),
                    icon: advancement.icon.clone(),
                },
            );
        }
    }

    let all_ids: Vec<String> = advancements.keys().cloned().collect();
    for id in all_ids {
        let mut current_id_opt: Option<String> = Some(id.clone());
        let mut found_category_id: Option<String> = None;
        let mut visited = std::collections::HashSet::new();

        while let Some(current_id) = current_id_opt {
            if !visited.insert(current_id.clone()) {
                eprintln!("[WARN] Advancement parent cycle detected starting at '{}'. Cannot assign category.", current_id);
                found_category_id = None;
                break;
            }

            if categories.contains_key(&current_id) {
                found_category_id = Some(current_id);
                break;
            }

            current_id_opt = advancements.get(&current_id).and_then(|adv| adv.parent.clone());
        }

        if let Some(advancement_to_update) = advancements.get_mut(&id) {
            if let Some(cat_id) = found_category_id {
                advancement_to_update.category = cat_id;
            } else {
                advancement_to_update.category = categories.keys().next().unwrap_or(&"unknown".to_string()).clone();
            }
        }
    }

    categories
}

#[derive(Deserialize)]
struct AdvancementJson {
    display: Option<DisplayJson>,
    parent: Option<String>,
    criteria: HashMap<String, Criteria>,
    requirements: Option<Vec<Vec<String>>>,
}

#[derive(Deserialize)]
pub struct DisplayJson {
    pub title: Value,
    pub description: Value,
    pub icon: Value,
    pub frame: Option<String>,
}

fn json_to_advancement(resources: &Resources, json: &AdvancementJson, id: &str) -> Result<Advancement> {
    let Some(display) = json.display.as_ref() else {
        return Err(anyhow::anyhow!(""));
    };

    let (parent, advancement_type) = match &json.parent {
        Some(parent) => (
            Some(strip_mc_prefix(&parent.clone()).to_string()),
            match display.frame.as_deref() {
                Some("challenge") => AdvancementType::Challenge,
                Some("goal") => AdvancementType::Goal,
                _ => AdvancementType::Task,
            }
        ),
        None => (None, AdvancementType::Root)
    };

    let (
        requirements, 
        common_subjects, 
        requirement_count,
        requirement_groups
    ) = requirements::get_requirements(&json.criteria, json.requirements.clone(), &id, resources);

    fn translate(value: &serde_json::Value, resources: &Resources) -> String {
        match value {
            serde_json::Value::String(s) => {
                resources.translate(s).unwrap_or_else(|| s.clone())
            },
            serde_json::Value::Object(obj) => {
                if let Some(translate_key) = obj.get("translate").and_then(|v| v.as_str()) {
                    resources.translate(translate_key).unwrap_or_else(|| translate_key.to_string())
                } else if let Some(text) = obj.get("text").and_then(|v| v.as_str()) {
                    text.to_string()
                } else {
                    "UNKNOWN".to_string()
                }
            }
            _ => "UNKNOWN".to_string(),
        }
    }

    let source = if id.contains(":") {
        id.split(":").next().unwrap().to_string()
    } else {
        "minecraft".to_string()
    };

    Ok(Advancement {
        key: id.to_string(),
        display_name: translate(&display.title, &resources),
        description: translate(&display.description, &resources),
        icon: json_to_icon(&display.icon),
        source,parent, advancement_type, 
        requirements, common_subjects, requirement_count, requirement_groups,

        // later
        category: String::new(),
    })
}

fn json_to_icon(json: &serde_json::Value) -> Icon {
    if let Some(id) = json.get("id").and_then(|id| id.as_str()) {
        // get the player head skin component if its a head
        if id == "minecraft:player_head" {
            if let Ok(icon) = get_player_head(json) {
                return icon;
            }
        }
        // todo: shimmer detection
        return Icon::Item {
            id: strip_mc_prefix(id).to_string(),
        };
    }
    Icon::Item {
        id: "barrier".to_string(),
    }
}

fn get_player_head(json: &serde_json::Value) -> Result<Icon> {
    let properties = json.get("components")
        .context("Missing 'components'")?
        .get("profile")
        .context("Missing 'profile'")?
        .get("properties")
        .context("Missing 'properties'")?
        .as_array()
        .context("Properties is not an array")?;

    for property in properties {
        if property.get("name").and_then(|n| n.as_str()) == Some("textures") {
            let b64 = property.get("value").and_then(|v| v.as_str()).context("Missing texture value")?;
            let decoded = base64::prelude::BASE64_STANDARD.decode(b64)?;
            let texture_data: serde_json::Value = serde_json::from_slice(&decoded)?;

            let skin_url = texture_data.get("textures")
                .and_then(|t| t.get("SKIN"))
                .and_then(|s| s.get("url"))
                .and_then(|u| u.as_str())
                .context("Could not find SKIN url in texture data")?;
            
            let id = skin_url.split("/").last().context("Invalid skin URL format")?.to_string();
            return Ok(Icon::PlayerHead { id });
        }
    }
    Err(anyhow::anyhow!("No player head texture found in icon data"))
}