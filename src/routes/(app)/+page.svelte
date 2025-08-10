<script>
    import Asset from "$lib/components/Asset.svelte";
    import { clientSettings } from "$lib/clientSettings.js";
    import Toggle from "$lib/components/button/Toggle.svelte";
    import Sidebar from "$lib/components/shell/Sidebar.svelte";
    import SearchBar from "$lib/components/button/SearchBar.svelte";
    import PlayerDropdown from "$lib/components/button/PlayerDropdown.svelte";
    import { advancements, categories, index, progress } from "$lib/stores";
    import Advancement from "$lib/components/advancement/Advancement.svelte";
    import SidebarSection from "$lib/components/shell/SidebarSection.svelte";
    import DropdownSelect from "$lib/components/button/DropdownSelect.svelte";

    let searchTerm = $state("");
    let viewMode = $state("grid");
    let selectedSort = $state("completion");
    let showCompleted = $state(false);
    let includedCategories = $state(new Set());
    let excludedCategories = $state(new Set());
	const selectedPlayerUuid = $derived($clientSettings.selectedPlayerUuid);

    let filteredAdvancements = $state([]);

    const categoryData = $derived.by(() => {
        const counts = {};
        Object.values($advancements).forEach(advancement => {
            const category = advancement.category;
            if (!counts[category]) {
                counts[category] = { total: 0, completed: 0 };
            }
            counts[category].total++;
            
            if (selectedPlayerUuid && $progress[advancement.key]?.[selectedPlayerUuid]?.done) {
                counts[category].completed++;
            }
        });
        
        return Object.entries(counts).map(([categoryId, count]) => ({
            id: categoryId,
            name: $categories[categoryId]?.displayName || categoryId,
            type: $categories[categoryId]?.icon.type,
            iconId: $categories[categoryId]?.icon.id,
            remaining: count.total - count.completed
        })).sort((a, b) => a.name.localeCompare(b.name));
    });

    function getCategoryColor(categoryId) {
        let hash = 0;
        for (let i = 0; i < categoryId.length; i++) {
            hash = categoryId.charCodeAt(i) + ((hash << 5) - hash);
        }
        return `hsl(${Math.abs(hash) % 360}, 60%, 60%)`;
    }

    function toggleCategoryInclude(categoryId) {
        // Remove from exclude if it's there
        excludedCategories.delete(categoryId);
        
        // Toggle include
        if (includedCategories.has(categoryId)) {
            includedCategories.delete(categoryId);
        } else {
            includedCategories.add(categoryId);
        }
        
        includedCategories = new Set(includedCategories);
        excludedCategories = new Set(excludedCategories);
    }

    function toggleCategoryExclude(categoryId) {
        // Remove from include if it's there
        includedCategories.delete(categoryId);
        
        // Toggle exclude
        if (excludedCategories.has(categoryId)) {
            excludedCategories.delete(categoryId);
        } else {
            excludedCategories.add(categoryId);
        }
        
        includedCategories = new Set(includedCategories);
        excludedCategories = new Set(excludedCategories);
    }

    function getCompletionPercentage(advancement) {
        if (!selectedPlayerUuid) return 0;
        const playerProgress = $progress[advancement.key]?.[selectedPlayerUuid];
        if (!playerProgress) return 0;
        if (playerProgress.done) return 100;
        
        const completedRequirements = playerProgress.completedRequirements || [];
        const totalRequirements = Object.keys(advancement.requirements).length;
        if (totalRequirements <= 1) return 0;
        
        return Math.round((completedRequirements.length / totalRequirements) * 100);
    }

    function filterAdvancements() {
        let baseList = Object.values($advancements);

        // Category filtering logic:
        // - If included categories exist: only show those
        // - Always exclude any excluded categories
        // - If neither included nor excluded: show all
        if (includedCategories.size > 0) {
            baseList = baseList.filter(adv => includedCategories.has(adv.category));
        }
        
        if (excludedCategories.size > 0) {
            baseList = baseList.filter(adv => !excludedCategories.has(adv.category));
        }

        // completion
        if (!showCompleted && selectedPlayerUuid) {
            baseList = baseList.filter(adv => !$progress[adv.key]?.[selectedPlayerUuid]?.done);
        }

        // search
        if (searchTerm.trim()) {
            const searchWords = searchTerm.toLowerCase().split(/\s+/);
            
            const matchingAdvancements = new Set();
            
            // 1
            for (const typeIndex of Object.values($index)) {

                // 2
                for (const [subjectId, advancementRefs] of Object.entries(typeIndex)) {
                    if (!searchWords.every(word => subjectId.toLowerCase().includes(word))) continue;

                    // 3
                    for (const advRef of advancementRefs) {
                        if (showCompleted || !selectedPlayerUuid) {
                            matchingAdvancements.add(advRef.key);
                            continue;
                        }

                        const playerProgress = $progress[advRef.key]?.[selectedPlayerUuid];
                        const completedRequirements = playerProgress?.completedRequirements || [];
                        
                        const hasUncompletedRequirement = advRef.requirementKeys.some(reqKey => 
                            !completedRequirements.includes(reqKey)
                        );
                        
                        if (hasUncompletedRequirement) {
                            matchingAdvancements.add(advRef.key);
                        }
                    }
                }
            }
            
            baseList = baseList.filter(adv => {
                const title = adv.displayName.toLowerCase();
                const desc = adv.description.toLowerCase();
                return searchWords.every(word => title.includes(word)) ||
                    searchWords.every(word => desc.includes(word)) ||
                    matchingAdvancements.has(adv.key);
            });
        }

        // sort
        if (selectedSort === "alphabetical") {
            baseList.sort((a, b) => a.displayName.localeCompare(b.displayName));
        } else {
            baseList.sort((a, b) => {
                const aCompletion = getCompletionPercentage(a);
                const bCompletion = getCompletionPercentage(b);
                return bCompletion - aCompletion || a.displayName.localeCompare(b.displayName);
            });
        }

        filteredAdvancements = baseList;
    }

    $effect(() => {
        filterAdvancements();
    });
