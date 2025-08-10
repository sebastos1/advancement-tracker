<script>
    let { title, children } = $props();
    let isCollapsed = $state(false);
    
    function toggle() {
        isCollapsed = !isCollapsed;
    }
</script>

<div class="sidebar-section">
    {#if title}
        <button class="section-title" onclick={toggle}>
            <span>{title}</span>
            <svg class="chevron" class:collapsed={isCollapsed} width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <path d="m6 9 6 6 6-6"/>
            </svg>
        </button>
    {/if}
    {#if !isCollapsed}
        <div class="section-content">
            {@render children()}
        </div>
    {/if}
</div>

<style>
    .sidebar-section {
        margin-bottom: 1rem;
        padding-bottom: 1rem;
        border-bottom: 1px solid var(--border);
    }

    .sidebar-section:last-child {
        border-bottom: none;
        margin-bottom: 0;
        padding-bottom: 0;
    }

    .section-title {
        display: flex;
        align-items: center;
        justify-content: space-between;
        width: 100%;
        margin-bottom: 0.5rem;
        font-size: 1.2rem;
        font-weight: var(--font-bold);
        background: none;
        border: none;
        cursor: pointer;
        color: var(--text);
        text-align: left;
        padding: 0;
    }

    .section-title:hover {
        color: var(--accent);
    }

    .chevron {
        transition: transform 0.2s ease;
        color: var(--text-muted);
        transform: rotate(-180deg);
    }

    .chevron.collapsed {
        transform: rotate(0);
    }
</style>