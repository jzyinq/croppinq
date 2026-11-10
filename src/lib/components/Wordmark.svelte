<script lang="ts">
  // The Inq wordmark: the app's stem in Roboto Slab 800, then the Inq speech-bubble capsule.
  // Geometry and sizing follow the Inq design system's Wordmark component; keep the SVG as is.
  let { stem = 'cropp', halo = 'var(--panel)' }: { stem?: string; halo?: string } = $props();
</script>

<span class="wordmark" role="img" aria-label="{stem}Inq" style:--halo={halo}>
  <span class="stem" aria-hidden="true">{stem}</span><svg class="capsule" viewBox="-4 -4 314 206" aria-hidden="true">
    <path class="cap" d="M95 0H211A95 95 0 0 1 256.36 178.47L233.5 195.5L222 190H95A95 95 0 1 1 95 0Z" />
    <g class="let">
      <path d="M85.71 140H41V126.5L52 124.29V51.79L41 49.57V36H85.71V49.57L74.79 51.79V124.29L85.71 126.5Z" />
      <path
        d="M132.29 140H92.43V126.5L102 124.29V78.5L91.07 76.29V62.71H123.43L124.36 73.64Q128.21 67.79 133.86 64.54Q139.5 61.29 146.71 61.29Q157.86 61.29 164.29 68.64Q170.71 76 170.71 91.86V124.29L180.21 126.5V140H139.57V126.5L147.79 124.29V91.86Q147.79 84.86 144.96 81.89Q142.14 78.93 136.79 78.93Q132.79 78.93 129.82 80.54Q126.86 82.14 124.86 85.14V124.29L132.29 126.5Z"
      />
      <path
        d="M256.36 178.47L233.5 195.5L233.5 132.86Q230.14 137.21 225.68 139.36Q221.21 141.5 215.14 141.5Q205.86 141.5 199.21 136.75Q192.57 132 189.07 123.36Q185.57 114.71 185.57 103.29V101.79Q185.57 89.64 189.07 80.54Q192.57 71.43 199.18 66.36Q205.79 61.29 215 61.29Q221.86 61.29 226.61 64.18Q231.36 67.07 234.79 72.21L236.57 62.71H256.36V178.47ZM222 124.07Q225.71 124.07 228.68 122.64Q231.64 121.21 233.5 118.29V85.29Q231.64 82.14 228.75 80.46Q225.86 78.79 222.14 78.79Q217.21 78.79 214.18 81.68Q211.14 84.57 209.79 89.71Q208.43 94.86 208.43 101.79V103.29Q208.43 113 211.46 118.54Q214.5 124.07 222 124.07Z"
      />
    </g>
  </svg>
</span>

<style>
  /* The capsule is 1.408em tall so its x-height matches the stem's; it drops 0.424em below the
     baseline and slides 0.178em under the stem's last letter, which is drawn above it. */
  .wordmark {
    display: inline-block;
    font-family: var(--font-display);
    font-weight: 800;
    font-size: 16px;
    line-height: 1.4;
    white-space: nowrap;
  }
  .stem {
    position: relative;
    z-index: 1;
    color: var(--text);
    -webkit-text-stroke: 0.1em var(--halo);
    paint-order: stroke fill;
  }
  .capsule {
    height: 1.408em;
    width: auto;
    vertical-align: -0.424em;
    margin-left: -0.178em;
    overflow: visible;
  }
  .cap {
    fill: var(--capsule);
  }
  .let {
    fill: var(--capsule-letters);
  }
</style>
