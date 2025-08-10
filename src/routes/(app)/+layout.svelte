<script>
    import TopBar from "$lib/components/shell/TopBar.svelte";
	import Background from "$lib/components/Background.svelte";

	let { children } = $props();
</script>

<TopBar>
    <Background />
    {@render children()}
</TopBar>