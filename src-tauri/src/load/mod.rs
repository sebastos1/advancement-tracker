pub mod world;
mod archive;
mod resources;
pub mod advancements;
pub mod requirements;
use tauri::AppHandle;
use serde_json::json;
use tauri::{Emitter, Manager};
use world::*;
use advancements::*;
pub use advancements::AdvancementManager;
use anyhow::Result;
use serde::Serialize;
use std::{collections::{HashMap, HashSet}, path::Path};
use crate::{assets::cache_world_icon, load::requirements::BaseSubject};

const STRIP_MC_PREFIX: bool = true;
pub fn strip_mc_prefix(s: &str) -> &str {
    if !STRIP_MC_PREFIX { return s }
    s.strip_prefix("minecraft:").unwrap_or(s)
}


// changes on explicit demand. This is anything from the .jar, NOTHING from saves/: World specificity is handled elsewhere
#[derive(Debug, Serialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AdvancementData {
    pub advancements: HashMap<String, Advancement>,
    pub categories: HashMap<String, AdvancementCategory>,
    pub index: SubjectIndex,
}

// changes during gameplay
#[derive(Debug, Serialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WorldData {
    pub world: World,
    pub players: HashMap<String, Player>,
    pub progress: HashMap<String, HashMap<String, AdvancementProgress>>,
    pub timeline: Vec<LogEntry>,
}

pub fn load_world_data(manager: &mut AdvancementManager, world_path: &Path) -> Result<(WorldData, String), anyhow::Error> {
    manager.load_new_world(world_path)?;

    let world = world::read_world(world_path)?;
    let (players, advancement_progress, timeline) = world::read_players(world_path)?;
    
    let world_data = WorldData {
        world,
        players,
        progress: advancement_progress,
        timeline,
    };
    
    let hash = hash();
    Ok((world_data, hash))
}


