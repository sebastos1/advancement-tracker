<div class="bg">
    <div class="grid"></div>
</div>

<style>
    .bg {
        position: fixed;
        inset: 0;
        background: var(--bg);
        overflow: hidden;
        z-index: -1;
        /* disgusting that this knows about this but whatever.
           topbar should have something in front instead. */
        left: var(--sidebar-width, 64px);
        top: var(--topbar-height, 48px);
        border-top-left-radius: 24px;
        image-rendering: auto;
    }

    .grid {
        position: absolute;
        width: 140%;
        height: 140%;
        top: 50%;
        left: 50%;
        transform: translate(-50%, -50%) rotate(15deg);
        background: linear-gradient(-45deg, #ff6b6b, #4ecdc4);
        mask: url('frame/bg.png');
        mask-repeat: repeat;
        mask-size: 300px 300px;
        opacity: 0.1;
    }
</style>