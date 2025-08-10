<script>
    import { formatDate } from "$lib/utils.js";
    import PlayerIcon from "$lib/components/PlayerIcon.svelte";
    import Requirement from "$lib/components/requirement/Requirement.svelte";
    import Advancement from "$lib/components/advancement/Advancement.svelte";
    import { players, timeline, progress, advancements } from "$lib/stores.js";

    let { limit = 10, advancementFilter = null, playerFilter = null, hideDate = false } = $props();

    const filteredLog = $derived.by(() => {
        let filtered = $timeline || [];
        
        if (advancementFilter) {
            filtered = filtered.filter(entry => entry.advancementId === advancementFilter);
        }
        
        if (playerFilter) {
            filtered = filtered.filter(entry => entry.playerId === playerFilter);
        }
        
        return filtered.slice(-limit).reverse();
    });
</script>

<div class="log">
    {#each filteredLog as entry (entry.timestamp + entry.playerId + entry.advancementId + (entry.criteriaId || ''))}
        <div class="log-entry">
            <div class="log-player">
                <PlayerIcon player={$players[entry.playerId]} iconOnly />
            </div>
            
            <div class="log-content">
                {#if entry.criteriaId}
                    {@const advancement = $advancements[entry.advancementId]}
                    {@const requirement = advancement.requirements?.[entry.criteriaId]}
                    got 
                    {#if requirement}
                        <span class="criteria"><Requirement {requirement} /></span>
                    {:else}
                        <span class="criteria">{entry.criteriaId}</span>
                    {/if}

                    {#if !advancementFilter}
                        {@const playerProgress = progress[entry.advancementId]?.[entry.playerId]}
                        for <Advancement {advancement} progress={playerProgress} inline />
                    {/if}
                {:else}
                    {#if !advancementFilter}
                        {@const playerProgress = $progress[entry.advancementId]?.[entry.playerId]}
                        completed <Advancement {advancement} progress={playerProgress} inline />
                    {:else}
                        completed this advancement.
                    {/if}
                {/if}
                {#if !hideDate}
                    (<time>{formatDate(entry.timestamp * 1000)}</time>)
                {/if}
            </div>
        </div>
    {/each}
</div>

<style>
    .log {
        display: flex;
        flex-direction: column;
        gap: 0.5rem;
    }
    
    .log-entry {
        display: flex;
        align-items: center;
        gap: 0.25rem;
        padding: 0.5rem;
        background: rgba(255, 255, 255, 0.05);
        border-radius: 4px;
    }

    .log-content {
        flex: 1;
        min-width: 0;
        display: flex;
        flex-wrap: wrap;
        align-items: center;
        gap: 0.25rem;
    }
    
    .log-player {
        flex-shrink: 0;
    }
    
    .criteria {
        color: #ffb74d;
    }
</style>