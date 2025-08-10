<script>
    import { invoke } from '@tauri-apps/api/core';
	import Asset from "$lib/components/Asset.svelte";
    import { clientSettings } from "$lib/clientSettings.js";
    import PlayerIcon from "$lib/components/PlayerIcon.svelte";
    import { players, selectedPlayer, progress, advancements } from "$lib/stores.js";

    let isOpen = $state(false);
    let dropdownRef = $state();

    let playerData = $state(new Map());

    async function getPlayerData(uuid) {
        if (!uuid || !window.isTauri) return { name: uuid?.split('-')[0] || 'Unknown', face_url: null };
        
        if (playerData.has(uuid)) {
            return playerData.get(uuid);
        }
        
        try {
            const data = await invoke('get_player_data', { uuid });
            playerData.set(uuid, data);
            return data;
        } catch (error) {
            console.warn('Failed to get player data:', error);
            const fallback = { name: uuid.split('-')[0], face_url: null };
            playerData.set(uuid, fallback);
            return fallback;
        }
    }

    const selectedPlayerUuid = $derived($clientSettings.selectedPlayerUuid);
    const playerList = $derived(Object.values($players));

    const displayName = $derived.by(() => {
        if ($selectedPlayer?.name) return $selectedPlayer.name;
        if (selectedPlayerUuid) return selectedPlayerUuid.split('-')[0];
        return 'No player';
    });

    function getPlayerProgress(playerUuid) {
        if (!playerUuid) return '0/0';
        const advancementList = Object.values($advancements);
        const completed = advancementList.filter(adv => $progress[adv.key]?.[playerUuid]?.done).length;
        return `${completed}/${advancementList.length}`;
    }

    function handleSelect(uuid) {
        clientSettings.setSelectedPlayer(uuid);
        isOpen = false;
    }

    function toggleDropdown() {
        isOpen = !isOpen;
    }

    function handleClickOutside(event) {
        if (dropdownRef && !dropdownRef.contains(event.target)) {
            isOpen = false;
        }
    }

    $effect(() => {
        if (isOpen) {
            document.addEventListener('click', handleClickOutside);
            return () => document.removeEventListener('click', handleClickOutside);
        }
    });
</script>

<div class="player-dropdown" bind:this={dropdownRef}>
    <button class="player-button" onclick={toggleDropdown}>
        {#await getPlayerData(selectedPlayerUuid) then data}
            <div class="face">
                {#if data.face_url}
                    <img src={data.face_url} />
                {:else}
                    <Asset type="playerFace" id={selectedPlayerUuid} />
                {/if}
            </div>
            <div class="player-details">
                <span class="player-name">{data.name}</span>
                <span class="player-progress">{getPlayerProgress(selectedPlayerUuid)}</span>
            </div>
        {/await}
        {#if playerList.length > 1}
            <svg class="dropdown-arrow" class:rotated={isOpen} xmlns="http://www.w3.org/2000/svg" width="24" height="24" fill="none" viewBox="0 0 24 24">
                <path stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="m19 9-7 7-7-7"/>
            </svg>
        {/if}
    </button>

    {#if isOpen && playerList.length > 0}
        <div class="dropdown-menu">
            {#each playerList as player (player.uuid)}
                <button 
                    class="player-button dropdown-option" 
                    class:selected={player.uuid === selectedPlayerUuid}
                    onclick={() => handleSelect(player.uuid)}
                >
                    {#await getPlayerData(player.uuid) then data}
                        <div class="face">
                            {#if data.face_url}
                                <img src={data.face_url} />
                            {:else}
                                <Asset type="playerFace" id={player.uuid} />
                            {/if}
                        </div>
                        <div class="player-details">
                            <span class="player-name">{data.name}</span>
                            <span class="player-progress">{getPlayerProgress(player.uuid)}</span>
                        </div>
                    {/await}
                </button>
            {/each}
        </div>
    {/if}
</div>

<style>
    .player-dropdown {
        position: relative;
    }

    .player-button {
        width: 100%;
        display: flex;
        align-items: center;
        gap: 0.5rem;
        padding: 0.25rem 0.75rem;
        background: var(--surface2);
        border: none;
        border-radius: var(--ui-border-radius);
        cursor: pointer;
        transition: all 0.1s ease;
        text-align: left;
    }

    .player-button:hover:not(:disabled) {
        background: var(--hover);
    }

    .player-button:disabled {
        cursor: default;
    }

    .face {
		flex-shrink: 0;
	}
    
    .face img {
        width: 2rem;
		height: 2rem;
    }

    .player-details {
        display: flex;
        flex-direction: column;
        flex: 1;
        min-width: 0;
        line-height: 1.2;
        padding: 0.25rem 0;
    }

    .player-name {
        font-weight: var(--font-bold);
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
        color: var(--text);
    }

    .player-progress {
        font-size: 0.75rem;
    }

    .dropdown-arrow {
        width: 1.25rem;
        height: 1.25rem;
        flex-shrink: 0;
        transition: transform 0.2s ease;
        color: var(--text-muted);
    }

    .dropdown-arrow.rotated {
        transform: rotate(180deg);
    }

    .dropdown-menu {
        position: absolute;
        top: 100%;
        left: 0;
        right: 0;
        margin-top: 0.25rem;
        background: var(--surface2);
        border-radius: var(--ui-border-radius);
        z-index: 50;
        padding: 0.5rem;
        display: flex;
        flex-direction: column;
        gap: 0.25rem;
    }

    .dropdown-option.selected {
        background: var(--accent);
    }
</style>