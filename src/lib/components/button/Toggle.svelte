<script>
    let { checked = $bindable(false) } = $props();
</script>

<label class="toggle">
    <input type="checkbox" bind:checked />
    <span class="slider"></span>
</label>

<style>
    .toggle {
        position: relative;
        width: 44px;
        height: 24px;
        flex-shrink: 0;
    }

    .toggle input {
        opacity: 0;
        width: 0;
        height: 0;
    }

    .slider {
        position: absolute;
        top: 0;
        left: 0;
        right: 0;
        bottom: 0;
        background: var(--border);
        border-radius: 24px;
        cursor: pointer;
        transition: 0.2s;
    }

    .slider:before {
        position: absolute;
        content: "";
        height: 16px;
        width: 16px;
        left: 4px;
        bottom: 4px;
        background: var(--text);
        border-radius: 50%;
        transition: 0.2s;
    }

    input:checked + .slider {
        background: var(--accent);
    }

    input:checked + .slider:before {
        transform: translateX(20px);
    }
</style>