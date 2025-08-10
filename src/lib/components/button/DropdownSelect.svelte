<script>
    import { slide } from 'svelte/transition';
    
    let { options = [], value = $bindable(""), placeholder = "Select...", label = "" } = $props();
    
    let isOpen = $state(false);
    let dropdownElement = $state();
    
    function toggle() {
        isOpen = !isOpen;
    }
    
    function selectOption(option) {
        value = option.value || option;
        isOpen = false;
    }
    
    function handleClickOutside(event) {
        if (dropdownElement && !dropdownElement.contains(event.target)) {
            isOpen = false;
        }
    }
    
    $effect(() => {
        if (isOpen) {
            document.addEventListener('click', handleClickOutside);
        } else {
            document.removeEventListener('click', handleClickOutside);
        }
        
        return () => {
            document.removeEventListener('click', handleClickOutside);
        };
    });
    
    const selectedLabel = $derived.by(() => {
        const selected = options.find(opt => (opt.value || opt) === value);
        return selected?.label || selected || placeholder;
    });
</script>

<div class="dropdown" bind:this={dropdownElement}>
    <button class="dropdown-button" class:open={isOpen} onclick={toggle}>
        <span>
            {#if label}
                <span class="label">{label}:</span>
            {/if}
            <span class="value">{selectedLabel}</span>
        </span>
        <svg class="chevron" class:open={isOpen} width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <path d="m6 9 6 6 6-6"/>
        </svg>
    </button>
    
    {#if isOpen}
        <div class="dropdown-options" transition:slide={{duration: 150}}>
            {#each options as option}
                <button class="option" class:selected={(option.value || option) === value} onclick={() => selectOption(option)}>
                    {option.label || option}
                </button>
            {/each}
        </div>
    {/if}
</div>

<style>
    .dropdown {
        position: relative;
        width: 100%;
    }

    .dropdown-button {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 0.4rem 0.5rem;
        border: none;
        border-radius: var(--ui-border-radius);
        background: var(--hover);
        font-weight: var(--font-bold);
        cursor: pointer;
        outline: none;
        width: 100%;
        transition: border-radius 0s 0.15s;
    }

    .dropdown-button.open {
        border-radius: var(--ui-border-radius) var(--ui-border-radius) 0 0;
        transition: border-radius 0s 0s;
    }

    .dropdown-button:hover {
        background: var(--border);
    }

    .dropdown-button span {
        display: flex;
        align-items: center;
        gap: 0.25rem;
    }

    .chevron {
        transition: transform 0.15s ease;
        color: var(--text-muted);
        flex-shrink: 0;
    }

    .chevron.open {
        transform: rotate(180deg);
    }

    .dropdown-options {
        position: absolute;
        top: 100%;
        left: 0;
        right: 0;
        background: var(--hover);
        border-radius: 0 0 var(--ui-border-radius) var(--ui-border-radius);
        z-index: 100;
        overflow: hidden;
    }

    .option {
        display: block;
        width: 100%;
        padding: 0.4rem 0.5rem;
        border: none;
        background: none;
        text-align: left;
        cursor: pointer;
    }

    .option:hover {
        background: var(--border);
    }

    .option.selected {
        background: var(--accent);
        color: var(--surface);
    }

    /* .option:last-child {
        border-radius: 0 var(--ui-border-radius);
    } */
</style>