use super::*;
use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};
use flate2::read::GzDecoder;
use anyhow::{Context, Result};
use std::{collections::HashMap, fs, io::Read, path::Path};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub timestamp: u64,
    pub player_id: String,
    pub advancement_id: String,
    pub criteria_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct World {
    pub name: String,
    pub id: String,
    pub version: String,

    #[serde(skip)]
    pub enabled_datapacks: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    pub uuid: String,
    pub stats: PlayerStats,
    pub name: Option<String>, // online
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct PlayerStats {
    pub stats: HashMap<String, HashMap<String, i64>>,
}

#[derive(Debug, Deserialize, Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct AdvancementProgress {
    #[serde(alias = "criteria")]
    pub completed_requirements: HashSet<String>, // completed ones
    pub done: bool,
}

fn read_json(path: &Path) -> Result<serde_json::Value> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read JSON file at {}", path.display()))?;
    serde_json::from_str(&content).with_context(|| format!("Invalid JSON in file {}", path.display()))
}

pub fn read_world(world_path: &Path) -> Result<World> {
    let level_path = world_path.join("level.dat");
    let mut file = fs::File::open(&level_path)
        .with_context(|| format!("Failed to open level.dat at {}", level_path.display()))?;

    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;

    let decompressed_data = if buffer.len() >= 2 && buffer[0] == 0x1f && buffer[1] == 0x8b {
        let mut decoder = GzDecoder::new(&buffer[..]);
        let mut decompressed = Vec::new();
        decoder.read_to_end(&mut decompressed)?;
        decompressed
    } else {
        buffer
    };

    let mut cursor = std::io::Cursor::new(decompressed_data);
    let nbt_data = crab_nbt::Nbt::read(&mut cursor)?;

    let data = nbt_data
        .root_tag
        .get_compound("Data")
        .with_context(|| "Missing Data compound")?;

    let name = data
        .get("LevelName")
        .and_then(|tag| {
            if let crab_nbt::NbtTag::String(s) = tag {
                Some(s.clone())
            } else {
                None
            }
        })
        .unwrap_or_else(|| "World".to_string());

    let seed = data
        .get_compound("WorldGenSettings")
        .and_then(|wgs| wgs.get("seed"))
        .and_then(|tag| {
            if let crab_nbt::NbtTag::Long(s) = tag {
                Some(*s)
            } else {
                None
            }
        })
        .unwrap_or(0);

    let version_compound = data
        .get_compound("Version")
        .with_context(|| "Missing Version compound")?;

    let version = version_compound
        .get("Name")
        .and_then(|tag| {
            if let crab_nbt::NbtTag::String(s) = tag {
                Some(s.clone())
            } else {
                None
            }
        })
        .unwrap_or_else(|| "Unknown".to_string());

    let version_id = version_compound
        .get("Id")
        .and_then(|tag| {
            if let crab_nbt::NbtTag::Int(id) = tag {
                Some(*id)
            } else {
                None
            }
        })
        .unwrap_or(0);

    let enabled_datapacks = data
        .get_compound("DataPacks")
        .and_then(|datapacks| datapacks.get_list("Enabled"))
        .map(|list| {
            let file_datapacks: Vec<String> = list.iter()
                .filter_map(|tag| {
                    if let crab_nbt::NbtTag::String(s) = tag {
                        // datapacks start with file
                        if s.starts_with("file/") {
                            Some(s.clone())
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                })
                .collect();

            // only use the last one of a name
            let mut seen_names = std::collections::HashMap::new();
            let mut filtered = Vec::new();
            for datapack in file_datapacks.into_iter().rev() {
                let name_for_dedup = datapack
                    .strip_prefix("file/")
                    .unwrap()
                    .strip_suffix(".zip")
                    .unwrap_or(datapack.strip_prefix("file/").unwrap());
                    
                if !seen_names.contains_key(name_for_dedup) {
                    seen_names.insert(name_for_dedup.to_string(), ());
                    let cleaned = datapack.strip_prefix("file/").unwrap().to_string();
                    filtered.push(cleaned);
                }
            }
            
            filtered.reverse();
            filtered
        })
        .unwrap_or_default();


    println!("{:?}", enabled_datapacks);

    let id = get_world_id(&name, seed, version_id);

    println!("WE SHOULD BE HERE RIGHT+");
    println!("{:?}", enabled_datapacks);

    Ok(World {
        name,
        id,
        version,
        enabled_datapacks
    })
}

pub fn get_world_id(world_name: &str, seed: i64, version_id: i32) -> String {
    let mut hasher = Sha256::new();
    hasher.update(world_name.as_bytes());
    hasher.update(&seed.to_le_bytes());
    hasher.update(&version_id.to_le_bytes());
    
    hex::encode(hasher.finalize())[..12].to_string()
}



// players

pub fn read_players(world_path: &Path) -> Result<(HashMap<String, Player>, HashMap<String, HashMap<String, AdvancementProgress>>, Vec<LogEntry>)> {
    let mut players = HashMap::new();
    let mut progress: HashMap<String, HashMap<String, AdvancementProgress>> = HashMap::new();
    let mut timeline = Vec::new();
    let advancements_dir = world_path.join("advancements");
    let stats_dir = world_path.join("stats");

    if !stats_dir.exists() {
        return Ok((players, progress, timeline));
    }

    // entries are named player uuid
    for stat_entry in fs::read_dir(&stats_dir)? {
        let stat_path = stat_entry?.path();
        if !stat_path.is_file() || stat_path.extension().map_or(true, |ext| ext != "json") {
            continue;
        }

        // filenames are the uuid
        let uuid = stat_path.file_stem().unwrap().to_str().unwrap().to_string();
        let stats = read_player_stats(&stat_path)?;

        players.insert(
            uuid.clone(),
            Player {
                uuid: uuid.clone(),
                stats,
                name: None,
            },
        );

        if advancements_dir.exists() {
            let advancements_path = advancements_dir.join(format!("{}.json", uuid));
            let (player_progress, player_timeline) = read_player_advancement_progress(&advancements_path, &uuid)?;
            timeline.extend(player_timeline);
            
            for (adv_key, prog_details) in player_progress {
                progress
                    .entry(adv_key)
                    .or_insert_with(HashMap::new)
                    .insert(uuid.clone(), prog_details);
            }
        }
    }   

    timeline.sort_by_key(|entry| entry.timestamp);
    Ok((players, progress, timeline))
}

pub fn read_player_advancement_progress(path: &Path, uuid: &str) -> Result<(HashMap<String, AdvancementProgress>, Vec<LogEntry>)> {
    let json = match read_json(path) {
        Ok(json) => json,
        Err(_) => return Ok((HashMap::new(), Vec::new())),
    };
    
    let mut progress_map = HashMap::new();
    let mut timeline = Vec::new();

    if let Some(object) = json.as_object() {
        for (key, value) in object {
            if key == "DataVersion" || key.contains("minecraft:recipes") {
                continue;
            }
            
            let criteria = value.get("criteria").unwrap().as_object().unwrap();
            let done = value.get("done").unwrap().as_bool().unwrap();
            let adv_key = strip_mc_prefix(key).to_string();
            
            // timeline
            for (criteria_id, timestamp_str) in criteria {
                if let Ok(timestamp) = parse_timestamp(timestamp_str.as_str().unwrap()) {
                    timeline.push(LogEntry {
                        timestamp,
                        player_id: uuid.to_string(),
                        advancement_id: adv_key.clone(),
                        criteria_id: Some(strip_mc_prefix(criteria_id).to_string()),
                    });
                }
            }
            
            // progress
            let progress = AdvancementProgress {
                completed_requirements: criteria.keys()
                    .map(|k| strip_mc_prefix(k).to_string())
                    .collect(),
                done,
            };
            
            progress_map.insert(adv_key, progress);
        }
    }
    
    Ok((progress_map, timeline))
}

fn parse_timestamp(timestamp_str: &str) -> Result<u64> {
    let datetime = chrono::DateTime::parse_from_str(timestamp_str, "%Y-%m-%d %H:%M:%S %z")?;
    Ok(datetime.timestamp() as u64)
}

pub fn read_player_stats(path: &Path) -> Result<PlayerStats> {
    let json = match read_json(path) {
        Ok(json) => json,
        Err(_) => return Ok(PlayerStats::default()),
    };
    let mut stats = HashMap::new();

    /*
        {
            "stats": {
                "minecraft:used": {
                    "minecraft:end_stone": 388,
            ...
    */
    if let Some(categories) = json.get("stats").and_then(|stats| stats.as_object()) {
        for (category, stats_map) in categories {
            let mut category_stats = HashMap::new();
            if let Some(stats_map) = stats_map.as_object() {
                for (stat_key, stat_value) in stats_map {
                    category_stats.insert(strip_mc_prefix(stat_key).to_string(), stat_value.as_i64().unwrap_or(0));
                }
            }
            stats.insert(strip_mc_prefix(category).to_string(), category_stats);
        }
    }
    Ok(PlayerStats { stats: stats })
}