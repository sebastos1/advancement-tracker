<script>
    import { onMount } from "svelte";
    import { page } from '$app/stores';
    import Asset from "$lib/components/Asset.svelte";
    import { clientSettings } from "$lib/clientSettings.js";
    import Advancement from "$lib/components/advancement/Advancement.svelte";
    import { progress, advancements, index, categories } from "$lib/stores.js";

    const selectedPlayerUuid = $derived($page.params.uuid || $clientSettings.selectedPlayerUuid);
    console.log("pparam", $page.params.uuid);

    let baseSpeed = 60;
    const ITEM_SIZE = 64;
    const ADV_SIZE = 96;
    const ADVANCEMENT_GAP = 180;

    let subjectCounter = 0;
    let advancementCounter = 0;

    function getSubjects(typeIndex) {
        if (!selectedPlayerUuid || !$index) return [];

        let subjects = [];
        
        if (typeIndex === 0) {
            for (const [subjectType, subjectIndex] of Object.entries($index)) {
                if (subjectType === 'item' || subjectType === 'entity') continue;
                
                for (const [subjectId, advancementRefs] of Object.entries(subjectIndex)) {
                    const hasIncomplete = advancementRefs.some(advRef => {
                        const completedReqs = $progress[advRef.key]?.[selectedPlayerUuid]?.completedRequirements || [];
                        return advRef.requirementKeys.some(reqKey => !completedReqs.includes(reqKey));
                    });
                    
                    if (hasIncomplete) {
                        subjects.push({
                            id: subjectId,
                            type: subjectType
                        });
                    }
                }
            }
        } else if (typeIndex === 1) {
            const entityIndex = $index.entity || {};
            for (const [entityId, advancementRefs] of Object.entries(entityIndex)) {
                const hasIncomplete = advancementRefs.some(advRef => {
                    const completedReqs = $progress[advRef.key]?.[selectedPlayerUuid]?.completedRequirements || [];
                    return advRef.requirementKeys.some(reqKey => !completedReqs.includes(reqKey));
                });
                
                if (hasIncomplete) {
                    subjects.push({
                        id: entityId,
                        type: "entity"
                    });
                }
            }
        } else if (typeIndex === 2) {
            const itemIndex = $index.item || {};
            for (const [itemId, advancementRefs] of Object.entries(itemIndex)) {
                const hasIncomplete = advancementRefs.some(advRef => {
                    const completedReqs = $progress[advRef.key]?.[selectedPlayerUuid]?.completedRequirements || [];
                    return advRef.requirementKeys.some(reqKey => !completedReqs.includes(reqKey));
                });
                
                if (hasIncomplete) {
                    subjects.push({
                        id: itemId,
                        type: "item"
                    });
                }
            }
        }

        return subjects;
    }

    const subjectConfigs = [
        { speed: baseSpeed + 6, gap: 80, class: 'scroll-fast' },
        { speed: baseSpeed + 4, gap: 80, class: 'scroll-medium' },
        { speed: baseSpeed + 2, gap: 80, class: 'scroll-slow' }
    ];

    let subjectStates = $state(subjectConfigs.map(() => ({
        items: [],
        sourceIndex: 0,
        lastSpawnTime: 0
    })));

    let advancementState = $state({
        items: [],
        sourceIndex: 0,
        lastSpawnTime: 0
    });

    function getAdvancements() {
        if (!selectedPlayerUuid) return [];
        
        return Object.values($advancements)
            .filter(advancement => !$progress[advancement.key]?.[selectedPlayerUuid]?.done)
            .sort((a, b) => a.displayName.localeCompare(b.displayName));
    }

    const progressCounts = $derived.by(() => {
        if (!selectedPlayerUuid) return { completed: 0, total: 0 };
        const total = Object.keys($advancements).length;
        const completed = Object.keys($advancements).filter(key => 
            $progress[key]?.[selectedPlayerUuid]?.done
        ).length;
        return { completed, total };
    });

    function cleanupOldItems() {
        const now = performance.now();
        
        for (let typeIndex = 0; typeIndex < subjectConfigs.length; typeIndex++) {
            const config = subjectConfigs[typeIndex];
            const state = subjectStates[typeIndex];
            const maxAge = (2100 / config.speed) * 1000;
            
            for (let i = state.items.length - 1; i >= 0; i--) {
                if (now - state.items[i].spawnTime > maxAge) {
                    state.items.splice(i, 1);
                }
            }
        }
        
        const maxAdvAge = (2160 / baseSpeed) * 1000;
        for (let i = advancementState.items.length - 1; i >= 0; i--) {
            if (now - advancementState.items[i].spawnTime > maxAdvAge) {
                advancementState.items.splice(i, 1);
            }
        }
    }

    function spawnSubjects() {
        const now = performance.now();
        
        for (let typeIndex = 0; typeIndex < subjectConfigs.length; typeIndex++) {
            const config = subjectConfigs[typeIndex];
            const state = subjectStates[typeIndex];
            const subjects = getSubjects(typeIndex);
            
            if (subjects.length === 0) continue;

            const spawnInterval = (config.gap / config.speed) * 1000;
            
            if (now - state.lastSpawnTime > spawnInterval) {
                const subject = subjects[state.sourceIndex % subjects.length];
                const newItem = {
                    ...subject,
                    uniqueId: subjectCounter++,
                    animationClass: config.class,
                    spawnTime: now
                };

                state.items.push(newItem);
                state.sourceIndex++;
                state.lastSpawnTime = now;
            }
        }
    }

    function spawnAdvancements() {
        const now = performance.now();
        const advancements = getAdvancements();
        if (advancements.length === 0) return;

        const spawnInterval = (ADVANCEMENT_GAP / baseSpeed) * 1000;
        
        if (now - advancementState.lastSpawnTime > spawnInterval) {
            const advancement = advancements[advancementState.sourceIndex % advancements.length];
            const newItem = {
                ...advancement,
                uniqueId: advancementCounter++,
                spawnTime: now
            };
            
            advancementState.items.push(newItem);
            advancementState.sourceIndex++;
            advancementState.lastSpawnTime = now;
        }
    }

    let intervalId;
    onMount(() => {
        intervalId = setInterval(() => {
            spawnSubjects();
            spawnAdvancements();
        }, 16);
        
        setInterval(cleanupOldItems, 1000);

        return () => {
            clearInterval(intervalId);
        };
    });
