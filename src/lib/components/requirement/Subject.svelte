<script>
	import Asset from '$lib/components/Asset.svelte';
	import { advancements } from '$lib/stores.js';
	import IconText from "$lib/components/IconText.svelte";
	import { progress } from "$lib/stores.js";
	import { clientSettings } from '$lib/clientSettings';
	import Advancement from "$lib/components/advancement/Advancement.svelte";

	let { subjects } = $props();
	const subjectList = $derived(Array.isArray(subjects) ? subjects : [subjects]);
	let supplement = $state(); // for the supplements returned from Asset (weird ik) for numbering like horse and tripfish

	// cycle subjects if multiple
	let currentIndex = $state(0);
	let isHovered = $state(false);
	let cycleInterval;
	$effect(() => {
		if (subjectList.length > 1) {
			cycleInterval = setInterval(() => {
				if (!isHovered) {
					currentIndex = (currentIndex + 1) % subjectList.length;
				}
			}, 1000);
		}
		return () => clearInterval(cycleInterval);
	})
	const currentSubject = $derived(subjectList[currentIndex] || subjectList[0]);

	const getSubjectId = (subject) => {
		if (subject.variant) {
			return subject.id + "-" + subject.variant;
		}
		return subject.id;
	}

	const displayText = $derived(currentSubject.display_name || currentSubject.id);
	
	const formatLocationText = (subject) => {
		console.log(subject);
		if (subject.type !== 'location') return subject.display_name || subject.id;
		
		const constraints = [];
		const coords = [
			{ name: 'X', value: subject.x, color: '#ff6b6b' },
			{ name: 'Y', value: subject.y, color: '#4ecdc4' },
			{ name: 'Z', value: subject.z, color: '#45b7d1' }
		];
		
		for (const coord of coords) {
			if (!coord.value) continue;
			
			const coloredCoord = `<span style="color: ${coord.color};">${coord.name}</span>`;
			
			if (typeof coord.value === 'number') {
				constraints.push(`${coloredCoord}=${coord.value}`);
			} else if (typeof coord.value === 'object') {
				if (coord.value.min !== undefined && coord.value.max !== undefined) {
					constraints.push(`${coord.value.min}<${coloredCoord}<${coord.value.max}`);
				} else if (coord.value.min !== undefined) {
					constraints.push(`${coloredCoord}>${coord.value.min}`);
				} else if (coord.value.max !== undefined) {
					constraints.push(`${coloredCoord}<${coord.value.max}`);
				}
			}
		}
		
		return constraints.join(', ') || (subject.display_name || subject.id);
	};
	
	const locationText = $derived(formatLocationText(currentSubject));

	const selectedPlayerUuid = $derived($clientSettings?.selectedPlayerUuid);

	const formatStatText = (subject) => {
		if (subject.type !== 'stat') return subject.display_name || subject.id;
		return `${subject.value} ${subject.display_name || subject.target}`;
	};
</script>

<span class="subject" class:multiple={subjectList.length > 1} onmouseenter={() => isHovered = true}	onmouseleave={() => isHovered = false}>
	{#if currentSubject.type === 'advancement'}
		{@const advancement = $advancements[currentSubject.id]}
		{@const playerProgress = $progress[currentSubject.id]?.[selectedPlayerUuid]}
		<Advancement {advancement} progress={playerProgress} inline />
	{:else if currentSubject.type === 'location'}
		<IconText htmltext={formatLocationText(currentSubject)}>
			<Asset type={currentSubject.type} id={getSubjectId(currentSubject)} />
		</IconText>
	{:else if currentSubject.type === 'stat'}
		<IconText text={formatStatText(currentSubject)}>
			<Asset type={"item"} id={"writable_book"} />
		</IconText>
	{:else}
		<IconText text={displayText}>
			{#key `${currentSubject.type}-${getSubjectId(currentSubject)}`}
				<Asset 
					type={currentSubject.type}
					id={getSubjectId(currentSubject)}
					onAssetData={(data) => supplement = data?.supplement}
				/>
			{/key}
		</IconText>
	{/if}
	
	{#if supplement}
		<span>({supplement})</span>
	{:else if currentSubject.variant}
		<span>({currentSubject.variant})</span>
	{/if}

	{#each currentSubject.supplements as supplement}
		<IconText text={supplement.display_name}>
			{#key `${supplement.type}-${getSubjectId(supplement)}`}
				<Asset type={supplement.type} id={getSubjectId(supplement)} />
			{/key}
		</IconText>
		{#if supplement.variant}
			<span>({supplement.variant})</span>
		{/if}
	{/each}

	<!-- todo: maybe build aplifier here -->

	{#if isHovered && subjectList.length > 1}
		<div class="hover-tooltip">
			{#each subjectList as subject, i}
				<div>
					<IconText text={subject.display_name}>
						<Asset type={subject.type} id={getSubjectId(subject)} />
					</IconText>
				</div>
			{/each}
		</div>
	{/if}
</span>

<style>
	.subject {
		display: inline-flex;
		align-items: center;
		position: relative;
		flex-wrap: nowrap;
    	white-space: nowrap;
		gap: 0.25em;
	}

	.hover-tooltip {
		position: absolute;
		top: 100%;
		background: #1a1a1a;
		border-radius: 4px;
		padding: 0.5rem;
		z-index: 100;
		margin-top: 0.25rem;
		width: max-content;
	}
</style>