pub fn hash() -> String {
    // lol don't worry about it
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .to_string()
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct SubjectIndex {
    pub item: HashMap<String, Vec<AdvancementRef>>,
    pub entity: HashMap<String, Vec<AdvancementRef>>,
    pub effect: HashMap<String, Vec<AdvancementRef>>,
    pub biome: HashMap<String, Vec<AdvancementRef>>,
    pub structure: HashMap<String, Vec<AdvancementRef>>,
    pub dimension: HashMap<String, Vec<AdvancementRef>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancementRef {
    pub key: String,
    pub requirement_keys: Vec<String>,
}

pub fn build_subject_index(advancements: &HashMap<String, Advancement>) -> SubjectIndex {
    let mut index = SubjectIndex {
        item: HashMap::new(),
        entity: HashMap::new(),
        effect: HashMap::new(),
        biome: HashMap::new(),
        structure: HashMap::new(),
        dimension: HashMap::new(),
    };

    for (adv_key, advancement) in advancements {
        for (req_key, requirement_subjects) in &advancement.requirements {
            for subject in requirement_subjects {
                let (subject_type, subject_id, variant) = match &subject.base {
                    BaseSubject::Item(item) => ("item", &item.id, item.variant.as_ref()),
                    BaseSubject::Entity(entity) => ("entity", &entity.id, entity.variant.as_ref()),
                    BaseSubject::Effect(effect) => ("effect", &effect.id, effect.variant.as_ref()),
                    BaseSubject::Biome(biome) => ("biome", &biome.id, None),
                    BaseSubject::Structure(structure) => ("structure", &structure.id, None),
                    BaseSubject::Dimension(dimension) => ("dimension", &dimension.id, None),
                    // ignore these
                    BaseSubject::Location(_) | BaseSubject::Advancement(_) | BaseSubject::Stat(_) => continue,
                };

                let final_subject_id = if let Some(variant) = variant {
                    format!("{}-{}", subject_id, variant)
                } else {
                    subject_id.clone()
                };
                
                let type_index = match subject_type {
                    "item" => &mut index.item,
                    "entity" => &mut index.entity,
                    "effect" => &mut index.effect,
                    "biome" => &mut index.biome,
                    "structure" => &mut index.structure,
                    "dimension" => &mut index.dimension,
                    _ => continue,
                };
                
                let advancement_refs = type_index.entry(final_subject_id).or_insert(Vec::new());

                if let Some(existing_ref) = advancement_refs.iter_mut().find(|r| r.key == *adv_key) {
                    if !existing_ref.requirement_keys.contains(req_key) {
                        existing_ref.requirement_keys.push(req_key.clone());
                    }
                } else {
                    advancement_refs.push(AdvancementRef {
                        key: adv_key.clone(),
                        requirement_keys: vec![req_key.clone()],
                    });
                }
            }
        }
    }

    index
}



// loading bar
#[derive(Clone, Copy)]
enum LoadingStep {
    InstanceChanged,
    LoadingInstance,
    ProcessingAdvancements,
    LoadingWorld,
    Done,
}

fn emit_step(app: &AppHandle, step: LoadingStep) {
    let progress = ((step as u32) * 100) / (LoadingStep::Done as u32);
    let stage = match step {
        LoadingStep::InstanceChanged => "Swapped to new instance",
        LoadingStep::LoadingInstance => "Loading instance",
        LoadingStep::ProcessingAdvancements => "Processing advancements",
        LoadingStep::LoadingWorld => "Loading world",
        LoadingStep::Done => "Done",
    };
    
    println!("Emitting! {:?}", stage);
    app.emit("loading", json!({ "stage": stage, "progress": progress })).unwrap();
}

pub async fn update_instance(app: &tauri::AppHandle, jar_path: &str, instance_path: &str) {
    let state = app.state::<crate::State>();
    let mut app_state = state.write().await;

    emit_step(app, LoadingStep::InstanceChanged);

    app_state.settings.jar_path = Some(jar_path.into());
    app_state.settings.instance_path = Some(instance_path.into());
    let _ = app_state.settings.save(app);
    
    println!("Instance paths updated: jar={}, instance={}", jar_path, instance_path);
    emit_step(app, LoadingStep::LoadingInstance);
    
    if let Ok(()) = app_state.advancement_manager.load_new_instance(jar_path.as_ref(), instance_path.as_ref()) {
        emit_step(app, LoadingStep::ProcessingAdvancements);

        let (advancement_data, hash) = app_state.advancement_manager.get_advancements();
        
        app_state.advancement_data = Some(advancement_data);
        app_state.data_versions.advancement = Some(hash);
        
        // app.emit("advancement_data_ready", &advancement_data).unwrap();
        println!("✓ Loaded advancement data from detected instance");
    } else {
        println!("✗ Failed to load advancement data from detected instance");
    }
}

pub async fn update_world(app: &tauri::AppHandle, world_path: &str) {
    let state = app.state::<crate::State>();
    let mut app_state = state.write().await;
    
    emit_step(app, LoadingStep::LoadingWorld);

    app_state.settings.world_path = Some(world_path.into());
    let _ = app_state.settings.save(app);
    
    println!("World path updated: {}", world_path);
    
    if let Ok((world_data, hash)) = crate::load::load_world_data(&mut app_state.advancement_manager, world_path.as_ref()) {
        app_state.world_data = Some(world_data.clone());

        // cache the world icon so that the frontend can just grab it without fuss. icon doesn't exist when creating a new world, but like who cares
        let world_id = world_data.world.id.clone();
        let world_path_clone = world_path.to_string();
        let app_clone = app.clone();
        tokio::spawn(async move {
            cache_world_icon(&app_clone, &world_id, &world_path_clone).await;
        });

        app_state.data_versions.world = Some(hash);
        let (new_advancement_data, adv_hash) = app_state.advancement_manager.get_advancements();
        app_state.advancement_data = Some(new_advancement_data.clone());
        app_state.data_versions.advancement = Some(adv_hash);
        
        app.emit("data_ready", json!({
            "advancement_data": new_advancement_data,
            "world_data": world_data
        })).unwrap();

        // kill the old file watcher
        if let Some(handle) = &app_state.watcher {
            handle.abort();
        }

        match crate::watcher::start_file_watcher(app.clone(), world_path.into()).await {
            Ok(handle) => {
                app_state.watcher = Some(handle);
                println!("✓ Started file watcher for: {}", world_path);
            }
            Err(e) => {
                eprintln!("✗ Failed to start file watcher: {}", e);
            }
        }

        emit_step(app, LoadingStep::Done);
        println!("✓ Loaded world data from detected world");
    } else {
        println!("✗ Failed to load world data from detected world");
    }
}