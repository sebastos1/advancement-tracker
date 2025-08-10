<script>
    import { page } from "$app/stores";
    import { onMount, tick } from "svelte";
    import { LogicalSize } from '@tauri-apps/api/window';
    import { clientSettings } from "$lib/clientSettings";
    import { progress, advancements } from "$lib/stores.js";
    import { getCurrentWindow } from '@tauri-apps/api/window';
    import TopBarSimple from "$lib/components/shell/TopBarSimple.svelte";
    import RequirementList from "$lib/components/requirement/RequirementList.svelte";

    const advancementId = $derived($page.params.slug);
    const advancement = $derived($advancements[advancementId]);

    const selectedPlayerUuid = $derived($clientSettings.selectedPlayerUuid);
    const advProgress = $derived($progress[advancementId] ? $progress[advancementId][selectedPlayerUuid] : null);

    const requirements = $derived(advancement?.requirements || {});
    const requirementGroups = $derived(advancement?.requirementGroups || []);

    const isCompleted = $derived(advProgress?.done === true);
    const hasRequirements = $derived(Object.keys(requirements).length > 0 || requirementGroups.length > 0);

    const iconPath = $derived(`/${advancement?.icon.type}/${advancement?.icon.id}.png`);

    let resizeObserver;
    let lastSize = { width: 0, height: 0 };
    let hasSetIcon = false;
    let currentWindow;

    const performResize = async () => {
        if (!currentWindow) return;
        
        await new Promise(resolve => setTimeout(resolve, 16));
        
        const content = document.querySelector('.content');
        if (!content || content.offsetWidth === 0) return;

        const width = content.offsetWidth;
        const height = content.offsetHeight + 36;
        
        const maxHeight = screen.availHeight * 0.9;
        const finalHeight = Math.min(height, maxHeight);
        
        const widthDiff = Math.abs(lastSize.width - width);
        const heightDiff = Math.abs(lastSize.height - finalHeight);

        if (widthDiff > 2 || heightDiff > 2) {
            lastSize = { width, height: finalHeight };
            try {
                await currentWindow.setSize(new LogicalSize(width, finalHeight));
            } catch (e) {
                console.error('Resize failed:', e);
            }
        }
    };

    onMount(async () => {
        if (!window.isTauri) return;

        currentWindow = getCurrentWindow();
        
        resizeObserver = new ResizeObserver(() => {
            performResize();
        });

        const unsubscribe = advancements.subscribe(async (advs) => {
            const adv = advs[advancementId];
            if (adv && !hasSetIcon) {
                try {
                    const iconPath = `/${adv.icon.type}/${adv.icon.id}.png`;
                    const response = await fetch(iconPath);
                    const arrayBuffer = await response.arrayBuffer();
                    await currentWindow.setIcon(new Uint8Array(arrayBuffer));
                    hasSetIcon = true;
                    unsubscribe();
                } catch (e) {
                    console.error('Failed to set icon:', e);
                }
            }
        });

        await currentWindow.show();
    });

    $effect(() => {
        if (advancement && resizeObserver && currentWindow) {
            const tryResize = async () => {
                for (let i = 0; i < 10; i++) {
                    await new Promise(resolve => setTimeout(resolve, 50));
                    const content = document.querySelector('.content');
                    if (content && content.offsetWidth > 0) {
                        resizeObserver.observe(content);
                        await performResize();
                        break;
                    }
                }
            };
            tryResize();
        }
    });
</script>

<svelte:head>
    <title>{advancement?.displayName}</title>
</svelte:head>

<TopBarSimple title={advancement?.displayName} icon={iconPath} />
<main>
    <div class="content">
        {#if isCompleted}
            <div class="completed-banner">
                Completed
            </div>
        {:else if hasRequirements}
            <RequirementList {requirements} {requirementGroups} {advProgress} />
        {:else}
            <div class="description">
                {advancement?.description || "No description available."}
            </div>
        {/if}
    </div>
</main>

<style>
    main {
        position: fixed;
        top: 36px;
        left: 0;
        right: 0;
        bottom: 0;
        overflow-y: auto;
        overflow-x: hidden;
        box-sizing: border-box;
        font-size: 1.25rem;
    }

    .content {
        width: fit-content;
        min-width: min-content;
        max-width: 100vw;
        padding: 0;
        box-sizing: border-box;
    }

    .completed-banner {
        background: gold;
        color: black;
        text-align: center;
        font-weight: var(--font-bold);
        border-radius: var(--ui-border-radius);
        padding: 1rem;
        margin: 1rem;
    }

    .description {
        width: 200px;
        padding: 1rem;
        text-align: center;
        color: var(--text-muted);
    }
</style>