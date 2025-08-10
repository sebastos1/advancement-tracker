<!-- this bad boy handles hovering for all advancements everywhere -->
<script>
    import IconText from '../IconText.svelte';
	import Asset from "$lib/components/Asset.svelte";
    import { advancements, categories } from "$lib/stores";
    import { clientSettings } from '$lib/clientSettings.js';
    import { openNewWindow, getAdvancementTextColor } from '$lib/utils.js';
    import { computePosition, flip, shift } from '@floating-ui/dom';

    let { children, progress } = $props();

    let hoveredAdvancement = $state(null);
    let currentAdvElement = $state(null);
    let hoverBoxRef = $state(); // erm

    // cheap enough to just do this here
    const getPlayerProgress = (key) => {
        const selectedPlayerUuid = $clientSettings.selectedPlayerUuid;
        return progress[key]?.[selectedPlayerUuid];
    };

    const calculateGroupProgress = (advancement, completedRequirements) => {
        if (!advancement.requirementGroups?.length) {
            return completedRequirements?.length ?? 0;
        }
        
        const completedSet = new Set(completedRequirements || []);
        return advancement.requirementGroups.filter(group => 
            group.some(criteria => completedSet.has(criteria))
        ).length;
    };

    function handleMouseOver(e) {
        const advElement = e.target.closest('.advancement');
        if (advElement) {
            const key = advElement.dataset.advancementKey;
            hoveredAdvancement = key;
            currentAdvElement = advElement;
        } else {
            hoveredAdvancement = null;
            currentAdvElement = null;
        }
    }

    function handleClick(e) {
        const advElement = e.target.closest('.advancement');
        if (!advElement) return;
        const key = advElement.dataset.advancementKey;
        
        // let popup = true;
        // if (e.ctrlKey || e.metaKey) {
        //     e.preventDefault();
        //     popup = false;
        // }

        openNewWindow(`/checklist/${key}`, { 
            title: $advancements[key].displayName,
            // popup: popup,
            x: e.screenX,
            y: e.screenY
        });
    }

    function handleTitleClick(e, key) {
        e.stopPropagation();
        window.location.href = `/adv/${key}`;
    }

    const currentAdvancement = $derived(hoveredAdvancement ? $advancements[hoveredAdvancement] : null);
    const currentProgress = $derived(hoveredAdvancement ? getPlayerProgress(hoveredAdvancement) : null);
    const currentCategory = $derived(currentAdvancement ? $categories[currentAdvancement.category] : null);

    async function updatePosition() {
        if (!currentAdvElement || !hoverBoxRef) return;

        const { x, y } = await computePosition(currentAdvElement, hoverBoxRef, {
            placement: 'top',
            middleware: [
                flip(),
                shift({ padding: 10 })
            ]
        });

        Object.assign(hoverBoxRef.style, {
            left: `${x}px`,
            top: `${y}px`,
        });
    }

    $effect(() => {
        if (currentAdvancement && hoverBoxRef) {
            updatePosition();
        }
    });
</script>

<div onmouseover={handleMouseOver} onclick={handleClick}>
    {@render children()}
</div>

{#if currentAdvancement}
    <div bind:this={hoverBoxRef} class="hover-box" style:--title-color={getAdvancementTextColor(currentAdvancement.type)}>
        <div class="hover-title" onclick={(e) => handleTitleClick(e, hoveredAdvancement)}>
            {currentAdvancement.displayName}
        </div>
        
        <div class="hover-description">
            {currentAdvancement.description}
        </div>

        <div class="hover-meta">
            <IconText text={currentCategory.displayName}>
                <Asset type={currentCategory.icon.type} id={currentCategory.icon.id} />
            </IconText>
            {currentAdvancement.source}
        </div>
    </div>
{/if}

<style>
    .hover-box {
        position: fixed;
        width: 16rem;
        background: var(--surface);
        padding: 0.5rem;
        z-index: 1001;
        border: 1px solid;
        border-radius: var(--ui-border-radius);
        border-color: var(--title-color);
        pointer-events: none;
    }
    
    .hover-title {
        font-size: 1.2rem;
        color: var(--title-color);
        text-align: left;
        cursor: pointer;
        margin-bottom: 0.5rem;
    }
    
    .hover-description {
        line-height: 1.3;
        margin-bottom: 0.5rem;
        text-align: left;
    }
    
    .hover-meta {
        display: flex;
        justify-content: space-between;
        align-items: center;
        color: var(--text-muted);
    }
</style>