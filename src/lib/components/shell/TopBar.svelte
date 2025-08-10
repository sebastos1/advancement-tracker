<script>
    import { onMount } from "svelte";
    import { goto } from '$app/navigation';
    import Dropdown from "../button/Dropdown.svelte";
    import { getPlayerData } from "$lib/utils.js";
	import { mode, toggleMode } from 'mode-watcher';
    import Asset from "$lib/components/Asset.svelte";
    import { clientSettings } from "$lib/clientSettings";
    import { getCurrentWindow } from "@tauri-apps/api/window";
    import SettingsModal from "$lib/components/shell/SettingsModal.svelte";
    import { players, advancements, progress, world } from "$lib/stores";

    const {
        title = "Advancements", icon = "/icon.png",
        children
    } = $props();

    let settingsModal;

    const selectedPlayerUuid = $derived($clientSettings.selectedPlayerUuid);
    
    // make maximize icon reflects the current window state
    let isMaximized = $state(false);
    onMount(async () => {
        if (window.isTauri) {
            isMaximized = await getCurrentWindow().isMaximized();
            await getCurrentWindow().onResized(async () => {
                isMaximized = await getCurrentWindow().isMaximized();
            });
        }
    });

    const playerList = $derived(Object.values($players));
    function getPlayerProgress(playerUuid) {
        if (!playerUuid) return '0/0';
        const advancementList = Object.values($advancements);
        const completed = advancementList.filter(adv => $progress[adv.key]?.[playerUuid]?.done).length;
        return `${completed}/${advancementList.length}`;
    }

    $effect(() => {
        console.log($world);
    });
</script>

