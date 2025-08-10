<script>
	import Asset from "$lib/components/Asset.svelte";
	import IconText from "$lib/components/IconText.svelte";

	let { player, flipped = false, iconOnly = false } = $props();
	
	const uuid = $derived(player?.uuid); 
	const name = $derived(player?.name ?? uuid?.split("-")[0] ?? "no player :(");

	let showName = $state(false);
</script>

<div class="player-icon" class:icon-only={iconOnly}
     onmouseenter={() => iconOnly && (showName = true)} 
     onmouseleave={() => iconOnly && (showName = false)}>
    
    <IconText text={iconOnly ? "" : name} {flipped}>
		<Asset type={"playerFace"} id={uuid} /> 
	</IconText>
    
    {#if iconOnly && showName}
        <div class="name-tooltip">{name}</div>
    {/if}
</div>

<style>
	.player-icon {
		position: relative;
	}

	.name-tooltip {
		position: absolute;
		bottom: 120%;
		left: 50%;
		/* transform: translateX(-50%); */
		background: #1a1a1a;
		color: white;
		padding: 0.25rem 0.5rem;
		border-radius: 4px;
		font-size: 0.8rem;
		white-space: nowrap;
		z-index: 100;
		border: 1px solid #555;
	}
</style>