<script>
    import Asset from "$lib/components/Asset.svelte";
    import { clientSettings } from "$lib/clientSettings.js";
    import { progress, advancements, index, categories } from "$lib/stores.js";
    import Advancement from "$lib/components/advancement/Advancement.svelte";

    const { data } = $props();
    const selectedPlayerUuid = $derived($clientSettings.selectedPlayerUuid);
    const hideCompleted = $derived($clientSettings.hideCompleted);

    const mobsWithAdvancements = $derived.by(() => {
        if (!$index.entity || !$advancements) return [];
        
        const mobGroups = new Map();
        const advancementEntityCount = new Map();
        
        // combine grouping and counting in one pass
        for (const [entityId, advancementRefs] of Object.entries($index.entity)) {
            const baseEntityId = entityId.split('-')[0];
            const variant = entityId.includes('-') ? entityId.split('-').slice(1).join('-') : null;
            
            if (!mobGroups.has(baseEntityId)) {
                mobGroups.set(baseEntityId, new Map());
            }
            
            const entityGroup = mobGroups.get(baseEntityId);
            
            for (const advRef of advancementRefs) {
                const advancement = $advancements[advRef.key];
                if (!advancement) continue;
                
                // count while we're here
                advancementEntityCount.set(advRef.key, (advancementEntityCount.get(advRef.key) || 0) + 1);
                
                if (!entityGroup.has(advRef.key)) {
                    entityGroup.set(advRef.key, {
                        advancement,
                        variants: new Map()
                    });
                }
                
                const advGroup = entityGroup.get(advRef.key);
                if (!advGroup.variants.has(variant || 'base')) {
                    advGroup.variants.set(variant || 'base', advRef.requirementKeys);
                }
            }
        }
        
        const mobList = [];
        
        for (const [baseEntityId, entityGroup] of mobGroups) {
            const sharedAdvancements = [];
            const uniqueAdvancements = [];
            
            for (const [advKey, advData] of entityGroup) {
                const playerProgress = $progress[advKey]?.[selectedPlayerUuid];
                const completedRequirements = playerProgress?.completedRequirements || [];
                const isAdvancementDone = playerProgress?.done || false;
                
                let hasIncompleteVariants = false;
                let variantText = '';
                
                if (advData.variants.size > 0) {
                    const incompleteVariantNames = [];
                    
                    for (const [variantName, requirementKeys] of advData.variants) {
                        const variantCompleted = requirementKeys.every(req => completedRequirements.includes(req));
                        
                        if (!variantCompleted) {
                            hasIncompleteVariants = true;
                            if (variantName !== 'base') {
                                incompleteVariantNames.push(variantName);
                            }
                        }
                    }
                    
                    if (incompleteVariantNames.length > 0) {
                        variantText = incompleteVariantNames.join(', ');
                    }
                }
                
                // skip if hiding completed and advancement is done or has no incomplete variants
                if (hideCompleted && (isAdvancementDone || !hasIncompleteVariants)) continue;
                
                const advancementData = {
                    advancement: advData.advancement,
                    variantText,
                    key: advKey // add unique key for reactivity
                };
                
                const isUnique = advancementEntityCount.get(advKey) === 1;
                if (isUnique) {
                    uniqueAdvancements.push(advancementData);
                } else {
                    sharedAdvancements.push(advancementData);
                }
            }
            
            if (sharedAdvancements.length > 0 || uniqueAdvancements.length > 0) {
                // sort once at the end
                sharedAdvancements.sort((a, b) => a.advancement.displayName.localeCompare(b.advancement.displayName));
                uniqueAdvancements.sort((a, b) => a.advancement.displayName.localeCompare(b.advancement.displayName));
                
                mobList.push({
                    id: baseEntityId,
                    name: baseEntityId.replace(/_/g, ' '),
                    sharedAdvancements,
                    uniqueAdvancements,
                    key: `${baseEntityId}-${hideCompleted}` // unique key for reactivity
                });
            }
        }
        
        return mobList.sort((a, b) => a.name.localeCompare(b.name));
    });