<div class="layout">
    <div class="sidebar">
        <div class="sidebar-top">
            <button class="nav-btn" onclick={() => goto('/')}>
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <path d="M3 9l9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>
                </svg>
            </button>
            <button class="nav-btn" onclick={() => goto('/mobs')}>
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <path d="M8 14s1.5 2 4 2 4-2 4-2"/>
                    <circle cx="9" cy="9" r="1"/>
                    <circle cx="15" cy="9" r="1"/>
                </svg>
            </button>
            <button class="nav-btn" onclick={() => goto('/items')}>
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <circle cx="12" cy="12" r="10"/>
                    <path d="M12 8v8M8 12h8"/>
                </svg>
            </button>
        </div>
        
        <div class="sidebar-bottom">
            <button class="nav-btn" onclick={() => settingsModal.show()}>
                <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <circle cx="12" cy="12" r="3"/>
                    <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1"/>
                </svg>
            </button>
        </div>
    </div>

    <div class="topbar">
        <div class="topbar-left">
            <img src={icon} />
            <span>{title}</span>
        </div>

        <div class="topbar-right">
            {#await getPlayerData(selectedPlayerUuid) then data}
                <Dropdown>
                    {#snippet trigger()}
                        <div class="top-button">
                            <div class="top-button-icon">
                                {#if data.face_url}
                                    <img src={data.face_url} style="width:100%;height:100%" />
                                {:else}
                                    <Asset type="playerFace" id={selectedPlayerUuid} style="width:100%;height:100%" />
                                {/if}
                            </div>
                            <span>{data.name}</span>
                        </div>
                    {/snippet}

                    {#if Object.keys($players).length <= 0}
                        <div>No players yet, make some progress</div>
                    {:else}
                        {#each playerList as player (player.uuid)}
                            {#await getPlayerData(player.uuid) then data}
                                <div class="pd-button"
                                    class:selected={player.uuid === selectedPlayerUuid}
                                    onclick={() => clientSettings.setSelectedPlayer(player.uuid)}
                                >
                                    <div class="pd-face">
                                        {#if data.face_url}
                                            <img src={data.face_url} style="width:100%;height:100%" />
                                        {:else}
                                            <Asset type="playerFace" id={player.uuid} style="width:100%;height:100%" />
                                        {/if}
                                    </div>
                                    <div class="pd-text">
                                        <span class="pd-name">{data.name}</span>
                                        <span class="pd-progress">{getPlayerProgress(player.uuid)}</span>
                                    </div>
                                </div>
                            {/await}
                        {/each}
                    {/if}
                </Dropdown>
            {/await}

            {#if $world}
                <Dropdown>
                    {#snippet trigger()}
                        <div class="top-button">
                            <div class="top-button-icon">
                                <Asset type={"worldIcon"} id={$world?.id} />
                            </div>
                            <span>{$world?.name ?? "World"}</span>
                        </div>
                    {/snippet}

                    <div>
                        Version: {$world?.version}
                    </div>
                </Dropdown>
            {/if}


            {#if window.isTauri}
                <div class="controls">
                    <button onclick={() => getCurrentWindow().minimize()}>
                        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M5 12h14" />
                        </svg>
                    </button>
                    <button onclick={() => getCurrentWindow().toggleMaximize()}>
                        {#if isMaximized}
                            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor">
                                <rect x="3" y="6.3" width="14.7" height="14.7" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.6"/>
                                <polygon points="21 3 21 17.7 17.7 17.7 17.7 6.3 6.3 6.3 6.3 3 21 3" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.6"/>
                            </svg>
                        {:else}
                            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <rect width="16" height="16" x="4" y="4" rx="2" />
                            </svg>
                        {/if}
                    </button>
                    <button class="close" onclick={() => getCurrentWindow().close()}>
                        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M18 6L6 18M6 6l12 12" />
                        </svg>
                    </button>
                </div>
            {/if}
        </div>
    </div>

    <!-- actual app content -->
    <div class="content">
        <div class="viewport">
            {@render children?.()}
        </div>
    </div>
</div>

<SettingsModal bind:this={settingsModal} />

<style>
    .layout {
        --topbar-height: 3rem;
        --sidebar-width: 4rem;
		--corner-radius: 1.5rem;

		display: grid;
        grid-template: 'topbar topbar' 'sidebar content';
        grid-template-columns: var(--sidebar-width) 1fr;
        grid-template-rows: var(--topbar-height) 1fr;
        height: 100vh;
        background: var(--surface);
    }

    .sidebar {
        grid-area: sidebar;
        display: flex;
        flex-direction: column;
        justify-content: space-between;
        align-items: center;
		padding: 0.75rem 0;
    }

	.sidebar-top, .sidebar-bottom {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}
	
    .topbar {
        grid-area: topbar;
        display: flex;
        justify-content: space-between;
        align-items: center;
        padding: 0 1rem;
        -webkit-app-region: drag;
    }

    .content {
        position: absolute;
        z-index: 0;
        left: var(--sidebar-width);
        top: var(--topbar-height);
        right: 0;
        bottom: 0;
        border-top-left-radius: var(--corner-radius);
        overflow: hidden;
        display: flex;
        flex-direction: column;
    }

	/* magic border */
    .content::before {
        content: "";
        position: fixed;
        left: var(--sidebar-width);
        top: var(--topbar-height);
        right: calc(-1 * var(--sidebar-width));
        bottom: calc(-1 * var(--sidebar-width));
        border-radius: var(--corner-radius);
		box-shadow: inset 0px 0px 0px 1px var(--border);
        z-index: 0;
    }

    .viewport {
        height: 100%;
        overflow: auto;
        position: relative;
    }

    .nav-btn {
        width: 3rem;
        height: 3rem;
        background: none;
        border: none;
        border-radius: 50%;
        color: var(--text-muted);
        cursor: pointer;
        display: flex;
        align-items: center;
        justify-content: center;
        transition: all 0.1s;
    }

    .nav-btn:hover {
        background: var(--hover);
		color: var(--text);
    }

    .topbar-left {
        display: flex;
        align-items: center;
        gap: 0.75rem;
        pointer-events: none;
        font-weight: var(--font-bold);
        min-width: 0;
        overflow: hidden;
    }

    .topbar-left img {
        width: 2rem;
        height: 2rem;
    }

    .topbar-left span {
        color: var(--text);
        font-size: 1.5rem;
    }

    .topbar-right {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        flex-shrink: 0;
    }

    .top-button {
        display: flex;
        gap: 0.5rem;
        padding: 0.25rem 0.5rem;
        background: var(--surface2);
        border-radius: var(--ui-border-radius);
        white-space: nowrap;
        /* border: 1px solid var(--surface2); */
        font-weight: var(--font-bold);
        -webkit-app-region: no-drag;
    }

    .top-button:hover {
        background: var(--hover);
    }

    .top-button-icon {
        width: 1.5rem;
        height: 1.5rem;
        border-radius: var(--ui-border-radius);
    }

    .controls {
        display: flex;
        -webkit-app-region: no-drag;
        z-index: 10001;
        flex-shrink: 0;
    }

    .controls button {
        width: 3rem;
        height: 3rem;
        background: none;
        border: none;
        color: var(--text-muted);
        cursor: pointer;
        transition: all 0.1s;
        border-radius: 50%;
        display: flex;
        align-items: center;
        justify-content: center;
    }

    .controls button:hover {
        background: var(--hover);
        color: var(--text);
    }

    .controls button.close:hover {
        background: #e53e3e;
        color: var(--text);
    }


    
    .pd-button {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        padding: 0.2rem 0.5rem;
        background: var(--surface2);
        border-radius: var(--ui-border-radius);
        font-weight: var(--font-bold);
        margin: 0.25rem;
    }

    .pd-button:hover {
        background: var(--hover);
    }

    .pd-button.selected {
        background: var(--accent);
    }

    .pd-face {
        width: 2rem;
        height: 2rem;
        border-radius: var(--ui-border-radius);
    }

    .pd-text {
        display: flex;
        flex-direction: column;
        flex: 1;
        min-width: 0;
        line-height: 1.1;
        padding: 0.25rem 0;
    }

    .pd-name {
        font-weight: var(--font-bold);
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }

    .pd-progress {
        font-size: 0.75rem;
        font-weight: var(--font-regular)
    }
</style>