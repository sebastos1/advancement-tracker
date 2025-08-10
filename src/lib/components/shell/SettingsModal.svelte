<!-- SettingsModal.svelte -->
<script>
    import { onMount } from 'svelte';
    import { mode, setMode } from 'mode-watcher';
    import { clientSettings } from "$lib/clientSettings.js";
    import Toggle from "$lib/components/button/Toggle.svelte";

    let showModal = $state(false);
    let selectedTab = $state(0);

    export function show() {
        showModal = true;
    }

    export function hide() {
        showModal = false;
    }

    function handleBackdropClick(e) {
        if (e.target === e.currentTarget) {
            hide();
        }
    }

    let copyButtonText = $state('Copy');
    async function copyUrl() {
        const urlInput = document.querySelector('.url-field input');
        await navigator.clipboard.writeText(urlInput.value);
        copyButtonText = 'Copied!';
        setTimeout(() => {
            copyButtonText = 'Copy';
        }, 1000);
    }
</script>

{#if showModal}
    <div class="modal-overlay" onclick={handleBackdropClick}>
        <div class="modal-body" onclick={(e) => e.stopPropagation()}>
            <div class="header">
                <div class="header-title">
                    <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                        <circle cx="12" cy="12" r="3"/>
                        <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1"/>
                    </svg>
                    Settings
                </div>
                <button class="close-btn" onclick={hide}>×</button>
            </div>

            <div class="content">
                <div class="sidebar">
                    <button class="tab" class:active={selectedTab === 0} onclick={() => selectedTab = 0}>
                        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <circle cx="12" cy="12" r="3"/>
                            <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1"/>
                        </svg>
                        Display
                    </button>
                    <button class="tab" class:active={selectedTab === 1} onclick={() => selectedTab = 1}>
                        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M18.37 2.63 14 7l-1.59-1.59a2 2 0 0 0-2.82 0L8 7l9 9 1.59-1.59a2 2 0 0 0 0-2.82L17 10l4.37-4.37a2.12 2.12 0 1 0-3-3"/>
                            <path d="M9 8c-2 3-4 3.5-7 4l8 10c2-1 6-5 6-7M14.5 17.5 4.5 15"/>
                        </svg>
                        Appearance
                    </button>


                    {#if window.isTauri}
                        <button class="tab" class:active={selectedTab === 2} onclick={() => selectedTab = 2}>
                            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <rect x="2" y="4" width="20" height="16" rx="2"/>
                                <path d="M10 4v4"/>
                                <path d="M2 8h20"/>
                                <path d="M6 4v4"/>
                            </svg>
                            Overlay
                        </button>
                    {/if}

                    
                    <div class="version">Version 0.0.1</div>
                </div>

                <div class="settings-entry">
                    {#if selectedTab === 0}
                        <div class="setting">
                            <div>
                                <h3>Coop mode (coming soon)</h3>
                                <p>Show progress of all players</p>
                            </div>
                            <Toggle bind:checked={$clientSettings.coopMode} />
                        </div>

                        <div class="separator"></div>

                        <div class="setting">
                            <div>
                                <h3>Hide completed criteria</h3>
                            </div>
                            <Toggle bind:checked={$clientSettings.hideCompleted} />
                        </div>

                        <div class="separator"></div>

                        <div class="setting">
                            <div>
                                <h3>Keep windows on top</h3>
                                <p>Whether new windows should be on top by default (can be toggled in the windows)</p>
                            </div>
                            <Toggle bind:checked={$clientSettings.keepWindowsOnTop} />
                        </div>

                    {:else if selectedTab === 1}
                        <h3>Theme</h3>
                        <p>Select your preferred color theme</p>
                        
                        <div class="themes">
                            <button class="theme" class:selected={mode.current === 'dark'} onclick={() => setMode('dark')}>
                                <div class="preview dark-preview">
                                    <div class="bar"></div>
                                    <div class="bar short"></div>
                                </div>
                                Void
                            </button>
                            
                            <button class="theme" class:selected={mode.current === 'light'} onclick={() => setMode('light')}>
                                <div class="preview light-preview">
                                    <div class="bar"></div>
                                    <div class="bar short"></div>
                                </div>
                                Flashbang
                            </button>
                        </div>

                        <div class="separator"></div>

                        <div class="setting">
                            <div>
                                <h3>Pixelated font</h3>
                                <p>Use the pixelated font</p>
                            </div>
                            <Toggle bind:checked={$clientSettings.usePixelatedFont} />
                        </div>


                    {:else if selectedTab === 2 && window.isTauri}
                        <div class="setting">
                            <div>
                                <h3>Overlay</h3>
                                <p>Overlay for video/streaming.</p>
                            </div>
                            <!-- <label class="toggle">
                                <input type="checkbox" bind:checked={$clientSettings.overlayEnabled} />
                                <span class="slider"></span>
                            </label> -->
                        </div>

                        <div class="overlay-info">
                            <p>Add a <strong>Browser</strong> capture, using:</p>
                            <div class="url-field">
                                <input type="text" readonly 
                                        value="http://127.0.0.1:3030/overlay{$clientSettings.selectedPlayerUuid ? '/' + $clientSettings.selectedPlayerUuid : ''}"
                                        onclick={(e) => e.target.select()} />
                                <button onclick={copyUrl}>
                                    {copyButtonText}
                                </button>
                            </div>
                        </div>
                    {/if}
                </div>
            </div>
        </div>
    </div>
{/if}

<style>
    .modal-overlay {
        position: fixed;
        top: 0;
        left: 0;
        width: 100%;
        height: 100%;
        background: rgba(0, 0, 0, 0.5);
        backdrop-filter: blur(3px);
        display: flex;
        align-items: center;
        justify-content: center;
        z-index: 1000;
    }

    .modal-body {
        background: var(--surface);
        border-radius: var(--ui-border-radius);
        width: 650px;
        height: 450px;
        display: flex;
        flex-direction: column;
        overflow: hidden;
    }

    .header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 20px;
        border-bottom: 1px solid var(--border);
    }

    .header-title {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        font-weight: var(--font-bold);
    }

    .close-btn {
        background: none;
        border: none;
        color: var(--text-muted);
        cursor: pointer;
        font-size: 2.5rem;
        width: 32px;
        height: 32px;
        display: flex;
        align-items: center;
    }

    .content {
        display: flex;
        flex: 1;
    }

    .sidebar {
        border-right: 1px solid var(--border);
        padding: 1rem;
        display: flex;
        flex-direction: column;
        gap: 0.5rem;
    }

    .tab {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        padding: 0.75rem;
        border: none;
        background: none;
        border-radius: var(--ui-border-radius);
        cursor: pointer;
        color: var(--text-muted);
        font-weight: var(--font-bold);
        transition: all 0.2s;
    }

    .tab:hover {
        background: var(--hover);
        color: var(--text);
    }

    .tab.active {
        background: var(--accent);
        color: var(--text);
    }

    .version {
        margin-top: auto;
        color: var(--text-muted);
        font-size: 0.75rem;
    }

    .settings-entry {
        flex: 1;
        padding: 1rem;
    }

    .settings-entry h3 {
        margin: 0 0 0.25rem 0;
        color: var(--text);
        font-weight: var(--font-bold);
    }

    .settings-entry p {
        margin-bottom: 1rem;
        color: var(--text-muted);
    }

    .setting {
        display: flex;
        align-items: center;
        justify-content: space-between;
    }

    .setting p {
        margin: 0;
    }

    .themes {
        display: flex;
        gap: 16px;
    }

    .theme {
        flex: 1;
        border: 2px solid var(--border);
        border-radius: var(--ui-border-radius);
        padding: 16px;
        background: none;
        cursor: pointer;
        font-weight: var(--font-bold);
    }

    .theme:hover {
        border-color: var(--text-muted);
    }

    .theme.selected {
        border-color: var(--accent);
    }

    .preview {
        width: 100%;
        height: 60px;
        border-radius: var(--ui-border-radius);
        margin-bottom: 12px;
        padding: 12px;
        display: flex;
        flex-direction: column;
        gap: 6px;
    }

    .dark-preview {
        background: #0a0a0a;
    }

    .light-preview {
        background: #ffffff;
        border: 1px solid #e5e5e5;
    }

    .bar {
        height: 8px;
        border-radius: 4px;
    }

    .bar.short {
        width: 60%;
    }

    .dark-preview .bar {
        background: #444;
    }

    .light-preview .bar {
        background: #cecfd0;
    }

    .separator {
        height: 1px;
        background: color-mix(in srgb, var(--border) 40%, transparent);
        margin: 16px 0;
    }

    .overlay-info {
        padding: 0;
        margin-top: 1rem;
    }

    .overlay-info p {
        margin: 0.5rem 0;
        color: var(--text);
    }

    .url-field {
        display: flex;
        gap: 0.5rem;
        margin: 0.75rem 0;
    }

    .url-field input {
        flex: 1;
        padding: 0.5rem;
        border: 1px solid var(--border);
        border-radius: var(--ui-border-radius);
        background: var(--surface);
        color: var(--text);
        font-family: monospace;
        font-size: 0.875rem;
    }

    .url-field input:focus {
        outline: none;
        border-color: var(--accent);
    }

    .url-field button {
        padding: 0.5rem 1rem;
        border: 1px solid var(--border);
        border-radius: var(--ui-border-radius);
        background: var(--surface);
        color: var(--text);
        cursor: pointer;
        font-weight: var(--font-bold);
    }

    .url-field button:hover {
        background: var(--hover);
    }
</style>