</script>

<svelte:head>
    <title>Mobs - {data.world?.name ?? "World"}</title>
</svelte:head>

<main class="container">
    <div class="mobs-container">
        {#each mobsWithAdvancements as mob (mob.key)}
            <div class="mob-card">
                <div class="mob-header">
                    <Asset type="entity" id={mob.id} />
                    <h3 class="mob-name">{mob.name}</h3>
                </div>
                
                <div class="advancements-list">
                    {#each mob.sharedAdvancements as advData (advData.key)}
                        {@const category = $categories[advData.advancement.category]}
                        <span class="advancement-item">
                            <Advancement 
                                advancement={advData.advancement} 
                                progress={$progress[advData.advancement.key]?.[selectedPlayerUuid]}
                                {category}
                                inline={true}
                            />
                            {#if advData.variantText}
                                <span class="variant-text">({advData.variantText})</span>
                            {/if}
                        </span>
                    {/each}
                    
                    {#if mob.uniqueAdvancements.length > 0 && mob.sharedAdvancements.length > 0}
                        <div class="separator"></div>
                    {/if}
                    
                    {#each mob.uniqueAdvancements as advData (advData.key)}
                        {@const category = $categories[advData.advancement.category]}
                        <span class="advancement-item">
                            <Advancement 
                                advancement={advData.advancement} 
                                progress={$progress[advData.advancement.key]?.[selectedPlayerUuid]}
                                {category}
                                inline={true}
                            />
                            {#if advData.variantText}
                                <span class="variant-text">({advData.variantText})</span>
                            {/if}
                        </span>
                    {/each}
                </div>
            </div>
        {/each}
    </div>

    {#if mobsWithAdvancements.length === 0}
        <div class="empty-state">
            <p>No mobs with advancement requirements found.</p>
        </div>
    {/if}
</main>

<style>
    .container {
		content-visibility: auto;
        padding: 2rem;
        width: 100%;
    }

    .mobs-container {
        columns: 3;
        column-gap: 2rem;
        column-fill: balance;
    }

    @media (min-width: 1400px) {
        .mobs-container {
            columns: 4;
        }
    }

    @media (max-width: 1024px) {
        .mobs-container {
            columns: 2;
        }
    }

    @media (max-width: 640px) {
        .mobs-container {
            columns: 1;
        }
    }

    .mob-card {
        background: var(--surface);
        border: 1px solid var(--border);
        border-radius: var(--ui-border-radius);
        padding: 1rem;
        margin-bottom: 1.5rem;
        break-inside: avoid;
        width: 100%;
        box-sizing: border-box;
    }

    .mob-header {
        display: flex;
        align-items: center;
        gap: 0.75rem;
        margin-bottom: 1rem;
        padding-bottom: 0.75rem;
        border-bottom: 1px solid var(--border);
    }

    .mob-header :global(.asset) {
        width: 32px;
        height: 32px;
        flex-shrink: 0;
    }

    .mob-name {
        font-size: 1.1rem;
        font-weight: var(--font-bold);
        color: var(--text);
        margin: 0;
        text-transform: capitalize;
    }

    .advancements-list {
        display: flex;
        flex-direction: column;
        gap: 0.5rem;
        align-items: flex-start;
    }

    .advancement-item {
        display: inline;
    }

    .variant-text {
        font-size: 0.875rem;
        color: var(--text-muted);
        font-style: italic;
    }

    .separator {
        width: 100%;
        height: 1px;
        background: var(--border);
        margin: 0.5rem 0;
    }

    .empty-state {
        text-align: center;
        padding: 3rem;
        color: var(--text-muted);
    }

    .empty-state p {
        font-size: 1.1rem;
        margin: 0;
    }
</style>