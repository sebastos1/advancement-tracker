<script>
    import { page } from "$app/stores";
    import Background from "$lib/components/Background.svelte";
	import { players, selectedPlayer, progress, advancements, categories } from "$lib/stores.js";
    import RequirementList from "$lib/components/requirement/RequirementList.svelte";
    import Advancement from "$lib/components/advancement/Advancement.svelte";

	const advancementId = $derived($page.params.slug);
	const advancement = $derived($advancements[advancementId]);
    const category = $derived($categories[advancement?.category]);
    const selectedPlayerUuid = $derived($selectedPlayer?.uuid);
    const advProgress = $derived($progress[advancementId] ? $progress[advancementId][selectedPlayerUuid] : null);
    const requirements = $derived(advancement.requirements);
    const requirementGroups = $derived(advancement.requirementGroups);
</script>

<svelte:head>
	<title>{advancement.displayName}</title>
</svelte:head>

<Advancement {advancement} {selectedPlayerUuid} inline />

<main>
    <!-- list of common tags goes here -->
    
    <div class="field">
        {advancement.description}
    </div>

    <RequirementList {requirements} {requirementGroups} {advProgress} />

    <!-- <div class="field">
        <strong>Requirement Count:</strong> <code>{advancement.requirementCount}</code>
    </div> -->

    <!-- {#if advancement.commonSubjects && advancement.commonSubjects.length > 0}
        <div class="field">
            <strong>Common Subjects:</strong>
            <ul>
                {#each advancement.commonSubjects as subject}
                    <li><code>{JSON.stringify(subject, null, 2)}</code></li>
                {/each}
            </ul>
        </div>
    {/if} -->
	
    <!-- <div class="debug-section">
        <div class="field">
            <strong>Source:</strong> <code>{advancement.source}</code>
        </div>
        <div class="field">
            <strong>Parent:</strong> 
            {#if advancement.parent}
                <a href="/adv/{advancement.parent}"><code>{advancement.parent}</code></a>
            {:else}
                <em>None (Root)</em>
            {/if}
        </div>
    </div>

    <div class="debug-section">
        <h2>Spreadsheet Info</h2>
        <div class="field">
            <strong>Class:</strong> <code>{advancement.spreadsheetInfo?.class || "None"}</code>
        </div>
        <div class="field">
            <strong>Requirement Details:</strong> 
            {#if advancement.spreadsheetInfo?.requirementDetails}
                <code>{advancement.spreadsheetInfo.requirementDetails}</code>
            {:else}
                <em>None</em>
            {/if}
        </div>
    </div> -->
</main>

<!-- <style>
	.debug-section {
		margin-bottom: 2rem;
		padding: 1rem;
		background: #2a2a2a;
		border-radius: 4px;
	}

	.debug-section h2 {
		margin: 0 0 1rem 0;
		color: #4a9eff;
		font-size: 1.2rem;
	}

	code {
		background: #333;
		padding: 0.2rem 0.4rem;
		border-radius: 2px;
		font-family: "Courier New", monospace;
		color: #ff6b6b;
	}
</style> -->