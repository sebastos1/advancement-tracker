<!-- unused  -->
<script>
    import Subject from "$lib/components/requirement/Subject.svelte";

    let { requirement } = $props();
</script>

<div class="requirement">
    {#each requirement as subject}
        <Subject subjects={subject} />
    {/each}
</div>

<style>
    .requirement {
        display: inline-flex;
        gap: 0.5rem;
        flex-wrap: wrap;
        align-items: center;
        vertical-align: middle;
    }
</style>