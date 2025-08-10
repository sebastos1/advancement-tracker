import { writable } from "svelte/store";
import { browser } from "$app/environment";

// settings go here
const defaultSettings = {
    selectedPlayer: null,
    coopMode: false, // unused
    hideCompleted: false,
    usePixelatedFont: true,
    overlayEnabled: false, // unused
    keepWindowsOnTop: true,
    highlightCompleted: false, // unused - for aatool type shit where they highlight what you already have (i dont like)
};

const storageKey = "client-settings";

function initClientSettings() {
    let settings = defaultSettings;

    if (browser) { 
        const localSettings = localStorage.getItem(storageKey);
        if (localSettings) {
            try {
                settings = { ...defaultSettings, ...JSON.parse(localSettings) };
            } catch (e) {
                console.error("Could not parse client settings from localStorage", e);
                settings = defaultSettings;
            }
        }
    }

    applyFont(settings.usePixelatedFont);

    const { subscribe, set, update } = writable(settings);

    function applyFont(usePixelatedFont) {
        if (!browser) return;
        document.documentElement.classList.toggle('use-pixelated-font', usePixelatedFont);
    }

    subscribe(currentSettings => {
        if (browser) {
            localStorage.setItem(storageKey, JSON.stringify(currentSettings));
            applyFont(currentSettings.usePixelatedFont);
        }
    });

    return {
        subscribe, 
        set,
        update,

        setSelectedPlayer: (uuid) => {
            update(settings => {
                const updatedSettings = { ...settings, selectedPlayerUuid: uuid };
                if (browser) {
                    localStorage.setItem(storageKey, JSON.stringify(updatedSettings));
                }
                return updatedSettings;
            });
        },

        toggleCoopMode: () => {
            update(settings => {
                const updatedSettings = { ...settings, coopMode: !settings.coopMode };
                if (browser) {
                    localStorage.setItem(storageKey, JSON.stringify(updatedSettings));
                }
                return updatedSettings;
            });
        },
        
        toggleHideCompleted: () => {
            update(settings => {
                const updatedSettings = { ...settings, hideCompleted: !settings.hideCompleted };
                if (browser) {
                    localStorage.setItem(storageKey, JSON.stringify(updatedSettings));
                }
                return updatedSettings;
            });
        },

        toggleOverlayEnabled: () => {
            update(settings => {
                const updatedSettings = { ...settings, overlayEnabled: !settings.overlayEnabled };
                if (browser) {
                    localStorage.setItem(storageKey, JSON.stringify(updatedSettings));
                }
                return updatedSettings;
            });
        },
        
        togglePixelatedFont: () => {
            update(settings => {
                const updatedSettings = { ...settings, usePixelatedFont: !settings.usePixelatedFont };
                if (browser) {
                    localStorage.setItem(storageKey, JSON.stringify(updatedSettings));
                }
                applyFont(updatedSettings.usePixelatedFont);
                return updatedSettings;
            });
        }
    };
}

export const clientSettings = initClientSettings();