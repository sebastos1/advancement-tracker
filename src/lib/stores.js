import { invoke } from '@tauri-apps/api/core';
import { writable, derived } from "svelte/store";
import { clientSettings } from "./clientSettings.js";
import { saveMany } from './utils.js';

export const advancements = writable({});
export const index = writable({});
export const categories = writable({});
export const world = writable({});
export const players = writable({}); // advancement progress data
export const progress = writable({});
export const timeline = writable({});

export const selectedPlayer = derived([players, clientSettings],
    ([$players, $clientSettings]) => {
        if ($clientSettings.selectedPlayerUuid && $players[$clientSettings.selectedPlayerUuid]) {
            return $players[$clientSettings.selectedPlayerUuid];
        }
        
        // or just first player
        const playerList = Object.values($players);
        if (playerList.length > 0) {
            return playerList[0];
        }
        
        return null;
    }
);

export async function getData() {
    let advancementData;
    let worldData;
    let versions;

    const cachedVersions = JSON.parse(localStorage.getItem('data_versions') || '{}');
    if (window?.isTauri) {
        [advancementData, worldData, versions] = await invoke('get_data', {
            advHash: cachedVersions.advancement,
            worldHash: cachedVersions.world
        });

    // browser
    } else {
        const CACHE_DURATION = 60 * 1000;
        const now = Date.now();
        
        const lastAdvUpdate = parseInt(cachedVersions.advancement || '0');
        const lastWorldUpdate = parseInt(cachedVersions.world || '0');
        const advancementFresh = (now - lastAdvUpdate) < CACHE_DURATION;
        const worldFresh = (now - lastWorldUpdate) < CACHE_DURATION;
        
        if (!advancementFresh || !worldFresh) {
            const [advRes, worldRes] = await Promise.all([
                fetch('/api/advancements'),
                fetch('/api/world')
            ]);

            advancementData = advRes.ok ? await advRes.json() : null;
            worldData = worldRes.ok ? await worldRes.json() : null;
            
            versions = {
                advancement: now.toString(),
                world: now.toString()
            };
        }
    }

    if (advancementData) {
        advancements.set(advancementData.advancements);
        categories.set(advancementData.categories);
        index.set(advancementData.index);
    }
    
    if (worldData) {
        world.set(worldData.world);
        progress.set(worldData.progress);
        players.set(worldData.players);
        timeline.set(worldData.timeline);
    }
    
    if (advancementData || worldData) {
        await saveMany({
            ...(advancementData && {
                advancements: advancementData.advancements,
                categories: advancementData.categories,
                index: advancementData.index
            }),
            ...(worldData && {
                world: worldData.world,
                progress: worldData.progress,
                players: worldData.players,
                timeline: worldData.timeline
            })
        });
    }
    
    if (versions) {
        localStorage.setItem('data_versions', JSON.stringify(versions));
    }
}