</script>

<svelte:head>
    <title>Overlay</title>
    <style>
        body {
            background: transparent !important;
        }
    </style>
</svelte:head>

<div class="overlay-container">
    <div class="title">
        {progressCounts.completed} / {progressCounts.total}<span class="hide">&nbsp;advancements complete</span>
    </div>

    <div class="rows">
        {#each subjectStates as state, typeIndex}
            {#if state.items.length > 0}
                <div class="subject-row">
                    {#each state.items as subject (subject.uniqueId)}
                        <div class="subject-item {subject.animationClass}">
                            <Asset type={subject.type} id = {subject.id} />
                        </div>
                    {/each}
                </div>
            {/if}
        {/each}

        {#if advancementState.items.length > 0}
            <div class="advancement-row">
                {#each advancementState.items as advancement (advancement.uniqueId)}
                    <div class="advancement-item scroll-advancement">
                        <Advancement advancement={advancement} 
                            progress={$progress[advancement.key]?.[selectedPlayerUuid]}
                            category={categories[advancement.category]} />
                    </div>
                {/each}
            </div>
        {/if}
    </div>
</div>

<style>
    .overlay-container {
        width: 1920px;
        height: 500px;
        overflow: hidden;
        position: relative;
        color: white;
    }

    .rows {
        padding-top: 2em;
        display: flex;
        flex-direction: column;
        gap: 0.5em;
    }

    .title {
        position: fixed;
        display: flex;
        left: 50%;
        transform: translateX(-50%);
        font-size: 1.5em;
        color: white;
        white-space: nowrap;
    }

    @media (max-width: 600px) {
        .hide {
            display: none;
        }
    }

    .subject-row {
        position: relative;
        height: 4em;
        flex-shrink: 0;
    }

    .subject-item {
        position: absolute;
        width: 4em;
        height: 4em;
    }

    .advancement-row {
        height: 96px;
    }

    .advancement-item {
        position: absolute;
        width: 96px;
        height: 96px;
        font-size: 1.5em;
    }

    @keyframes scroll {
        from { transform: translateX(-64px); }
        to { transform: translateX(2000px); }
    }

    @keyframes scroll-advancement {
        from { transform: translateX(-156px); }
        to { transform: translateX(2000px); }
    }

    .scroll-fast {
        animation: scroll 31.8s linear forwards;
    }

    .scroll-medium {
        animation: scroll 32.8s linear forwards;
    }

    .scroll-slow {
        animation: scroll 33.9s linear forwards;
    }

    .scroll-advancement {
        animation: scroll-advancement 35.9s linear forwards;
    }
</style>