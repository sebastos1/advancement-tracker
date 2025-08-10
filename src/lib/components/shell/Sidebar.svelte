<script>
    let { children } = $props();
</script>

<div class="sidebar">
    {@render children()}
</div>

<style>
    .sidebar {
        width: 250px;
        border-left: 1px solid var(--border);
        background: var(--surface);
        overflow-y: auto;
        padding: 1rem;
        flex-shrink: 0;
        scrollbar-gutter: stable;
    }
</style>