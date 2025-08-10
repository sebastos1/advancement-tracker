<script>
    let { value = $bindable(""), placeholder = "Search..." } = $props();
</script>

<div class="search-bar">
    <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <circle cx="11" cy="11" r="8"/>
        <path d="m21 21-4.35-4.35"/>
    </svg>
    <input 
        type="text" 
        {placeholder}
        bind:value
    />
</div>

<style>
    .search-bar {
        position: relative;
    }

    .search-bar svg {
        position: absolute;
        left: 1rem;
        top: 50%;
        transform: translateY(-50%);
        color: var(--text-muted);
        pointer-events: none;
    }

    .search-bar input {
        width: 100%;
        padding: 0.75rem 0.75rem 0.75rem 3rem;
        border: 3px solid var(--surface-focus);
        border-radius: var(--ui-border-radius);
        background: var(--surface-focus);
        outline: none;
        font-weight: var(--font-bold);
    }

    .search-bar input:focus {
        border-color: var(--accent);
    }

    .search-bar input::placeholder {
        color: var(--text-muted);
        font-weight: var(--font-regular);
    }
</style>