<script>
    import { convertFileSrc } from '@tauri-apps/api/core';
    import { API_BASE, getTropfishVariant, getTropfishName, getHorseVariant } from "$lib/utils.js";

    let { type, id, frameUrl = null, onAssetData = null } = $props();

    let imageSrc = $state();
    let tropFishLayers = $state();

    function fallbackImage(type) {
        switch (type) {
            case "playerFace":
                return "/defaults/steve.png";
            case "worldIcon":
                return "/defaults/world-icon.png";
            default:
                return "/defaults/barrier.png";
        }
    }

    const ASSET_BASE = API_BASE + "/api/asset/";
    function getImageSrc(type, id) {
        switch (type) {
            case "location": return "/defaults/map";
            case "playerFace": return ASSET_BASE + "player/" + id;
            case "playerHead": return ASSET_BASE + "item/player_head";
            case "dimension":
                switch (id) {
                    case "the_end":
                        return ASSET_BASE + "item/end_stone";
                    case "the_nether":
                        return ASSET_BASE + "item/netherrack";
                    case "overworld":
                        return ASSET_BASE + "item/grass_block";
                    default:
                        return ASSET_BASE + "item/barrier";
                }
            case "item":
            case "effect":
            case "biome":
            case "structure":
            case "entity":
            case "player":
                return ASSET_BASE + type + "/" + id;
            default: 
                console.log("ermmm " + type + ", " + id);
                return ASSET_BASE + "item/barrier";
        }
    }

    $effect(async () => {
        if (type === "worldIcon" && window.isTauri) {
            console.log("getting world icon for " + id);
            try {
                const { appDataDir } = await import('@tauri-apps/api/path');
                const { join } = await import('@tauri-apps/api/path');
                
                const appDataDirPath = await appDataDir();
                const filePath = await join(appDataDirPath, 'world', id, 'icon');
                imageSrc = convertFileSrc(filePath);
                return;
            } catch {
                imageSrc = fallbackImage(type);
                return;
            }
        }

        if (type === "entity" && id && id.includes('-')) {
            const [baseId, variant] = id.split('-');
		
            if (baseId === "tropical_fish") {
                const fishVariant = parseInt(variant);
                const fishData = getTropfishVariant(fishVariant);
                tropFishLayers = fishData.layers;

                const name = getTropfishName(fishVariant);
                if (onAssetData && name) {
                    onAssetData({ supplement: name })
                }

                return;
            }

            if (baseId === "horse") {
                const horseVariant = getHorseVariant(variant);
                imageSrc = ASSET_BASE + "entity/" + horseVariant.variantUrl;


                if (onAssetData && horseVariant.markings) {
                    onAssetData({ supplement: horseVariant.markings })
                }

                return;
            }
        }

        if (!imageSrc && !tropFishLayers) {
            imageSrc = getImageSrc(type, id);
        };
    })
</script>

{#snippet imageElement()}
    {#if tropFishLayers}
        <div class="fish">
            <!-- the spritesheet has empty rows so multiply by 2 -->
            <div class="layer" style="background-position: {-tropFishLayers.base.column * 100}% {-tropFishLayers.base.row * 2 * 100}%;"></div>
            <div class="layer" style="background-position: {-tropFishLayers.pattern.column * 100}% {-tropFishLayers.pattern.row * 2 * 100}%;"></div>
            <div class="layer" style="background-position: {-tropFishLayers.eyes.column * 100}% {-tropFishLayers.eyes.row * 2 * 100}%;"></div>
        </div>
    {:else}
        <img src={imageSrc?.replace(ASSET_BASE, "/") + ".png"} 
            class:item={type === "item"}
            onerror={(e) => {
                e.target.src = fallbackImage(type);
            }}
        />
    {/if}
{/snippet}

<div class="asset">
    {#if frameUrl}
        <div class="frame" style="background-image: url('{frameUrl}');">
            {@render imageElement()}
        </div>
    {:else}
        {@render imageElement()}
    {/if}
</div>

<style>
    .asset {
        width: 100%;
        height: 100%;
    }

    .frame {
        width: 100%;
        height: 100%;
        background-size: contain;
        background-repeat: no-repeat;
        background-position: center;
        display: flex;
        align-items: center;
        justify-content: center;
        position: relative;
    }

    .frame > * {
        width: 60%;
        height: 60%;
    }

    img {
        width: 100%;
        height: 100%;
    }

    /* smooth looks better overall for items, but i'd prefer to have pixelated for the 2d ones */
    img.item {
        image-rendering: auto;
    }

    .fish {
        position: relative;
        width: 100%;
        height: 100%;
    }

    .layer {
        height: 100%;
        width: 100%;
        position: absolute;
        background-image: url('/site/tropfish.png');
        background-size: 1400% 3400%;
    }
</style>