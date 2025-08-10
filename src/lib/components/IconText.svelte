<script>
	let { children, text = "", htmltext = "", flipped = false } = $props();
</script>

<div class="icon-text" class:flipped>
	<div class="icon">
		{@render children()}
	</div>

	<span>
		{#if htmltext}
			{@html htmltext}
		{:else if text}
			{text}
		{/if}
	</span>
</div>

<style>
	.icon-text {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		vertical-align: middle;
	}

	.icon-text.flipped {
		flex-direction: row-reverse;
	}

	.icon {
		width: 1.5em;
		height: 1.5em;
	}
</style>