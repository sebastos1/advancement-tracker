<script>
	import Asset from "$lib/components/Asset.svelte";
	import IconText from "$lib/components/IconText.svelte";
	import { getFrameUrl, getAdvancementTextColor } from "$lib/utils.js";

    // only specific advancement data, player specific progress
	let { advancement, progress, category, inline = false, hideTitle = false } = $props();

	const titleColor = getAdvancementTextColor(advancement.type);
	const requirementCount = advancement.requirementCount;

	const isCompleted = $derived(progress?.done ?? false);
	const frameUrl = $derived(getFrameUrl(advancement.advancementType, isCompleted));
	const progressCount = $derived(calculateGroupProgress(advancement, progress?.completedRequirements));

	const calculateGroupProgress = (advancement, completedRequirements) => {
		if (!advancement.requirementGroups?.length) {
			// no groups: all criteria
			return completedRequirements?.length ?? 0;
		}
		
		// amount of groups with 1 or more criteria done
		const completedSet = new Set(completedRequirements || []);
		return advancement.requirementGroups.filter(group => group.some(criteria => completedSet.has(criteria))).length;
	};
</script>

<div class="advancement" class:inline style:--title-color={titleColor} data-advancement-key={advancement.key}>
	{#if inline}
		<span style:color={titleColor}>
			<IconText text={advancement.displayName} >
				<Asset type={advancement.icon.type} id={advancement.icon.id} {frameUrl} />
			</IconText>
		</span>
	{:else}
		<div class="icon">
			<Asset type={advancement.icon.type} id={advancement.icon.id} {frameUrl} />
		</div>
		{#if !hideTitle}
			<div class="title">{advancement.displayName}</div>
		{/if}
	{/if}
</div>

<style>
	.advancement {
		text-align: center;
		cursor: pointer;
		position: relative;
		display: flex;
		flex-direction: column;
		width: 6em;
		min-height: 6em;
		overflow: hidden;
	}

	.advancement.inline {
		position: relative;
		display: inline-flex;
		width: auto;
		min-height: auto;
		height: auto;
		vertical-align: middle;
		align-items: center;
		text-align: left;
	}

	.icon {
		width: 4em;
		height: 4em;
		margin: 0 auto;
	}

	.title {
		flex: 1;
		min-height: 1.5em;
		font-size: 0.9em;
		display: flex;
		line-height: 1.1;
		justify-content: center;
		/* color: var(--title-color); */
		font-weight: var(--font-bold);
		word-break: break-word;
	}
</style>