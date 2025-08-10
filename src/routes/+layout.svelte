<script>
	import "../app.css";
	import { onMount } from "svelte";
    import { ModeWatcher } from "mode-watcher";
    import { invoke } from '@tauri-apps/api/core';
    import { listen } from '@tauri-apps/api/event';
	import { clientSettings } from '$lib/clientSettings.js';
    import { save, saveMany, loadMany } from "$lib/utils.js";
    import { getCurrentWindow, getAllWindows } from '@tauri-apps/api/window';
	import AdvancementHover from "$lib/components/advancement/AdvancementHover.svelte";
	import { getData, players, world, progress, timeline, advancements, categories, index } from "$lib/stores.js";

	let { children } = $props();

    let loading = $state({ stage: "Waiting for instance", progress: 0 });
    let showLoading = $state(false);

    $effect(() => {
        if ($players && !$clientSettings.selectedPlayerUuid) {
            const playerList = Object.values($players);
            if (playerList.length > 0) {
                clientSettings.setSelectedPlayer(playerList[0].uuid);
            }
        }
    });

    onMount(async () => {
        // check local
        const cached = await loadMany(['advancements', 'categories', 'index', 'world', 'progress', 'players', 'timeline']);
        if (cached.advancements) $advancements = cached.advancements;
        if (cached.categories) $categories = cached.categories;
        if (cached.index) $index = cached.index;
        if (cached.world) $world = cached.world;
        if (cached.progress) $progress = cached.progress;
        if (cached.players) $players = cached.players;
        if (cached.timeline) $timeline = cached.timeline;

        await getData();

        if (window.isTauri) {
            listen("loading", (event) => {
                if (event.payload.progress === 0) {
                    showLoading = true;
                }
                loading.stage = event.payload.stage;
                loading.progress = event.payload.progress;
                if (event.payload.progress === 100) {
                    showLoading = false;
                    getData();
                }
            });

            const currentWindow = getCurrentWindow();
            await currentWindow.setDecorations(false);

            listen("progress_update", (event) => {
                console.log(event.payload);
                const { uuid, new_timeline, changed_progress } = event.payload;

                // add player if we dont got em
                if (!$players[uuid]) {
                    $players = {
                        ...$players,
                        [uuid]: {
                            uuid: uuid,
                        }
                    }
                }

                $timeline = [...$timeline, ...new_timeline].sort((a, b) => a.timestamp - b.timestamp);
                for (const [advancement_id, progress_data] of Object.entries(changed_progress)) {
                    if (!$progress[advancement_id]) {
                        $progress[advancement_id] = {};
                    }
                    $progress[advancement_id][uuid] = progress_data;
                }
                console.log(`Updated ${Object.keys(changed_progress).length} advancements for player ${uuid}`);
            });
        } else {
            setInterval(async () => {
                await getData();
            }, 5000);
        }
    });

    $effect(() => {
        console.log($timeline);
    })
</script>

<ModeWatcher defaultMode="dark" />

{#if showLoading}
    <div class="loading-screen">
        <p>{loading.stage}</p>
        <div class="progress-bar">
            <div class="progress-fill" style="width: {loading.progress}%"></div>
        </div>
    </div>
{:else}
    <AdvancementHover progress={$progress}>
        {@render children()}
    </AdvancementHover>
{/if}

<style>
    .loading-screen {
        width: 100vw;
        height: 100vh;
        display: flex;
        align-items: center;
        justify-content: flex-end;
        flex-direction: column;
    }

    .progress-bar {
        width: 100%;
        height: 20px;
        background: rgba(255, 255, 255, 0.08);
        overflow: hidden;
    }

    .progress-fill {
        height: 100%;
        background: linear-gradient(90deg, #3b82f6, #06b6d4);
        transition: width 0.3s ease;
    }
</style>