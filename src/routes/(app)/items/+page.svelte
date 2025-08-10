<script>
	import Asset from "$lib/components/Asset.svelte";
	import { clientSettings } from "$lib/clientSettings.js";
	import { progress, advancements, index, categories } from "$lib/stores.js";
	import Advancement from "$lib/components/advancement/Advancement.svelte";

	const { data } = $props();
	const selectedPlayerUuid = $derived($clientSettings.selectedPlayerUuid);
	const hideCompleted = $derived($clientSettings.hideCompleted);

	const itemsWithAdvancements = $derived.by(() => {
		if (!$index.item || !$advancements) return [];
		
		const itemList = [];
		
		for (const [itemId, advancementRefs] of Object.entries($index.item)) {
			const relatedAdvancements = [];
			
			for (const advRef of advancementRefs) {
				const advancement = $advancements[advRef.key];
				if (!advancement) continue;
				
				const playerProgress = $progress[advRef.key]?.[selectedPlayerUuid];
				const completedRequirements = playerProgress?.completedRequirements || [];
				const isAdvancementDone = playerProgress?.done || false;
				
				// check if any of this item's requirements are incomplete
				const hasIncompleteRequirements = advRef.requirementKeys.some(req => !completedRequirements.includes(req));
				
				// skip if hiding completed and advancement is done or has no incomplete requirements
				if (hideCompleted && (isAdvancementDone || !hasIncompleteRequirements)) continue;
				
				relatedAdvancements.push({
					advancement,
					key: advRef.key
				});
			}
			
			if (relatedAdvancements.length > 0) {
				relatedAdvancements.sort((a, b) => a.advancement.displayName.localeCompare(b.advancement.displayName));
				
				itemList.push({
					id: itemId,
					name: itemId.replace(/_/g, ' '),
					advancements: relatedAdvancements,
					key: `${itemId}-${hideCompleted}`
				});
			}
		}
		
		return itemList.sort((a, b) => a.name.localeCompare(b.name));
	});
</script>

<main class="container">
	<div class="items-container">
		{#each itemsWithAdvancements as item (item.key)}
			<div class="item-card">
				<div class="item-header">
					<Asset type="item" id={item.id} />
					<h3 class="item-name">{item.name}</h3>
				</div>
				
				<div class="advancements-list">
					{#each item.advancements as advData (advData.key)}
						{@const category = $categories[advData.advancement.category]}
						<span class="advancement-item">
							<Advancement 
								advancement={advData.advancement} 
								progress={$progress[advData.advancement.key]?.[selectedPlayerUuid]}
								{category}
								inline={true}
							/>
						</span>
					{/each}
				</div>
			</div>
		{/each}
	</div>

	{#if itemsWithAdvancements.length === 0}
		<div class="empty-state">
			<p>No items with advancement requirements found.</p>
		</div>
	{/if}
</main>

<style>
	.container {
		padding: 2rem;
		width: 100%;
	}

	.items-container {
		columns: 3;
		column-gap: 2rem;
		column-fill: balance;
	}

	@media (min-width: 1400px) {
		.items-container {
			columns: 4;
		}
	}

	@media (max-width: 1024px) {
		.items-container {
			columns: 2;
		}
	}

	@media (max-width: 640px) {
		.items-container {
			columns: 1;
		}
	}

	.item-card {
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--ui-border-radius);
		padding: 1rem;
		margin-bottom: 1.5rem;
		break-inside: avoid;
		width: 100%;
		box-sizing: border-box;
	}

	.item-header {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		margin-bottom: 1rem;
		padding-bottom: 0.75rem;
		border-bottom: 1px solid var(--border);
	}

	.item-header :global(.asset) {
		width: 32px;
		height: 32px;
		flex-shrink: 0;
	}

	.item-name {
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