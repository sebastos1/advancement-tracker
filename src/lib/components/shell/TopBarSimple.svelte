<script>
    import { onMount } from "svelte";
    import { clientSettings } from '$lib/clientSettings.js';
    import { getCurrentWindow } from "@tauri-apps/api/window";

    let { title = "Advancements", icon = "/icon.png" } = $props();

    let isWindowOnTop = $state(false);

    onMount(async () => {
        if (window.isTauri) {
            isWindowOnTop = $clientSettings.keepWindowsOnTop;
            const currentWindow = getCurrentWindow();
            await currentWindow.setAlwaysOnTop(isWindowOnTop);
        }
    });

    async function toggleWindowOnTop() {
        if (window.isTauri) {
            isWindowOnTop = !isWindowOnTop;
            const currentWindow = getCurrentWindow();
            await currentWindow.setAlwaysOnTop(isWindowOnTop);
        }
    }
</script>

<div class="topbar">
    <div class="topbar-left">
        <img src={icon} />
        <span class="title">{title}</span>
    </div>

    <div class="controls">
        <button class="pin-btn" class:pinned={isWindowOnTop} onclick={toggleWindowOnTop}>
            {#if isWindowOnTop}
                <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="currentColor" class="icon icon-tabler icons-tabler-filled icon-tabler-pin">
                    <path stroke="none" d="M0 0h24v24H0z" fill="none"/>
                    <path d="M15.113 3.21l.094 .083l5.5 5.5a1 1 0 0 1 -1.175 1.59l-3.172 3.171l-1.424 3.797a1 1 0 0 1 -.158 .277l-.07 .08l-1.5 1.5a1 1 0 0 1 -1.32 .082l-.095 -.083l-2.793 -2.792l-3.793 3.792a1 1 0 0 1 -1.497 -1.32l.083 -.094l3.792 -3.793l-2.792 -2.793a1 1 0 0 1 -.083 -1.32l.083 -.094l1.5 -1.5a1 1 0 0 1 .258 -.187l.098 -.042l3.796 -1.425l3.171 -3.17a1 1 0 0 1 1.497 -1.26z"/>
                </svg>
            {:else}
                <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="icon icon-tabler icons-tabler-outline icon-tabler-pin">
                    <path stroke="none" d="M0 0h24v24H0z" fill="none"/>
                    <path d="M15 4.5l-4 4l-4 1.5l-1.5 1.5l7 7l1.5 -1.5l1.5 -4l4 -4"/>
                    <path d="M9 15l-4.5 4.5"/>
                    <path d="M14.5 4l5.5 5.5"/>
                </svg>
            {/if}
        </button>

        <button class="close" onclick={() => getCurrentWindow().close()}>
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M18 6L6 18M6 6l12 12" />
            </svg>
        </button>
    </div>
</div>

<style>
    .topbar {
        --topbar-height: 2.25rem;
        position: fixed;
        top: 0;
        left: 0;
        right: 0;
        height: var(--topbar-height);
        display: flex;
        justify-content: space-between;
        align-items: center;
        padding: 0 0.5rem;
        -webkit-app-region: drag;
        background: var(--surface);
        border-bottom: 1px solid var(--border);
    }

    .topbar-left {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        pointer-events: none;
        font-weight: var(--font-bold);
        min-width: 0;
        flex: 1;
    }

    .topbar-left img {
        width: 1.5rem;
        height: 1.5rem;
        flex-shrink: 0;
    }

    .title {
        color: var(--text);
        font-size: 1rem;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
        min-width: 0;
    }

    .controls {
        display: flex;
        -webkit-app-region: no-drag;
        flex-shrink: 0;
    }

    .controls button {
        width: var(--topbar-height);
        height: var(--topbar-height);
        background: none;
        border: none;
        color: var(--text-muted);
        cursor: pointer;
        transition: all 0.1s;
        border-radius: 50%;
        display: flex;
        align-items: center;
        justify-content: center;
    }

    .pin-btn.pinned {
        color: var(--accent);
    }

    .pin-btn:hover {
        background: var(--hover);
    }

    .controls button.close:hover {
        background: #e53e3e;
        color:var(--text);
    }
</style>