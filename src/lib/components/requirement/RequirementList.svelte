<script>
    import { selectedPlayer } from "$lib/stores";
    import { clientSettings } from "$lib/clientSettings.js";
    import Subject from "$lib/components/requirement/Subject.svelte";
    
    let { requirements, requirementGroups, advProgress } = $props();

    const allRequirements = $derived.by(() => {
        const reqs = [];
        const hasGroups = requirementGroups && requirementGroups.length > 0;

        if (hasGroups) {
            let currentGroupIndex = 0;
            requirementGroups.forEach((group) => {
                const groupRequirements = Array.isArray(group) ? group : [group];
                
                if (groupRequirements.length === 1) {
                    const reqName = groupRequirements[0];
                    const completed = advProgress?.completedRequirements?.includes(reqName) ?? false;
                    reqs.push({
                        name: reqName,
                        requirement: requirements[reqName],
                        completed,
                        groupCompleted: false,
                        inGroup: false
                    });
                    return;
                }
                
                const groupCompleted = groupRequirements.some(reqName => 
                    advProgress?.completedRequirements?.includes(reqName) ?? false
                );
                
                groupRequirements.forEach((reqName, reqIndex) => {
                    const completed = advProgress?.completedRequirements?.includes(reqName) ?? false;

                    reqs.push({
                        name: reqName,
                        requirement: requirements[reqName],
                        completed,
                        groupCompleted,
                        inGroup: true,
                        groupIndex: currentGroupIndex,
                        isFirstInGroup: reqIndex === 0,
                        isLastInGroup: reqIndex === groupRequirements.length - 1
                    });
                });
                currentGroupIndex++;
                });
        } else {
            Object.entries(requirements).forEach(([reqName, requirement]) => {
                const completed = advProgress?.completedRequirements?.includes(reqName) ?? false;
                reqs.push({
                    name: reqName,
                    requirement,
                    completed,
                    inGroup: false
                });
            });
        }

        return reqs;
    });

    // filter by completion
    const filteredRequirements = $derived(allRequirements.filter(req => {
        if (!$clientSettings.hideCompleted) return true;
        
        if (req.inGroup) {
            return !req.groupCompleted;
        }
        
        return !req.completed;
    }));

    // flatten to subjects with group info
    const subjects = $derived.by(() => {
        const subjects = [];
        let subjectIndex = 0;

        filteredRequirements.forEach(req => {
            req.requirement?.forEach((subject, subjIndex) => {
                subjects.push({
                    ...subject,
                    requirementName: req.name,
                    completed: req.inGroup ? req.groupCompleted : req.completed,
                    groupCompleted: req.groupCompleted,
                    inGroup: req.inGroup,
                    groupIndex: req.groupIndex,
                    isFirstSubjectInGroup: req.isFirstInGroup && subjIndex === 0,
                    isLastSubjectInGroup: req.isLastInGroup && subjIndex === req.requirement.length - 1,
                    subjectIndex: subjectIndex++
                });
            });
        });
        
        return subjects;
    });

    const columnCount = $derived.by(() => {
        if (subjects.length <= 10) return 1;
        if (subjects.length <= 20) return 2;
        return 3;
    });

    const subjectChunks = $derived.by(() => {
        const chunkSize = Math.ceil(subjects.length / columnCount);
        const chunks = [];
        
        for (let i = 0; i < subjects.length; i += chunkSize) {
            chunks.push(subjects.slice(i, i + chunkSize));
        }
        
        return chunks;
    });
</script>

<div class="all-requirements">
    {#each subjectChunks as chunk}
        <div class="requirements-grid">
            {#each chunk as subject}
                <span class="count" class:completed={subject.completed}>
                    {#if subject.count}
                        {subject.count}x
                    {/if}
                </span>
                <span 
                    class="content" 
                    class:completed={subject.completed}
                    class:group-item={subject.inGroup}
                    class:first-in-group={subject.isFirstSubjectInGroup}
                    class:last-in-group={subject.isLastSubjectInGroup}
                    style={subject.inGroup ? `--group-color: ${subject.groupIndex}` : ''}
                >
                    <Subject subjects={subject} />
                </span>
            {/each}
        </div>
    {/each}
</div>

<style>
    .all-requirements {
        padding: 0.5rem;
        display: flex;
        gap: 1rem;
        width: fit-content;
        align-items: start;
    }

    .requirements-grid {
        display: grid;
        grid-template-columns: auto 1fr;
        gap: 0 0.25rem;
        align-items: center;
    }

    .all-requirements > div {
        line-height: 0;
        break-inside: avoid;
    }

    .count {
        text-align: right;
        justify-self: end;
    }

    .content {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        position: relative;
        padding: 0.125rem 0;
    }

    .completed {
        opacity: 0.15;
    }

    .group-item.completed::before {
        background-color: var(--surface);
    }

    .group-item::before {
        content: '';
        position: absolute;
        left: -0.25rem;
        right: -0.25rem;
        top: 0;
        bottom: 0;
        background-color: color-mix(in srgb, hsl(calc(var(--group-color) * 50), 40%, 85%) 60%, var(--bg) 40%);
    }

    .group-item.last-in-group::before,
    .group-item:last-of-type::before {
        bottom: 0.05rem;
        border-bottom-left-radius: var(--ui-border-radius);
        border-bottom-right-radius: var(--ui-border-radius);
    }

    .group-item:nth-child(2)::before,
    .group-item.first-in-group::before {
        top: 0.05rem;
        border-top-left-radius: var(--ui-border-radius);
        border-top-right-radius: var(--ui-border-radius);
    }
</style>