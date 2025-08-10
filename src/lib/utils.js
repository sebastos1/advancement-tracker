import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
// import { LogicalSize, PhysicalPosition } from '@tauri-apps/api/window';
import { invoke } from "@tauri-apps/api/core";

export const API_BASE = import.meta.env.DEV ? "" : "http://127.0.0.1:3000";

export async function openNewWindow(url, options = {}) {
    const {
        title = null,
        popup = false,
        height = null,
        width = null,
        x = null,
        y = null
    } = options;
    
    if (window.isTauri) {
        console.log("opening in tauri");
        try {
            const windowLabel = `window-${Date.now()}`;

            const windowOptions = {
                url: url,
                title: title || "Window",
                height: height || 0,
                width: width || 200,
                resizable: false,
                visible: true,
                titleBarStyle: "overlay",
                backgroundColor: "#1e1e1e",
                decorations: false
            };

            if (x !== null && y !== null) {
                windowOptions.x = x;
                windowOptions.y = y;
            }
            
            const webview = new WebviewWindow(windowLabel, windowOptions);
            return webview;
        } catch (error) {
            console.error('Tauri window creation failed:', error);
        }
    }

    console.log("opening in browser");
    
    if (popup) {
        let options = 'scrollbars=yes,resizable=yes';
        if (width) options += `,width=${width}`;
        if (height) options += `,height=${height}`;
        
        return window.open(url, 'popup', options);
    } else {
        return window.open(url, '_blank');
    }
}

export function getFrameUrl(type, isCompleted) {
    let frame;
    switch (type) {
        case "challenge": frame = "challenge"; break;
        case "goal": frame = "goal"; break;
        default: frame = "task"; break;
    }
    const completed = isCompleted ? "_completed" : "";
    return `/frame/${frame}${completed}.png`;
}

export function formatDate(dateString) {
    if (!dateString) return "N/A";
    const date = new Date(dateString);
    if (isNaN(date.getTime())) return "Invalid Date";

    return date.toLocaleString(undefined, {
        year: 'numeric',
        month: 'short',
        day: 'numeric',
        hour: '2-digit',
        minute: '2-digit',
    });
}

export function getHorseVariant(variant) {
    const baseColor = variant & 0xFF;
    const markings = (variant >> 8) & 0xFF;
    
    const colors = ['white', 'creamy', 'chestnut', 'brown', 'black', 'gray', 'dark_brown'];
    // const patterns = ['none', 'white', 'white_field', 'white_dots', 'black_dots'];
    const patterns = ['solid', 'socks and blaze', 'white patches', 'white dots', 'black soot'];
    
    return {
        variantUrl: `horse-${colors[baseColor]}`,
        markings: patterns[markings]
    };
}

// just always get one lol
function decodeTropicalFishVariant(variant) {
    return {
        shape: variant & 0xFF,
        pattern: (variant >> 8) & 0xFF,
        baseColor: (variant >> 16) & 0xFF,
        patternColor: (variant >> 24) & 0xFF
    }
}

export function getTropfishName(variant) {
    const FISH_COLORS = [
        "White", "Orange", "Magenta", "Light Blue", "Yellow", "Lime", "Pink", "Gray",
        "Light Gray", "Cyan", "Purple", "Blue", "Brown", "Green", "Red", "Black"
    ];

    const FISH_PATTERNS = {
        0: ["Kob", "Sunstreak", "Snooper", "Dasher", "Brinely", "Spotty"],
        1: ["Flopper", "Stripey", "Glitter", "Blockfish", "Betty", "Clayfish"]
    };

    const { shape, pattern, baseColor, patternColor } = decodeTropicalFishVariant(variant);

    const color = (baseColor != patternColor) ? FISH_COLORS[baseColor] + "-" + FISH_COLORS[patternColor] : FISH_COLORS[baseColor];
    return `${color} ${FISH_PATTERNS[shape][pattern]}`;
}

export function getTropfishVariant(variant) {
    const { shape, pattern, baseColor, patternColor } = decodeTropicalFishVariant(variant);
    
    // name
    const baseColumn = shape; // 0 for small, 1 for large
    const patternColumn = (shape === 0 ? 2 : 8) + pattern; // Small: 2-7, Large: 8-13
    
    return {
        layers: {
            base: { column: baseColumn, row: baseColor + 1 },
            pattern: { column: patternColumn, row: patternColor + 1 },
            eyes: { column: patternColumn, row: 0 }
        }
    };
}

export function getAdvancementTextColor(type) {
    switch (type) {
        case "challenge": return "#AA00AA"; // Purple
        case "goal": return "#55FFFF"; // Light blue
        case "root": return "#AAAAAA"; // Gray
        default: return "#55FF55"; // Green
    }
}

import { openDB } from 'idb';

let dbPromise;

function getDB() {
    if (!dbPromise) {
        dbPromise = openDB('AdvancementCache', 1, {
            upgrade(db) {
                db.createObjectStore('stores');
            }
        });
    }
    return dbPromise;
}

export async function save(key, value) {
    const db = await getDB();
    return db.put('stores', value, key);
}

export async function load(key) {
    const db = await getDB();
    return db.get('stores', key);
}

export async function saveMany(entries) {
    const db = await getDB();
    const tx = db.transaction('stores', 'readwrite');
    
    await Promise.all(
        Object.entries(entries).map(([key, value]) => 
            tx.store.put(value, key)
        )
    );
    
    return tx.done;
}

export async function loadMany(keys) {
    const db = await getDB();
    const results = await Promise.all(
        keys.map(async key => [key, await db.get('stores', key)])
    );
    return Object.fromEntries(results);
}



export async function getPlayerData(uuid) {
    if (!uuid || !window.isTauri) return { name: uuid?.split('-')[0] || 'Unknown', face_url: null };
    
    try {
        const data = await invoke('get_player_data', { uuid });
        return data;
    } catch (error) {
        console.warn('Failed to get player data:', error);
        const fallback = { name: uuid.split('-')[0], face_url: null };
        return fallback;
    }
}