</script>

<div class="advancement-browser">
    <div class="browser-main">
        <div class="top-section">
            <SearchBar 
                bind:value={searchTerm}
                placeholder="Search {filteredAdvancements.length} advancements..."
            />
        </div>

        <div class="advancement-results">
            {#if viewMode === "grid"}
                <div class="advancement-grid">
                    {#each filteredAdvancements as advancement (advancement.key)}
                        {@const category = $categories[advancement.category]}
                        {@const playerProgress = $progress[advancement.key]?.[selectedPlayerUuid]}
                        <Advancement {advancement} progress={playerProgress} {category} />
                    {/each}
                </div>
            {:else}
                <div class="advancement-list">
                    {#each filteredAdvancements as advancement (advancement.key)}
                        {@const category = $categories[advancement.category]}
                        {@const playerProgress = $progress[advancement.key]?.[selectedPlayerUuid]}
                        <div class="advancement-list-item">
                            <Advancement {advancement} progress={playerProgress} {category} hideTitle />
                            <div class="advancement-list-details">
                                <h3>{advancement.displayName}</h3>
                                <p>{advancement.description}</p>
                            </div>
                        </div>
                    {/each}
                </div>
            {/if}
        </div>
    </div>

    <Sidebar>
        <SidebarSection title="Search options">
            <div class="search-options">
                <DropdownSelect
                    bind:value={selectedSort}
                    label="Sort"
                    options={[
                        { value: "completion", label: "Completion" },
                        { value: "alphabetical", label: "Alphabetical" }
                    ]}
                />

                <DropdownSelect 
                    bind:value={viewMode}
                    label="View"
                    options={[
                        { value: "grid", label: "Grid" },
                        { value: "list", label: "List" }
                    ]}
                />

                <div class="option-row">
                    <label>Show completed:</label>
                    <Toggle bind:checked={showCompleted} />
                </div>
            </div>
        </SidebarSection>

        <SidebarSection title="Categories">
            <div class="category-list">
                {#each categoryData as category}
                    <div class="category-row">
                        <button
                            class="category-item"
                            class:included={includedCategories.has(category.id)}
                            class:excluded={excludedCategories.has(category.id)}
                            style="--category-color: {getCategoryColor(category.id)}"
                            onclick={() => toggleCategoryInclude(category.id)}
                        >
                            <div class="category-icon">
                                <Asset type={category.type} id={category.iconId} />
                            </div>
                            <span class="category-name">{category.name}</span>
                            {#if category.remaining > 0}
                                <span class="category-count">{category.remaining}</span>
                            {/if}
                        </button>
                        
                        <button class="exclude-btn" 
                                class:active={excludedCategories.has(category.id)}
                                onclick={() => toggleCategoryExclude(category.id)}>
                            <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <circle cx="12" cy="12" r="10"/>
                                <path d="m4.9 4.9 14.2 14.2"/>
                            </svg>
                        </button>
                    </div>
                {/each}
            </div>
        </SidebarSection>
    </Sidebar>
</div>

<style>
    .advancement-browser {
        height: calc(100vh - var(--topbar-height));
        display: grid;
        grid-template-columns: 1fr 250px;
        border-top: 1px solid var(--border);
    }

    .browser-main {
        display: flex;
        flex-direction: column;
        overflow: hidden;
    }

    .top-section {
        padding: 1.5rem;
    }

    .advancement-results {
        overflow-y: auto;
    }

    .advancement-grid {
        display: flex;
        flex-wrap: wrap;
        gap: 0.5rem;
        justify-content: center;
        content-visibility: auto;
    }

    .advancement-list {
        display: flex;
        flex-direction: column;
        gap: 0.5rem;
        padding: 1rem;
    }

    .advancement-list-item {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        padding: 0.5rem;
        border-radius: var(--ui-border-radius);
        background: var(--surface);
    }

    .advancement-list-details h3 {
        margin-bottom: 0.25rem;
        font-size: 1.2rem;
        font-weight: var(--font-bold);
    }

    .advancement-list-details p {
        margin: 0;
        color: var(--text-muted);
    }

    .category-list {
        display: flex;
        flex-direction: column;
        gap: 0.1rem;
    }

    .category-row {
        display: flex;
        align-items: center;
        gap: 0.25rem;
    }

    .category-item {
        flex: 1;
        display: flex;
        align-items: center;
        gap: 0.5rem;
        border: none;
        border-radius: var(--ui-border-radius);
        background: transparent;
        cursor: pointer;
        text-align: left;
        transition: all 0.1s;
        font-weight: var(--font-bold);
        padding: 0.1rem 0.35rem;
    }

    .category-item:hover {
        background: color-mix(in srgb, var(--category-color) 10%, var(--surface));
    }

    .category-item.included {
        background: color-mix(in srgb, var(--category-color) 25%, var(--surface));
        color: var(--category-color);
    }

    .category-item.excluded {
        background: color-mix(in srgb, #e53e3e 20%, var(--surface));
        color: var(--text);
    }

    .category-icon {
        width: 1rem;
        height: 1rem;
    }

    .category-name {
        flex: 1;
    }

    .category-count {
        font-size: 0.75rem;
        color: var(--text-muted);
    }

    .category-item.included .category-count {
        color: var(--category-color);
    }

    .exclude-btn {
        width: 20px;
        height: 20px;
        border: none;
        border-radius: var(--ui-border-radius);
        background: transparent;
        color: var(--text-muted);
        cursor: pointer;
        display: flex;
        align-items: center;
        justify-content: center;
        opacity: 0.6;
        transition: all 0.2s;
        flex-shrink: 0;
    }

    .exclude-btn:hover {
        background: var(--hover);
        opacity: 1;
    }

    .exclude-btn.active {
        background: #e53e3e;
        color: white;
        opacity: 1;
    }

    .search-options {
        display: flex;
        flex-direction: column;
        gap: 0.75rem;
    }

    .option-row {
        display: flex;
        align-items: center;
        justify-content: space-between;
    }

    .option-row > label {
        font-weight: var(--font-bold);
        font-size: 0.875rem;
        color: var(--text);
    }
</style>