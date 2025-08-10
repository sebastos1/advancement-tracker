<script>
	let { trigger, children } = $props();
	
	let isOpen = $state(false);
	let dropdownRef = $state();

	function toggle() {
        isOpen = !isOpen;
	}

	function close() {
		isOpen = false;
	}

	function handleClickOutside(event) {
		if (dropdownRef && !dropdownRef.contains(event.target)) {
			close();
		}
	}

	$effect(() => {
		if (isOpen) {
			document.addEventListener('click', handleClickOutside);
			return () => document.removeEventListener('click', handleClickOutside);
		}
	});
</script>

<div class="dropdown" bind:this={dropdownRef}>
  <button class="trigger" onclick={toggle}>
    {@render trigger()}
  </button>
  
  {#if isOpen}
    <div class="dropdown-menu">
      {@render children?.({ close })}
    </div>
  {/if}
</div>

<style>
	.dropdown {
		position: relative;
	}

    .trigger {
        background: none;
        border: none;
        cursor: pointer;
    }

    .trigger:focus {
        outline: none;
    }

	.dropdown-menu {
		position: absolute;
		right: 0;
		margin-top: 0.25rem;
		background: var(--surface2);
		border-radius: var(--ui-border-radius);
		box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
		z-index: 50;
		padding: 0.5rem;
	}
</style>